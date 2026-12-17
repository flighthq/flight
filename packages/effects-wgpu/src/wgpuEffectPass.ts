import { allocateEntity } from '@flighthq/entity/contract';
import type { EntityConstruction } from '@flighthq/entity/contract';
import {
  WgpuBufferUsage,
  WgpuShaderStage,
  getWgpuActiveRenderPass,
  getWgpuRenderPassViewport,
  getWgpuRenderStateRuntime,
  suspendWgpuRenderPass,
} from '@flighthq/render-wgpu/contract';
import type {
  WgpuBindGroup,
  WgpuBindGroupLayout,
  WgpuBlendState,
  WgpuBuffer,
  WgpuDevice,
  WgpuLoadOp,
  WgpuRenderPassEncoder,
  WgpuRenderPipeline,
  WgpuRenderState,
  WgpuSampler,
  WgpuTextureFormat,
  WgpuTextureRenderTarget,
  WgpuTextureView,
} from '@flighthq/render-wgpu/contract';

import type { WgpuDualSourceEffectPipeline, WgpuEffectBlendMode, WgpuEffectPipeline } from './types.ts';

// Shared vertex shader: full-screen quad via vertex_index, no vertex buffer needed.
// UV convention: y=0 = texture top, y=1 = texture bottom (Wgpu top-left origin).
// NDC y=+1 (top) → uv.y=0, NDC y=-1 (bottom) → uv.y=1.
export const EFFECT_VERTEX_WGSL = /* wgsl */ `
struct VertexOut {
  @builtin(position) position : vec4f,
  @location(0) uv : vec2f,
}

@vertex
fn vs_main(@builtin(vertex_index) vi : u32) -> VertexOut {
  let xi = vi == 1u || vi == 2u || vi == 4u;
  let yi = vi == 2u || vi == 4u || vi == 5u;
  var out : VertexOut;
  out.position = vec4f(select(-1.0, 1.0, xi), select(-1.0, 1.0, yi), 0.0, 1.0);
  out.uv = vec2f(select(0.0, 1.0, xi), select(1.0, 0.0, yi));
  return out;
}
`;

// Premultiplied-alpha compositing blend state, matching Gl's ONE + ONE_MINUS_SRC_ALPHA.
const PREMUL_BLEND: WgpuBlendState = {
  color: { srcFactor: 'one', dstFactor: 'one-minus-src-alpha', operation: 'add' },
  alpha: { srcFactor: 'one', dstFactor: 'one-minus-src-alpha', operation: 'add' },
};

// Opaque / replace blend: writes the effect result directly without compositing.
const REPLACE_BLEND: WgpuBlendState = {
  color: { srcFactor: 'one', dstFactor: 'zero', operation: 'add' },
  alpha: { srcFactor: 'one', dstFactor: 'zero', operation: 'add' },
};

// Destination-out erase blend: dst.rgb/a *= (1 - src.a).
const ERASE_BLEND: WgpuBlendState = {
  color: { srcFactor: 'zero', dstFactor: 'one-minus-src-alpha', operation: 'add' },
  alpha: { srcFactor: 'zero', dstFactor: 'one-minus-src-alpha', operation: 'add' },
};

// Per-render-state effect-pass infrastructure: ring buffer for uniforms, shared layouts,
// and texture bind-group cache keyed by GPUTextureView.
type WgpuEffectPassState = {
  uniformBuffer: WgpuBuffer;
  uniformData: Float32Array;
  uniformDataI32: Int32Array;
  uniformOffset: number;
  uniformStride: number;
  uniformSlots: number;
  uniformBGLayout: WgpuBindGroupLayout;
  uniformBG: WgpuBindGroup;
  textureBGLayout: WgpuBindGroupLayout;
  textureBGs: WeakMap<WgpuTextureView, WgpuBindGroup>;
  sampler: WgpuSampler;
  format: WgpuTextureFormat;
};

const effectPassStates = new WeakMap<WgpuRenderState, WgpuEffectPassState>();

function getOrCreateEffectPassState(state: WgpuRenderState): WgpuEffectPassState {
  let fs = effectPassStates.get(state);
  if (fs !== undefined) return fs;

  const { device, format } = state;

  // 512 slots × 256 bytes = 128 KB ring buffer for effect-pass uniforms.
  // 256 bytes/slot is enough for the largest pass (convolution: ~244 bytes).
  // Using separate slots per draw avoids writeBuffer ordering issues when
  // multiple passes of the same type run within a single command encoder.
  // Wrapping back to slot 0 within a frame is safe in practice: 512 pass
  // draws per frame would require more than 512 active pass applications.
  const SLOTS = 512;
  const STRIDE = 256;

  const uniformBuffer = device.createBuffer({
    size: SLOTS * STRIDE,
    usage: WgpuBufferUsage.UNIFORM | WgpuBufferUsage.COPY_DST,
  });

  const uniformData = new Float32Array((SLOTS * STRIDE) / 4);
  // Host byte order: validated on little-endian only (see explainWgpuUniformEndianness).
  const uniformDataI32 = new Int32Array(uniformData.buffer);

  const uniformBGLayout = device.createBindGroupLayout({
    entries: [
      {
        binding: 0,
        visibility: WgpuShaderStage.FRAGMENT,
        // minBindingSize omitted (0): the bound range size (uniformStride) is validated at
        // draw time instead of statically, so passes with structs larger than any fixed
        // minimum (color matrix 80B, convolution 244B) share this one layout.
        buffer: { type: 'uniform', hasDynamicOffset: true },
      },
    ],
  });

  const uniformBG = device.createBindGroup({
    layout: uniformBGLayout,
    entries: [{ binding: 0, resource: { buffer: uniformBuffer, size: STRIDE } }],
  });

  const textureBGLayout = device.createBindGroupLayout({
    entries: [
      { binding: 0, visibility: WgpuShaderStage.FRAGMENT, texture: {} },
      { binding: 1, visibility: WgpuShaderStage.FRAGMENT, sampler: {} },
    ],
  });

  const sampler = device.createSampler({
    minFilter: 'linear',
    magFilter: 'linear',
    addressModeU: 'clamp-to-edge',
    addressModeV: 'clamp-to-edge',
  });

  fs = {
    uniformBuffer,
    uniformData,
    uniformDataI32,
    uniformOffset: 0,
    uniformStride: STRIDE,
    uniformSlots: SLOTS,
    uniformBGLayout,
    uniformBG,
    textureBGLayout,
    textureBGs: new WeakMap(),
    sampler,
    format,
  };
  effectPassStates.set(state, fs);
  return fs;
}

function getOrCreateTextureBG(fs: WgpuEffectPassState, device: WgpuDevice, view: WgpuTextureView): WgpuBindGroup {
  let bg = fs.textureBGs.get(view);
  if (bg === undefined) {
    bg = device.createBindGroup({
      layout: fs.textureBGLayout,
      entries: [
        { binding: 0, resource: view },
        { binding: 1, resource: fs.sampler },
      ],
    });
    fs.textureBGs.set(view, bg);
  }
  return bg;
}

function acquireUniformSlot(fs: WgpuEffectPassState): number {
  const offset = fs.uniformOffset;
  fs.uniformOffset = (offset + fs.uniformStride) % (fs.uniformSlots * fs.uniformStride);
  return offset;
}

function writeUniformSlot(
  state: WgpuRenderState,
  fs: WgpuEffectPassState,
  slotOffset: number,
  setUniforms: (f32: Float32Array, i32: Int32Array) => void,
): void {
  const f32Start = slotOffset / 4;
  const slotF32 = fs.uniformData.subarray(f32Start, f32Start + fs.uniformStride / 4);
  const slotI32 = fs.uniformDataI32.subarray(f32Start, f32Start + fs.uniformStride / 4);
  setUniforms(slotF32, slotI32);
  state.device.queue.writeBuffer(fs.uniformBuffer, slotOffset, fs.uniformData.buffer, slotOffset, fs.uniformStride);
}

function beginEffectPass(
  state: WgpuRenderState,
  dest: WgpuTextureRenderTarget | null,
  loadOp: WgpuLoadOp,
): WgpuRenderPassEncoder {
  const runtime = getWgpuRenderStateRuntime(state);
  if (runtime.commandEncoder === null) {
    throw new Error('No active command encoder — open a frame with beginWgpuRenderPass first');
  }
  // A fullscreen effect pass is recorded alongside the caller's pass rather than inside it, so the
  // caller's pass steps aside; endWgpuEffectPass resumes it once the chain has presented.
  const enclosing = getWgpuActiveRenderPass(state);
  if (enclosing !== null) suspendWgpuRenderPass(enclosing);

  // A null destination means "where the enclosing pass is drawing" — the screen, ordinarily. The view
  // comes from that pass rather than from a canvas view on the state, because the state does not know
  // which surface a frame is landing on.
  const view = dest !== null ? dest.view : enclosing!.colorView;
  const pass = runtime.commandEncoder.beginRenderPass({
    colorAttachments: [{ view, loadOp, storeOp: 'store', clearValue: { r: 0, g: 0, b: 0, a: 0 } }],
  });
  if (dest !== null) {
    pass.setViewport(0, 0, dest.width, dest.height, 0, 1);
  } else {
    const extent = getWgpuRenderPassViewport(state);
    pass.setViewport(0, 0, extent.width, extent.height, 0, 1);
  }
  return pass;
}

// Returns the GPURenderPipeline whose color target format matches `dest` (the canvas format when dest is
// null). Compiles and caches a per-format variant on demand so a pipeline built for the canvas format can
// still draw into an HDR (rgba16float) effect target without an attachment-format mismatch.
function resolveEffectPipeline(
  state: WgpuRenderState,
  pipeline: Readonly<WgpuEffectPipeline>,
  dest: WgpuTextureRenderTarget | null,
): WgpuRenderPipeline {
  const canvasFormat = getOrCreateEffectPassState(state).format;
  const targetFormat = dest !== null ? dest.format : canvasFormat;
  if (pipeline.compileForFormat === undefined || pipeline.variants === undefined || targetFormat === canvasFormat) {
    return pipeline.pipeline;
  }
  let variant = pipeline.variants.get(targetFormat);
  if (variant === undefined) {
    variant = pipeline.compileForFormat(targetFormat);
    pipeline.variants.set(targetFormat, variant);
  }
  return variant;
}

/** Clears a render target to fully transparent. Ends any active render pass. */
export function clearWgpuEffectTarget(state: WgpuRenderState, target: WgpuTextureRenderTarget): void {
  const pass = beginEffectPass(state, target, 'clear');
  pass.end();
}

export function createWgpuDualSourceEffectPipeline(
  state: WgpuRenderState,
  fragmentWGSL: string,
  blend: WgpuEffectBlendMode = 'premul',
): WgpuDualSourceEffectPipeline {
  const out = allocateEntity<WgpuEffectPipeline>();
  initializeWgpuDualSourceEffectPipeline(out, state, fragmentWGSL, blend);
  return out;
}

export function createWgpuEffectPipeline(
  state: WgpuRenderState,
  fragmentWGSL: string,
  blend: WgpuEffectBlendMode = 'premul',
): WgpuEffectPipeline {
  const out = allocateEntity<WgpuEffectPipeline>();
  initializeWgpuEffectPipeline(out, state, fragmentWGSL, blend);
  return out;
}

/**
 * Draws a full-screen pass reading from two source textures.
 * source0 binds to group 1, source1 to group 2.
 */
export function drawWgpuDualSourceEffectPass(
  state: WgpuRenderState,
  source0: WgpuTextureRenderTarget,
  source1: WgpuTextureRenderTarget,
  dest: WgpuTextureRenderTarget | null,
  pipeline: WgpuDualSourceEffectPipeline,
  setUniforms: (f32: Float32Array, i32: Int32Array) => void,
): void {
  const fs = getOrCreateEffectPassState(state);
  const { device } = state;

  const slotOffset = acquireUniformSlot(fs);
  writeUniformSlot(state, fs, slotOffset, setUniforms);

  const source0BG = getOrCreateTextureBG(fs, device, source0.view);
  const source1BG = getOrCreateTextureBG(fs, device, source1.view);

  const pass = beginEffectPass(state, dest, 'load');
  pass.setPipeline(resolveEffectPipeline(state, pipeline, dest));
  pass.setBindGroup(0, fs.uniformBG, [slotOffset]);
  pass.setBindGroup(1, source0BG);
  pass.setBindGroup(2, source1BG);
  pass.draw(6);
  pass.end();
}

/**
 * Draws a full-screen effect pass: reads from source (group 1), writes to dest.
 * `setUniforms` is called with Float32Array and Int32Array views into the current
 * ring-buffer slot for per-pass uniform uploads. Blend is premultiplied-alpha compositing.
 * Ends any active render pass; does not restore it.
 */
export function drawWgpuEffectPass(
  state: WgpuRenderState,
  source: WgpuTextureRenderTarget,
  dest: WgpuTextureRenderTarget | null,
  pipeline: WgpuEffectPipeline,
  setUniforms: (f32: Float32Array, i32: Int32Array) => void,
): void {
  const fs = getOrCreateEffectPassState(state);
  const { device } = state;

  const slotOffset = acquireUniformSlot(fs);
  writeUniformSlot(state, fs, slotOffset, setUniforms);

  const sourceBG = getOrCreateTextureBG(fs, device, source.view);

  const pass = beginEffectPass(state, dest, 'load');
  pass.setPipeline(resolveEffectPipeline(state, pipeline, dest));
  pass.setBindGroup(0, fs.uniformBG, [slotOffset]);
  pass.setBindGroup(1, sourceBG);
  pass.draw(6);
  pass.end();
}

function getBlendState(blend: WgpuEffectBlendMode): WgpuBlendState {
  if (blend === 'replace') return REPLACE_BLEND;
  if (blend === 'erase') return ERASE_BLEND;
  return PREMUL_BLEND;
}

/**
 * Returns the effect-pass state for the given render state, for use in shaders
 * that need to bind a custom texture (e.g., a gradient ramp) as group 2 or 3.
 */
export function getWgpuEffectPassState(state: WgpuRenderState): {
  uniformBuffer: WgpuBuffer;
  acquireSpan: (byteSize: number) => number;
  uniformBG: WgpuBindGroup;
  textureBGLayout: WgpuBindGroupLayout;
  uniformBGLayout: WgpuBindGroupLayout;
  sampler: WgpuSampler;
  acquireSlot: () => number;
  writeSlot: (offset: number, fn: (f32: Float32Array, i32: Int32Array) => void) => void;
  beginPass: (dest: WgpuTextureRenderTarget | null, loadOp: WgpuLoadOp) => WgpuRenderPassEncoder;
} {
  const fs = getOrCreateEffectPassState(state);
  return {
    uniformBuffer: fs.uniformBuffer,
    acquireSpan: (byteSize) => {
      const size = Math.ceil(byteSize / fs.uniformStride) * fs.uniformStride;
      const capacity = fs.uniformStride * fs.uniformSlots;
      if (!Number.isSafeInteger(byteSize) || byteSize <= 0 || size > capacity)
        throw new RangeError('Invalid uniform span');
      const offset = fs.uniformOffset + size > capacity ? 0 : fs.uniformOffset;
      fs.uniformOffset = (offset + size) % capacity;
      return offset;
    },
    uniformBG: fs.uniformBG,
    textureBGLayout: fs.textureBGLayout,
    uniformBGLayout: fs.uniformBGLayout,
    sampler: fs.sampler,
    acquireSlot: () => acquireUniformSlot(fs),
    writeSlot: (offset, fn) => writeUniformSlot(state, fs, offset, fn),
    beginPass: (dest, loadOp) => beginEffectPass(state, dest, loadOp),
  };
}

/** Compiles a dual-source WGSL effect pipeline (source0 = group 1, source1 = group 2). */
export function initializeWgpuDualSourceEffectPipeline(
  out: EntityConstruction<WgpuEffectPipeline>,
  state: WgpuRenderState,
  fragmentWGSL: string,
  blend: WgpuEffectBlendMode = 'premul',
): void {
  const fs = getOrCreateEffectPassState(state);
  const { device } = state;
  const shaderModule = device.createShaderModule({ code: EFFECT_VERTEX_WGSL + fragmentWGSL });
  const pipelineLayout = device.createPipelineLayout({
    bindGroupLayouts: [fs.uniformBGLayout, fs.textureBGLayout, fs.textureBGLayout],
  });
  const compileForFormat = (format: WgpuTextureFormat): WgpuRenderPipeline =>
    device.createRenderPipeline({
      layout: pipelineLayout,
      vertex: { module: shaderModule, entryPoint: 'vs_main' },
      fragment: {
        module: shaderModule,
        entryPoint: 'fs_main',
        targets: [{ format, blend: getBlendState(blend) }],
      },
      primitive: { topology: 'triangle-list' },
    });
  out.pipeline = compileForFormat(fs.format);
  out.blendMode = blend;
  out.compileForFormat = compileForFormat;
  out.variants = new Map();
}

function initializeWgpuEffectPipeline(
  out: EntityConstruction<WgpuEffectPipeline>,
  state: WgpuRenderState,
  fragmentWGSL: string,
  blend: WgpuEffectBlendMode = 'premul',
): void {
  const fs = getOrCreateEffectPassState(state);
  const { device } = state;
  const shaderModule = device.createShaderModule({ code: EFFECT_VERTEX_WGSL + fragmentWGSL });
  const pipelineLayout = device.createPipelineLayout({
    bindGroupLayouts: [fs.uniformBGLayout, fs.textureBGLayout],
  });
  const compileForFormat = (format: WgpuTextureFormat): WgpuRenderPipeline =>
    device.createRenderPipeline({
      layout: pipelineLayout,
      vertex: { module: shaderModule, entryPoint: 'vs_main' },
      fragment: {
        module: shaderModule,
        entryPoint: 'fs_main',
        targets: [{ format, blend: getBlendState(blend) }],
      },
      primitive: { topology: 'triangle-list' },
    });
  out.pipeline = compileForFormat(fs.format);
  out.blendMode = blend;
  out.compileForFormat = compileForFormat;
  out.variants = new Map();
}
