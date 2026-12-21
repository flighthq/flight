import { vi } from 'vitest';

import type {
  GlCustomDrawRange,
  GlCustomDrawRecorder,
  GlCustomIndexedDrawRange,
  GlCustomRenderPipeline,
  GlCustomRenderPipelineDescriptor,
  GlCustomShaderProgram,
  GlCustomTexture,
  GlCustomTextureDimension,
  GlCustomTextureFormat,
  GlRenderState,
} from './contract.render-gl-types.ts';
import {
  appendGlCustomRenderPipelineTextureUnit,
  appendGlCustomRenderPipelineUniformBlock,
  appendGlCustomRenderPipelineVertexAttribute,
  appendGlCustomRenderPipelineVertexBuffer,
  copyGlCustomTextureToTexture,
  createGlAttachmentTexture,
  createGlCustomBuffer,
  createGlCustomDrawRecorder,
  drawGlCustomDrawRecorder,
  drawGlCustomDrawRecorderBatch,
  drawGlCustomDrawRecorderIndexed,
  drawGlCustomDrawRecorderIndexedBatch,
  encodeGlCustomDrawRecorder,
  setGlCustomDrawRecorderBlendConstant,
  setGlCustomDrawRecorderIndexBuffer,
  setGlCustomDrawRecorderPipeline,
  setGlCustomDrawRecorderScissorRect,
  setGlCustomDrawRecorderStencilReference,
  setGlCustomDrawRecorderTexture,
  setGlCustomDrawRecorderUniformBuffer,
  setGlCustomDrawRecorderVertexBuffer,
  setGlCustomDrawRecorderViewport,
  createGlCustomRenderPipeline,
  createGlCustomRenderPipelineDescriptor,
  createGlCustomRenderTarget,
  createGlCustomSampler,
  createGlCustomSamplerDescriptor,
  createGlCustomShaderProgram,
  createGlCustomTexture,
  createGlCustomTextureDescriptor,
  createGlCustomTextureView,
  destroyGlCustomBuffer,
  destroyGlCustomRenderPipeline,
  destroyGlCustomSampler,
  destroyGlCustomShaderProgram,
  destroyGlCustomTexture,
  destroyGlCustomTextureView,
  explainGlCustomDrawBatch,
  explainGlCustomIndexedDrawBatch,
  drawGlCustom,
  drawGlCustomBatch,
  drawGlCustomIndexed,
  drawGlCustomIndexedBatch,
  explainGlCustomSamplerLodBias,
  explainGlCustomShaderProgram,
  explainGlCustomTexture,
  generateGlCustomTextureMipmaps,
  getGlCustomTextureDescriptor,
  getGlCustomTextureSampleCount,
  readGlCustomTexture,
  setGlCustomDrawBlendConstant,
  setGlCustomDrawIndexBuffer,
  setGlCustomDrawPipeline,
  setGlCustomDrawScissorRect,
  setGlCustomDrawStencilReference,
  setGlCustomDrawTexture,
  setGlCustomDrawUniformBuffer,
  setGlCustomDrawVertexBuffer,
  setGlCustomDrawViewport,
  setGlCustomRenderPipelineBlend,
  setGlCustomRenderPipelineColorWriteMask,
  setGlCustomRenderPipelineDepth,
  setGlCustomRenderPipelinePrimitive,
  setGlCustomRenderPipelineStencilFace,
  setGlCustomRenderPipelineStencilMasks,
  setGlCustomSamplerDescriptorAddressModes,
  setGlCustomSamplerDescriptorFilters,
  setGlCustomSamplerDescriptorLodBias,
  setGlCustomSamplerDescriptorLodClamps,
  setGlCustomSamplerDescriptorMaxAnisotropy,
  writeGlCustomBuffer,
  writeGlCustomTexture,
} from './glCustomDrawResources.ts';
import { GlCustomBufferUsage, GlCustomColorWrite } from './glCustomDrawResourcesTypes.ts';
import type { GlCustomDraw } from './glRenderPass.ts';
import { beginGlCustomDraw, beginGlRenderPass, endGlCustomDraw, endGlRenderPass } from './glRenderPass.ts';
import { createGlScreenRenderTarget } from './glRenderTarget.ts';
import { createGlState } from './glTestHelper.ts';

const VERTEX =
  '#version 300 es\nlayout(location = 0) in vec2 a_position;\nvoid main() { gl_Position = vec4(a_position, 0.0, 1.0); }';
const FRAGMENT = '#version 300 es\nprecision mediump float;\nout vec4 o_color;\nvoid main() { o_color = vec4(1.0); }';

function makeDescriptor(state: GlRenderState, stride: number): GlCustomRenderPipelineDescriptor {
  const descriptor = createGlCustomRenderPipelineDescriptor(makeProgram(state));
  appendGlCustomRenderPipelineVertexBuffer(descriptor, stride, 'vertex');
  appendGlCustomRenderPipelineVertexAttribute(descriptor, 'float32x2', 0, 0);
  return descriptor;
}

function makePipeline(state: GlRenderState, stride = 8): GlCustomRenderPipeline {
  return createGlCustomRenderPipeline(state, makeDescriptor(state, stride))!;
}

function makeProgram(state: GlRenderState): GlCustomShaderProgram {
  return createGlCustomShaderProgram(state, VERTEX, FRAGMENT)!;
}

// A render state on a 200x100 drawing buffer whose context reports the limits a real WebGL 2 context reports.
function makeState(): { gl: WebGL2RenderingContext; state: GlRenderState } {
  const { gl, state } = createGlState();
  const limits = new Map<number, unknown>([
    [gl.ACTIVE_TEXTURE, gl.TEXTURE0],
    [gl.MAX_COMBINED_TEXTURE_IMAGE_UNITS, 16],
    [gl.MAX_TEXTURE_SIZE, 4096],
    [gl.MAX_UNIFORM_BUFFER_BINDINGS, 24],
    [gl.MAX_VERTEX_ATTRIBS, 16],
    [gl.UNIFORM_BUFFER_OFFSET_ALIGNMENT, 256],
    [gl.UNPACK_ALIGNMENT, 4],
  ]);
  const base = vi.mocked(gl.getParameter).getMockImplementation()!;
  vi.mocked(gl.getParameter).mockImplementation((parameter: number) =>
    limits.has(parameter) ? limits.get(parameter) : base(parameter),
  );
  vi.mocked(gl.getUniformBlockIndex).mockImplementation((_, name) => (name === 'Globals' ? 0 : gl.INVALID_INDEX));
  vi.mocked(gl.getUniformLocation).mockImplementation((_, name) => (name === 'missing' ? null : {}));
  return { gl, state };
}

// A render state whose context stores 4 samples and completes every framebuffer.
function makeAttachmentState(): { gl: WebGL2RenderingContext; state: GlRenderState } {
  const made = makeState();
  const base = vi.mocked(made.gl.getParameter).getMockImplementation()!;
  vi.mocked(made.gl.getParameter).mockImplementation((parameter: number) =>
    parameter === made.gl.MAX_SAMPLES ? 4 : base(parameter),
  );
  vi.mocked(made.gl.checkFramebufferStatus).mockReturnValue(made.gl.FRAMEBUFFER_COMPLETE);
  // The shared WebGL fake has no blit or layer attachment; the copies here only record them.
  Object.assign(made.gl, { blitFramebuffer: vi.fn(), framebufferTextureLayer: vi.fn() });
  return made;
}

// A render state whose context reports BPTC (BC6H, BC7) compression and no other family.
function makeBptcState(): { gl: WebGL2RenderingContext; state: GlRenderState } {
  const made = makeState();
  const bptc = { COMPRESSED_RGBA_BPTC_UNORM_EXT: 0x8e8c, COMPRESSED_RGB_BPTC_UNSIGNED_FLOAT_EXT: 0x8e8f };
  vi.mocked(made.gl.getExtension).mockImplementation(((name: string) =>
    name === 'EXT_texture_compression_bptc' ? bptc : null) as WebGL2RenderingContext['getExtension']);
  return made;
}

function makeTexture(
  state: GlRenderState,
  dimension: GlCustomTextureDimension,
  layers: number,
  mips: number,
): GlCustomTexture | null {
  return createGlCustomTexture(state, createGlCustomTextureDescriptor(dimension, 'rgba8unorm', 8, 8, layers, mips));
}

// A pipeline whose stencil test replaces the stored value with the reference.
function makeStencilPipeline(state: GlRenderState): GlCustomRenderPipeline {
  const descriptor = makeDescriptor(state, 8);
  setGlCustomRenderPipelineStencilFace(descriptor, 'both', 'always', 'keep', 'keep', 'replace');
  setGlCustomRenderPipelineStencilMasks(descriptor, 0xff, 0xff);
  return createGlCustomRenderPipeline(state, descriptor)!;
}

// Runs a custom draw on a caller-owned target whose depth attachment has `depthFormat`.
function range(vertexCount: number, firstVertex: number): GlCustomDrawRange {
  return { firstInstance: 0, firstVertex, instanceCount: 1, vertexCount };
}

function indexedRange(indexCount: number, firstIndex: number, baseVertex: number): GlCustomIndexedDrawRange {
  return { baseVertex, firstIndex, firstInstance: 0, indexCount, instanceCount: 1 };
}

// Records into a recorder created from one custom draw, then replays it into a second draw on the same pass.
function recordAndEncode(state: GlRenderState, record: (recorder: GlCustomDrawRecorder) => void): boolean {
  const pass = beginGlRenderPass(state, createGlScreenRenderTarget(state.gl));
  const first = beginGlCustomDraw(state)!;
  const recorder = createGlCustomDrawRecorder(first);
  endGlCustomDraw(first);
  record(recorder);
  const draw = beginGlCustomDraw(state)!;
  const encoded = encodeGlCustomDrawRecorder(draw, recorder);
  endGlCustomDraw(draw);
  endGlRenderPass(pass);
  return encoded;
}

function withCallerTargetDraw(
  state: GlRenderState,
  depthFormat: GlCustomTextureFormat,
  run: (draw: GlCustomDraw) => void,
): void {
  const color = createGlAttachmentTexture(state, 16, 12, 'rgba8unorm', 1)!;
  const depth = createGlAttachmentTexture(state, 16, 12, depthFormat, 1)!;
  const target = createGlCustomRenderTarget(state, color, depth, null)!;
  const pass = beginGlRenderPass(state, target);
  const draw = beginGlCustomDraw(state)!;
  run(draw);
  endGlCustomDraw(draw);
  endGlRenderPass(pass);
}

function withDraw(state: GlRenderState, run: (draw: GlCustomDraw) => void): void {
  const target = createGlScreenRenderTarget(state.gl);
  const pass = beginGlRenderPass(state, target);
  const draw = beginGlCustomDraw(state)!;
  run(draw);
  endGlCustomDraw(draw);
  endGlRenderPass(pass);
}

describe('appendGlCustomRenderPipelineTextureUnit', () => {
  it('appends a named unit and refuses empty or repeated names and units', () => {
    const { state } = makeState();
    const descriptor = createGlCustomRenderPipelineDescriptor(makeProgram(state));
    expect(appendGlCustomRenderPipelineTextureUnit(descriptor, 'u_image', 2)).toBe(true);
    expect(appendGlCustomRenderPipelineTextureUnit(descriptor, '', 3)).toBe(false);
    expect(appendGlCustomRenderPipelineTextureUnit(descriptor, 'u_image', 3)).toBe(false);
    expect(appendGlCustomRenderPipelineTextureUnit(descriptor, 'u_mask', 2)).toBe(false);
    expect(descriptor.textureUnits).toEqual([['u_image', 2]]);
  });
});

describe('appendGlCustomRenderPipelineUniformBlock', () => {
  it('appends a named block and refuses empty or repeated names', () => {
    const { state } = makeState();
    const descriptor = createGlCustomRenderPipelineDescriptor(makeProgram(state));
    expect(appendGlCustomRenderPipelineUniformBlock(descriptor, 'Globals', 1)).toBe(true);
    expect(appendGlCustomRenderPipelineUniformBlock(descriptor, 'Locals', 1)).toBe(true);
    expect(appendGlCustomRenderPipelineUniformBlock(descriptor, '', 2)).toBe(false);
    expect(appendGlCustomRenderPipelineUniformBlock(descriptor, 'Globals', 2)).toBe(false);
    expect(descriptor.uniformBlocks).toHaveLength(2);
  });
});

describe('appendGlCustomRenderPipelineVertexAttribute', () => {
  it('appends to the last layout inside its stride', () => {
    const { state } = makeState();
    const descriptor = createGlCustomRenderPipelineDescriptor(makeProgram(state));
    expect(appendGlCustomRenderPipelineVertexAttribute(descriptor, 'float32x2', 0, 0)).toBe(false);
    appendGlCustomRenderPipelineVertexBuffer(descriptor, 12, 'vertex');
    expect(appendGlCustomRenderPipelineVertexAttribute(descriptor, 'float32x2', 0, 0)).toBe(true);
    expect(appendGlCustomRenderPipelineVertexAttribute(descriptor, 'unorm8x4', 8, 1)).toBe(true);
    expect(appendGlCustomRenderPipelineVertexAttribute(descriptor, 'float32x2', 8, 2)).toBe(false);
    expect(descriptor.vertexBuffers[0].attributes).toHaveLength(2);
  });

  it('accepts any offset on a layout without a stride', () => {
    const { state } = makeState();
    const descriptor = createGlCustomRenderPipelineDescriptor(makeProgram(state));
    appendGlCustomRenderPipelineVertexBuffer(descriptor, 0, 'instance');
    expect(appendGlCustomRenderPipelineVertexAttribute(descriptor, 'float32x4', 64, 3)).toBe(true);
  });
});

describe('appendGlCustomRenderPipelineVertexBuffer', () => {
  it('appends a layout that later attributes belong to', () => {
    const { state } = makeState();
    const descriptor = createGlCustomRenderPipelineDescriptor(makeProgram(state));
    expect(appendGlCustomRenderPipelineVertexBuffer(descriptor, 8, 'vertex')).toBe(true);
    expect(appendGlCustomRenderPipelineVertexBuffer(descriptor, 16, 'instance')).toBe(true);
    appendGlCustomRenderPipelineVertexAttribute(descriptor, 'float32x4', 0, 1);
    expect(descriptor.vertexBuffers[0].attributes).toHaveLength(0);
    expect(descriptor.vertexBuffers[1]).toEqual({
      attributes: [{ format: 'float32x4', offset: 0, shaderLocation: 1 }],
      stepMode: 'instance',
      stride: 16,
    });
    expect(appendGlCustomRenderPipelineVertexBuffer(descriptor, -4, 'vertex')).toBe(false);
  });
});

describe('copyGlCustomTextureToTexture', () => {
  it('blits each layer between matching regions and restores the scissor', () => {
    const { gl, state } = makeAttachmentState();
    const array = (layers: number) =>
      createGlCustomTexture(state, createGlCustomTextureDescriptor('2d-array', 'rgba8unorm', 8, 8, layers, 1))!;
    const source = array(3);
    const destination = array(2);
    gl.enable(gl.SCISSOR_TEST);
    expect(copyGlCustomTextureToTexture(state, source, 0, 1, 2, 1, destination, 0, 4, 0, 0, 3, 4, 2)).toBe(true);
    expect(vi.mocked(gl.framebufferTextureLayer).mock.calls.map((call) => call[4])).toEqual([1, 0, 2, 1]);
    expect(gl.blitFramebuffer).toHaveBeenLastCalledWith(1, 2, 4, 6, 4, 0, 7, 4, gl.COLOR_BUFFER_BIT, gl.NEAREST);
    expect(gl.blitFramebuffer).toHaveBeenCalledTimes(2);
    expect(gl.isEnabled(gl.SCISSOR_TEST)).toBe(true);
    expect(gl.deleteFramebuffer).toHaveBeenCalledTimes(2);
  });

  it('refuses mismatched formats, regions outside a level and unreadable textures', () => {
    const { state } = makeAttachmentState();
    const color = createGlAttachmentTexture(state, 8, 4, 'rgba8unorm', 1)!;
    const other = createGlAttachmentTexture(state, 8, 4, 'r8unorm', 1)!;
    const depth = createGlAttachmentTexture(state, 8, 4, 'depth24plus', 1)!;
    const multisampled = createGlAttachmentTexture(state, 8, 4, 'rgba8unorm', 4)!;
    const copy = (source: GlCustomTexture, destination: GlCustomTexture, x: number, width: number) =>
      copyGlCustomTextureToTexture(state, source, 0, x, 0, 0, destination, 0, 0, 0, 0, width, 4, 1);
    expect(copy(color, color, 0, 8)).toBe(true);
    expect(copy(color, other, 0, 8)).toBe(false);
    expect(copy(color, color, 1, 8)).toBe(false);
    expect(copy(color, color, 0, 0)).toBe(false);
    expect(copy(depth, depth, 0, 8)).toBe(false);
    expect(copy(multisampled, color, 0, 8)).toBe(false);
  });
});

describe('createGlAttachmentTexture', () => {
  it('stores a sampleable texture or a renderbuffer by format and sample count', () => {
    const { gl, state } = makeAttachmentState();
    const color = createGlAttachmentTexture(state, 8, 4, 'rgba8unorm', 1)!;
    expect(gl.texStorage2D).toHaveBeenLastCalledWith(gl.TEXTURE_2D, 1, gl.RGBA8, 8, 4);
    expect(createGlCustomTextureView(color, 0, 1)).not.toBeNull();
    const depth = createGlAttachmentTexture(state, 8, 4, 'depth24plus', 1)!;
    expect(gl.texStorage2D).toHaveBeenLastCalledWith(gl.TEXTURE_2D, 1, gl.DEPTH_COMPONENT24, 8, 4);
    expect(createGlCustomTextureView(depth, 0, 1)).not.toBeNull();
    const stencil = createGlAttachmentTexture(state, 8, 4, 'stencil8', 1)!;
    expect(gl.renderbufferStorageMultisample).toHaveBeenLastCalledWith(gl.RENDERBUFFER, 0, gl.STENCIL_INDEX8, 8, 4);
    expect(createGlCustomTextureView(stencil, 0, 1)).toBeNull();
    const multisampled = createGlAttachmentTexture(state, 8, 4, 'rgba8unorm', 4)!;
    expect(gl.renderbufferStorageMultisample).toHaveBeenLastCalledWith(gl.RENDERBUFFER, 4, gl.RGBA8, 8, 4);
    expect(multisampled.sampleCount).toBe(4);
    expect(multisampled.native).toBeNull();
    expect(createGlCustomTextureView(multisampled, 0, 1)).toBeNull();
    expect(writeGlCustomTexture(state, multisampled, 0, [0, 0, 0], [8, 4, 1], new Uint8Array(128))).toBe(false);
    destroyGlCustomTexture(multisampled);
    expect(gl.deleteRenderbuffer).toHaveBeenCalledWith(multisampled.renderbuffer);
  });

  it('refuses a compressed format, an unsupported sample count or an empty extent', () => {
    const { state } = makeAttachmentState();
    expect(createGlAttachmentTexture(state, 8, 4, 'bc1-rgba-unorm', 1)).toBeNull();
    expect(createGlAttachmentTexture(state, 8, 4, 'rgba8unorm', 2)).toBeNull();
    expect(createGlAttachmentTexture(state, 0, 4, 'rgba8unorm', 1)).toBeNull();
    const { gl, state: oneSample } = makeState();
    const base = vi.mocked(gl.getParameter).getMockImplementation()!;
    vi.mocked(gl.getParameter).mockImplementation((parameter: number) =>
      parameter === gl.MAX_SAMPLES ? 1 : base(parameter),
    );
    expect(createGlAttachmentTexture(oneSample, 8, 4, 'rgba8unorm', 4)).toBeNull();
  });
});

describe('createGlCustomBuffer', () => {
  it('allocates through the copy-write target and refuses bad sizes and usages', () => {
    const { gl, state } = makeState();
    vi.mocked(gl.bindBuffer).mockClear();
    const buffer = createGlCustomBuffer(state, 16, GlCustomBufferUsage.VERTEX)!;
    expect(buffer.size).toBe(16);
    expect(buffer.shadow).toBeNull();
    expect(gl.bufferData).toHaveBeenCalledWith(gl.COPY_WRITE_BUFFER, 16, gl.DYNAMIC_DRAW);
    expect(vi.mocked(gl.bindBuffer).mock.calls.every(([target]) => target === gl.COPY_WRITE_BUFFER)).toBe(true);
    vi.mocked(gl.bindBuffer).mockClear();
    expect(createGlCustomBuffer(state, 16, GlCustomBufferUsage.INDEX)!.shadow).toHaveLength(16);
    // WebGL 2 fixes an index buffer's type at its first bind, so it uploads through the element target
    // of the default vertex array and takes no other usage.
    expect(gl.bindBuffer).toHaveBeenCalledWith(gl.ELEMENT_ARRAY_BUFFER, expect.anything());
    expect(gl.bindVertexArray).toHaveBeenCalledWith(null);
    expect(createGlCustomBuffer(state, 16, GlCustomBufferUsage.INDEX | GlCustomBufferUsage.VERTEX)).toBeNull();
    expect(createGlCustomBuffer(state, 0, GlCustomBufferUsage.VERTEX)).toBeNull();
    expect(createGlCustomBuffer(state, 6, GlCustomBufferUsage.VERTEX)).toBeNull();
    expect(createGlCustomBuffer(state, 16, 0)).toBeNull();
    expect(createGlCustomBuffer(state, 16, 8)).toBeNull();
  });
});

describe('createGlCustomDrawRecorder', () => {
  it("checks commands against the draw's limits and target", () => {
    const { state } = makeState();
    const buffer = createGlCustomBuffer(state, 16, GlCustomBufferUsage.VERTEX)!;
    recordAndEncode(state, (recorder) => {
      expect(setGlCustomDrawRecorderVertexBuffer(recorder, 15, buffer, 0)).toBe(true);
      expect(setGlCustomDrawRecorderVertexBuffer(recorder, 16, buffer, 0)).toBe(false);
      expect(setGlCustomDrawRecorderScissorRect(recorder, 0, 0, 200, 100)).toBe(true);
      expect(setGlCustomDrawRecorderScissorRect(recorder, 0, 0, 201, 100)).toBe(false);
    });
  });

  it('never replays a recorder created from a draw that has ended', () => {
    const { gl, state } = makeState();
    const pipeline = makePipeline(state);
    const pass = beginGlRenderPass(state, createGlScreenRenderTarget(gl));
    const ended = beginGlCustomDraw(state)!;
    endGlCustomDraw(ended);
    const recorder = createGlCustomDrawRecorder(ended);
    expect(setGlCustomDrawRecorderPipeline(recorder, pipeline)).toBe(true);
    expect(setGlCustomDrawRecorderScissorRect(recorder, 0, 0, 1, 1)).toBe(false);
    const draw = beginGlCustomDraw(state)!;
    expect(encodeGlCustomDrawRecorder(draw, recorder)).toBe(false);
    endGlCustomDraw(draw);
    endGlRenderPass(pass);
  });
});

describe('createGlCustomRenderPipeline', () => {
  it('resolves uniform blocks and sampler uniforms against the program', () => {
    const { state } = makeState();
    const descriptor = makeDescriptor(state, 8);
    appendGlCustomRenderPipelineUniformBlock(descriptor, 'Globals', 3);
    appendGlCustomRenderPipelineTextureUnit(descriptor, 'u_image', 1);
    const pipeline = createGlCustomRenderPipeline(state, descriptor)!;
    expect(pipeline.uniformBlockIndices).toEqual([[0, 3]]);
    expect(pipeline.samplerLocations.map(([, unit]) => unit)).toEqual([1]);
    descriptor.topology = 'point-list';
    expect(pipeline.descriptor.topology).toBe('triangle-list');
  });

  it('refuses misaligned or overlapping attributes, unknown names and out-of-range bind points', () => {
    const { state } = makeState();
    const misaligned = makeDescriptor(state, 12);
    appendGlCustomRenderPipelineVertexAttribute(misaligned, 'float32', 2, 1);
    expect(createGlCustomRenderPipeline(state, misaligned)).toBeNull();
    const repeated = makeDescriptor(state, 16);
    appendGlCustomRenderPipelineVertexAttribute(repeated, 'float32x2', 8, 0);
    expect(createGlCustomRenderPipeline(state, repeated)).toBeNull();
    const unknownBlock = makeDescriptor(state, 8);
    appendGlCustomRenderPipelineUniformBlock(unknownBlock, 'Other', 0);
    expect(createGlCustomRenderPipeline(state, unknownBlock)).toBeNull();
    const unknownSampler = makeDescriptor(state, 8);
    appendGlCustomRenderPipelineTextureUnit(unknownSampler, 'missing', 0);
    expect(createGlCustomRenderPipeline(state, unknownSampler)).toBeNull();
    const farBinding = makeDescriptor(state, 8);
    appendGlCustomRenderPipelineUniformBlock(farBinding, 'Globals', 24);
    expect(createGlCustomRenderPipeline(state, farBinding)).toBeNull();
    const farLocation = makeDescriptor(state, 0);
    appendGlCustomRenderPipelineVertexAttribute(farLocation, 'float32', 0, 16);
    expect(createGlCustomRenderPipeline(state, farLocation)).toBeNull();
  });
});

describe('createGlCustomRenderPipelineDescriptor', () => {
  it('starts empty with default state and builds a drawable pipeline', () => {
    const { gl, state } = makeState();
    const descriptor = createGlCustomRenderPipelineDescriptor(makeProgram(state));
    expect(descriptor).toMatchObject({
      blend: null,
      colorWriteMask: GlCustomColorWrite.ALL,
      cullMode: 'none',
      depthCompare: 'always',
      depthWrite: false,
      frontFace: 'ccw',
      textureUnits: [],
      topology: 'triangle-list',
      uniformBlocks: [],
      vertexBuffers: [],
    });
    appendGlCustomRenderPipelineVertexBuffer(descriptor, 8, 'vertex');
    appendGlCustomRenderPipelineVertexAttribute(descriptor, 'float32x2', 0, 0);
    const pipeline = createGlCustomRenderPipeline(state, descriptor)!;
    const buffer = createGlCustomBuffer(state, 24, GlCustomBufferUsage.VERTEX)!;
    withDraw(state, (draw) => {
      expect(setGlCustomDrawPipeline(draw, pipeline)).toBe(true);
      expect(setGlCustomDrawVertexBuffer(draw, 0, buffer, 0)).toBe(true);
      expect(drawGlCustom(draw, 3, 1, 0, 0)).toBe(true);
    });
    expect(gl.drawArraysInstanced).toHaveBeenCalledWith(gl.TRIANGLES, 0, 3, 1);
  });
});

describe('createGlCustomRenderTarget', () => {
  it('attaches single-sampled caller textures and samples the colour', () => {
    const { gl, state } = makeAttachmentState();
    const color = createGlAttachmentTexture(state, 8, 4, 'rgba8unorm', 1)!;
    const depth = createGlAttachmentTexture(state, 8, 4, 'depth24plus-stencil8', 1)!;
    vi.mocked(gl.framebufferTexture2D).mockClear();
    const target = createGlCustomRenderTarget(state, color, depth, null)!;
    expect(vi.mocked(gl.framebufferTexture2D).mock.calls.map((call) => call[1])).toEqual([
      gl.COLOR_ATTACHMENT0,
      gl.DEPTH_STENCIL_ATTACHMENT,
    ]);
    expect(target.callerOwned).toBe(true);
    expect(target.texture).toBe(color.native);
    expect(target.depthTexture).toBe(depth.native);
    expect(target.resolveFramebuffer).toBeNull();
  });

  it('resolves a multisampled target into its resolve texture', () => {
    const { gl, state } = makeAttachmentState();
    const color = createGlAttachmentTexture(state, 8, 4, 'rgba8unorm', 4)!;
    const depth = createGlAttachmentTexture(state, 8, 4, 'depth24plus-stencil8', 4)!;
    const resolve = createGlAttachmentTexture(state, 8, 4, 'rgba8unorm', 1)!;
    const target = createGlCustomRenderTarget(state, color, depth, resolve)!;
    expect(gl.framebufferRenderbuffer).toHaveBeenCalledTimes(2);
    expect(target.texture).toBe(resolve.native);
    expect(target.colorRenderbuffers).toEqual([color.renderbuffer]);
    expect(target.resolveFramebuffer).not.toBeNull();
    expect(target.sampleCount).toBe(4);
  });

  it('refuses mismatched attachments and an incomplete framebuffer', () => {
    const { gl, state } = makeAttachmentState();
    const color = createGlAttachmentTexture(state, 8, 4, 'rgba8unorm', 1)!;
    const depth = createGlAttachmentTexture(state, 8, 4, 'depth24plus', 1)!;
    const wide = createGlAttachmentTexture(state, 16, 4, 'depth24plus', 1)!;
    const color4 = createGlAttachmentTexture(state, 8, 4, 'rgba8unorm', 4)!;
    const depth4 = createGlAttachmentTexture(state, 8, 4, 'depth24plus', 4)!;
    const resolveR8 = createGlAttachmentTexture(state, 8, 4, 'r8unorm', 1)!;
    expect(createGlCustomRenderTarget(state, depth, depth, null)).toBeNull();
    expect(createGlCustomRenderTarget(state, color, color, null)).toBeNull();
    expect(createGlCustomRenderTarget(state, color, wide, null)).toBeNull();
    expect(createGlCustomRenderTarget(state, color, depth4, null)).toBeNull();
    expect(createGlCustomRenderTarget(state, color4, depth4, null)).toBeNull();
    expect(createGlCustomRenderTarget(state, color, depth, color)).toBeNull();
    expect(createGlCustomRenderTarget(state, color4, depth4, resolveR8)).toBeNull();
    vi.mocked(gl.checkFramebufferStatus).mockReturnValue(0);
    vi.mocked(gl.deleteFramebuffer).mockClear();
    expect(createGlCustomRenderTarget(state, color, depth, null)).toBeNull();
    expect(gl.deleteFramebuffer).toHaveBeenCalledTimes(1);
  });
});

describe('createGlCustomSampler', () => {
  it('configures filtering, addressing and LOD on a sampler object', () => {
    const { gl, state } = makeState();
    const descriptor = createGlCustomSamplerDescriptor('linear', 'repeat');
    descriptor.mipmapFilter = 'nearest';
    descriptor.addressModeV = 'clamp-to-edge';
    descriptor.lodMaxClamp = 4;
    const sampler = createGlCustomSampler(state, descriptor)!;
    expect(gl.samplerParameteri).toHaveBeenCalledWith(sampler.native, gl.TEXTURE_MIN_FILTER, gl.LINEAR_MIPMAP_NEAREST);
    expect(gl.samplerParameteri).toHaveBeenCalledWith(sampler.native, gl.TEXTURE_WRAP_S, gl.REPEAT);
    expect(gl.samplerParameteri).toHaveBeenCalledWith(sampler.native, gl.TEXTURE_WRAP_T, gl.CLAMP_TO_EDGE);
    expect(gl.samplerParameterf).toHaveBeenCalledWith(sampler.native, gl.TEXTURE_MAX_LOD, 4);
  });

  it('refuses a bad LOD range, anisotropy outside 1 to 16 or with a nearest filter, and anisotropy without the extension', () => {
    const { gl, state } = makeState();
    const nearest = createGlCustomSamplerDescriptor('nearest', 'clamp-to-edge');
    const linear = createGlCustomSamplerDescriptor('linear', 'clamp-to-edge');
    expect(createGlCustomSampler(state, { ...nearest, lodMinClamp: -1 })).toBeNull();
    expect(createGlCustomSampler(state, { ...nearest, lodMinClamp: Number.NaN })).toBeNull();
    expect(createGlCustomSampler(state, { ...nearest, lodMaxClamp: -1 })).toBeNull();
    expect(createGlCustomSampler(state, { ...linear, maxAnisotropy: 0 })).toBeNull();
    expect(createGlCustomSampler(state, { ...linear, maxAnisotropy: 17 })).toBeNull();
    expect(createGlCustomSampler(state, { ...linear, maxAnisotropy: 2.5 })).toBeNull();
    expect(createGlCustomSampler(state, { ...nearest, maxAnisotropy: 4 })).toBeNull();
    vi.mocked(gl.getExtension).mockReturnValue(null);
    expect(createGlCustomSampler(state, { ...linear, maxAnisotropy: 4 })).toBeNull();
  });
});

describe('createGlCustomSamplerDescriptor', () => {
  it('filters and addresses uniformly with every mip level reachable', () => {
    expect(createGlCustomSamplerDescriptor('linear', 'mirror-repeat')).toEqual({
      addressModeU: 'mirror-repeat',
      addressModeV: 'mirror-repeat',
      addressModeW: 'mirror-repeat',
      lodMaxClamp: 32,
      lodMinClamp: 0,
      magFilter: 'linear',
      maxAnisotropy: 1,
      minFilter: 'linear',
      mipmapFilter: 'linear',
    });
  });
});

describe('createGlCustomShaderProgram', () => {
  it('links the sources and returns null when they fail to build', () => {
    const { gl, state } = makeState();
    expect(createGlCustomShaderProgram(state, VERTEX, FRAGMENT)).not.toBeNull();
    vi.mocked(gl.getShaderParameter).mockReturnValue(false);
    expect(createGlCustomShaderProgram(state, VERTEX, 'not glsl')).toBeNull();
  });
});

describe('createGlCustomTexture', () => {
  it('allocates immutable storage and enforces the shape and mip chain', () => {
    const { gl, state } = makeState();
    expect(makeTexture(state, '2d', 1, 4)).not.toBeNull();
    expect(gl.texStorage2D).toHaveBeenCalledWith(gl.TEXTURE_2D, 4, gl.RGBA8, 8, 8);
    expect(makeTexture(state, '2d-array', 3, 1)).not.toBeNull();
    expect(gl.texStorage3D).toHaveBeenCalledWith(gl.TEXTURE_2D_ARRAY, 1, gl.RGBA8, 8, 8, 3);
    expect(makeTexture(state, 'cube', 6, 1)).not.toBeNull();
    expect(makeTexture(state, '2d', 2, 1)).toBeNull();
    expect(makeTexture(state, 'cube', 5, 1)).toBeNull();
    expect(makeTexture(state, '2d', 1, 5)).toBeNull();
    expect(makeTexture(state, '2d', 1, 0)).toBeNull();
  });

  it('allocates a compressed format only when the context reports its family', () => {
    const bc7 = createGlCustomTextureDescriptor('2d-array', 'bc7-rgba-unorm', 8, 8, 2, 1);
    expect(createGlCustomTexture(makeState().state, bc7)).toBeNull();
    const { gl, state } = makeBptcState();
    expect(createGlCustomTexture(state, bc7)).not.toBeNull();
    expect(gl.texStorage3D).toHaveBeenLastCalledWith(gl.TEXTURE_2D_ARRAY, 1, 0x8e8c, 8, 8, 2);
    expect(
      createGlCustomTexture(state, createGlCustomTextureDescriptor('2d', 'bc1-rgba-unorm', 8, 8, 1, 1)),
    ).toBeNull();
  });
});

describe('createGlCustomTextureDescriptor', () => {
  it('carries its arguments into a creatable descriptor', () => {
    const { state } = makeState();
    const descriptor = createGlCustomTextureDescriptor('2d-array', 'r8unorm', 8, 4, 3, 2);
    expect(descriptor).toEqual({
      depthOrArrayLayers: 3,
      dimension: '2d-array',
      format: 'r8unorm',
      height: 4,
      mipLevelCount: 2,
      width: 8,
    });
    expect(createGlCustomTexture(state, descriptor)).not.toBeNull();
  });
});

describe('createGlCustomTextureView', () => {
  it('views a range of levels inside the texture', () => {
    const { state } = makeState();
    const texture = makeTexture(state, '2d', 1, 4)!;
    expect(createGlCustomTextureView(texture, 1, 2)).toEqual({ baseMipLevel: 1, mipLevelCount: 2, texture });
    expect(createGlCustomTextureView(texture, 3, 2)).toBeNull();
    expect(createGlCustomTextureView(texture, 0, 0)).toBeNull();
  });
});

describe('destroyGlCustomBuffer', () => {
  it('deletes the GL buffer once', () => {
    const { gl, state } = makeState();
    const buffer = createGlCustomBuffer(state, 16, GlCustomBufferUsage.VERTEX)!;
    destroyGlCustomBuffer(buffer);
    destroyGlCustomBuffer(buffer);
    expect(gl.deleteBuffer).toHaveBeenCalledTimes(1);
  });
});

describe('destroyGlCustomRenderPipeline', () => {
  it('releases the program the pipeline holds', () => {
    const { gl, state } = makeState();
    const descriptor = makeDescriptor(state, 8);
    const pipeline = createGlCustomRenderPipeline(state, descriptor)!;
    destroyGlCustomShaderProgram(descriptor.program);
    expect(gl.deleteProgram).not.toHaveBeenCalled();
    destroyGlCustomRenderPipeline(pipeline);
    destroyGlCustomRenderPipeline(pipeline);
    expect(gl.deleteProgram).toHaveBeenCalledTimes(1);
  });
});

describe('destroyGlCustomSampler', () => {
  it('deletes the GL sampler once', () => {
    const { gl, state } = makeState();
    const sampler = createGlCustomSampler(state, createGlCustomSamplerDescriptor('linear', 'repeat'))!;
    destroyGlCustomSampler(sampler);
    destroyGlCustomSampler(sampler);
    expect(gl.deleteSampler).toHaveBeenCalledTimes(1);
  });
});

describe('destroyGlCustomShaderProgram', () => {
  it('deletes an unheld program at once', () => {
    const { gl, state } = makeState();
    destroyGlCustomShaderProgram(makeProgram(state));
    expect(gl.deleteProgram).toHaveBeenCalledTimes(1);
  });
});

describe('destroyGlCustomTexture', () => {
  it('defers the deletion until the last view is destroyed', () => {
    const { gl, state } = makeState();
    const texture = makeTexture(state, '2d', 1, 1)!;
    const view = createGlCustomTextureView(texture, 0, 1)!;
    destroyGlCustomTexture(texture);
    expect(gl.deleteTexture).not.toHaveBeenCalled();
    destroyGlCustomTextureView(view);
    expect(gl.deleteTexture).toHaveBeenCalledTimes(1);
  });
});

describe('destroyGlCustomTextureView', () => {
  it('releases its texture hold only once', () => {
    const { gl, state } = makeState();
    const texture = makeTexture(state, '2d', 1, 1)!;
    const view = createGlCustomTextureView(texture, 0, 1)!;
    destroyGlCustomTextureView(view);
    destroyGlCustomTextureView(view);
    expect(gl.deleteTexture).not.toHaveBeenCalled();
    destroyGlCustomTexture(texture);
    expect(gl.deleteTexture).toHaveBeenCalledTimes(1);
  });
});

describe('drawGlCustom', () => {
  it('draws inside the bound buffers and refuses reads past them', () => {
    const { gl, state } = makeState();
    const pipeline = makePipeline(state);
    const buffer = createGlCustomBuffer(state, 24, GlCustomBufferUsage.VERTEX)!;
    withDraw(state, (draw) => {
      expect(drawGlCustom(draw, 3, 1, 0, 0)).toBe(false);
      setGlCustomDrawPipeline(draw, pipeline);
      expect(drawGlCustom(draw, 3, 1, 0, 0)).toBe(false);
      setGlCustomDrawVertexBuffer(draw, 0, buffer, 0);
      expect(drawGlCustom(draw, 4, 1, 0, 0)).toBe(false);
      expect(drawGlCustom(draw, 3, 1, 0, 0)).toBe(true);
      expect(drawGlCustom(draw, 0, 1, 0, 0)).toBe(true);
    });
    expect(gl.drawArraysInstanced).toHaveBeenCalledTimes(1);
    expect(gl.vertexAttribPointer).toHaveBeenCalledWith(0, 2, gl.FLOAT, false, 8, 0);
  });

  it('folds the first instance into instance attribute offsets', () => {
    const { gl, state } = makeState();
    const descriptor = createGlCustomRenderPipelineDescriptor(makeProgram(state));
    appendGlCustomRenderPipelineVertexBuffer(descriptor, 16, 'instance');
    appendGlCustomRenderPipelineVertexAttribute(descriptor, 'uint32x4', 0, 2);
    const pipeline = createGlCustomRenderPipeline(state, descriptor)!;
    const buffer = createGlCustomBuffer(state, 64, GlCustomBufferUsage.VERTEX)!;
    withDraw(state, (draw) => {
      setGlCustomDrawPipeline(draw, pipeline);
      setGlCustomDrawVertexBuffer(draw, 0, buffer, 0);
      expect(drawGlCustom(draw, 6, 2, 0, 2)).toBe(true);
      expect(drawGlCustom(draw, 6, 2, 0, 3)).toBe(false);
    });
    expect(gl.vertexAttribIPointer).toHaveBeenCalledWith(2, 4, gl.UNSIGNED_INT, 16, 32);
    expect(gl.vertexAttribDivisor).toHaveBeenCalledWith(2, 1);
  });
});

describe('drawGlCustomBatch', () => {
  it('draws every range or none when one is refused', () => {
    const { gl, state } = makeState();
    const pipeline = makePipeline(state);
    const vertices = createGlCustomBuffer(state, 24, GlCustomBufferUsage.VERTEX)!;
    withDraw(state, (draw) => {
      expect(drawGlCustomBatch(draw, [range(3, 0)], [])).toBe(false);
      setGlCustomDrawPipeline(draw, pipeline);
      setGlCustomDrawVertexBuffer(draw, 0, vertices, 0);
      expect(drawGlCustomBatch(draw, [range(3, 0), range(2, 1)], [])).toBe(true);
      expect(vi.mocked(gl.drawArraysInstanced).mock.calls).toEqual([
        [gl.TRIANGLES, 0, 3, 1],
        [gl.TRIANGLES, 1, 2, 1],
      ]);
      vi.mocked(gl.drawArraysInstanced).mockClear();
      expect(drawGlCustomBatch(draw, [range(3, 0), range(3, 1)], [])).toBe(false);
      expect(drawGlCustomBatch(draw, [], [])).toBe(true);
      expect(gl.drawArraysInstanced).not.toHaveBeenCalled();
    });
  });

  it("rebinds each uniform buffer at each range's dynamic offset", () => {
    const { gl, state } = makeState();
    const pipeline = makePipeline(state);
    const vertices = createGlCustomBuffer(state, 24, GlCustomBufferUsage.VERTEX)!;
    const uniforms = createGlCustomBuffer(state, 1024, GlCustomBufferUsage.UNIFORM)!;
    withDraw(state, (draw) => {
      setGlCustomDrawPipeline(draw, pipeline);
      setGlCustomDrawVertexBuffer(draw, 0, vertices, 0);
      expect(setGlCustomDrawUniformBuffer(draw, 3, uniforms, 256, 64)).toBe(true);
      expect(setGlCustomDrawUniformBuffer(draw, 1, uniforms, 0, 64)).toBe(true);
      const ranges = [range(3, 0), range(3, 0)];
      vi.mocked(gl.bindBufferRange).mockClear();
      // Offsets follow ascending binding order: binding 1, then binding 3, per range.
      expect(drawGlCustomBatch(draw, ranges, new Uint32Array([0, 0, 256, 512]))).toBe(true);
      expect(vi.mocked(gl.bindBufferRange).mock.calls.map((call) => [call[1], call[3]])).toEqual([
        [1, 0],
        [3, 256],
        [1, 256],
        [3, 768],
      ]);
      vi.mocked(gl.drawArraysInstanced).mockClear();
      expect(drawGlCustomBatch(draw, ranges, new Uint32Array([0, 0, 100, 0]))).toBe(false);
      expect(drawGlCustomBatch(draw, ranges, new Uint32Array([0, 0, 0, 768]))).toBe(false);
      expect(drawGlCustomBatch(draw, ranges, new Uint32Array([0, 0]))).toBe(false);
      expect(gl.drawArraysInstanced).not.toHaveBeenCalled();
    });
  });
});

describe('drawGlCustomDrawRecorder', () => {
  it('records only draws the recorded bindings cover', () => {
    const { gl, state } = makeState();
    const pipeline = makePipeline(state);
    const buffer = createGlCustomBuffer(state, 24, GlCustomBufferUsage.VERTEX)!;
    const encoded = recordAndEncode(state, (recorder) => {
      expect(drawGlCustomDrawRecorder(recorder, 3, 1, 0, 0)).toBe(false);
      setGlCustomDrawRecorderPipeline(recorder, pipeline);
      setGlCustomDrawRecorderVertexBuffer(recorder, 0, buffer, 0);
      expect(drawGlCustomDrawRecorder(recorder, 4, 1, 0, 0)).toBe(false);
      expect(drawGlCustomDrawRecorder(recorder, 3, 1, 0, 0)).toBe(true);
      expect(gl.drawArraysInstanced).not.toHaveBeenCalled();
    });
    expect(encoded).toBe(true);
    expect(gl.drawArraysInstanced).toHaveBeenCalledTimes(1);
  });
});

describe('drawGlCustomDrawRecorderBatch', () => {
  it('records a batch the bound state covers and draws it when replayed', () => {
    const { gl, state } = makeState();
    const pipeline = makePipeline(state);
    const vertices = createGlCustomBuffer(state, 24, GlCustomBufferUsage.VERTEX)!;
    const ranges = [range(3, 0), range(2, 1)];
    const encoded = recordAndEncode(state, (recorder) => {
      expect(drawGlCustomDrawRecorderBatch(recorder, ranges, [])).toBe(false);
      setGlCustomDrawRecorderPipeline(recorder, pipeline);
      setGlCustomDrawRecorderVertexBuffer(recorder, 0, vertices, 0);
      expect(drawGlCustomDrawRecorderBatch(recorder, ranges, [0])).toBe(false);
      expect(drawGlCustomDrawRecorderBatch(recorder, ranges, [])).toBe(true);
    });
    expect(encoded).toBe(true);
    expect(vi.mocked(gl.drawArraysInstanced).mock.calls).toEqual([
      [gl.TRIANGLES, 0, 3, 1],
      [gl.TRIANGLES, 1, 2, 1],
    ]);
  });
});

describe('drawGlCustomDrawRecorderIndexed', () => {
  it('checks indices when recorded and again when replayed', () => {
    const { gl, state } = makeState();
    const pipeline = makePipeline(state);
    const vertices = createGlCustomBuffer(state, 32, GlCustomBufferUsage.VERTEX)!;
    const indices = createGlCustomBuffer(state, 8, GlCustomBufferUsage.INDEX)!;
    writeGlCustomBuffer(state, indices, 0, new Uint8Array(new Uint16Array([0, 1, 2, 3]).buffer));
    const encoded = recordAndEncode(state, (recorder) => {
      setGlCustomDrawRecorderPipeline(recorder, pipeline);
      setGlCustomDrawRecorderVertexBuffer(recorder, 0, vertices, 0);
      expect(drawGlCustomDrawRecorderIndexed(recorder, 4, 1, 0, 0, 0)).toBe(false);
      setGlCustomDrawRecorderIndexBuffer(recorder, indices, 'uint16', 0);
      expect(drawGlCustomDrawRecorderIndexed(recorder, 4, 1, 0, 0, 0)).toBe(true);
      expect(drawGlCustomDrawRecorderIndexed(recorder, 4, 1, 0, 1, 0)).toBe(false);
    });
    expect(encoded).toBe(true);
    expect(gl.drawElementsInstanced).toHaveBeenCalledTimes(1);
    vi.mocked(gl.drawElementsInstanced).mockClear();
    const replayed = recordAndEncode(state, (recorder) => {
      setGlCustomDrawRecorderPipeline(recorder, pipeline);
      setGlCustomDrawRecorderVertexBuffer(recorder, 0, vertices, 0);
      setGlCustomDrawRecorderIndexBuffer(recorder, indices, 'uint16', 0);
      expect(drawGlCustomDrawRecorderIndexed(recorder, 4, 1, 0, 0, 0)).toBe(true);
      writeGlCustomBuffer(state, indices, 0, new Uint8Array(new Uint16Array([0, 1, 2, 9]).buffer));
    });
    expect(replayed).toBe(false);
    expect(gl.drawElementsInstanced).not.toHaveBeenCalled();
  });
});

describe('drawGlCustomDrawRecorderIndexedBatch', () => {
  it('records an indexed batch and draws it when replayed', () => {
    const { gl, state } = makeState();
    const pipeline = makePipeline(state);
    const vertices = createGlCustomBuffer(state, 32, GlCustomBufferUsage.VERTEX)!;
    const indices = createGlCustomBuffer(state, 8, GlCustomBufferUsage.INDEX)!;
    writeGlCustomBuffer(state, indices, 0, new Uint8Array(new Uint16Array([0, 1, 2, 3]).buffer));
    const encoded = recordAndEncode(state, (recorder) => {
      setGlCustomDrawRecorderPipeline(recorder, pipeline);
      setGlCustomDrawRecorderVertexBuffer(recorder, 0, vertices, 0);
      setGlCustomDrawRecorderIndexBuffer(recorder, indices, 'uint16', 0);
      expect(drawGlCustomDrawRecorderIndexedBatch(recorder, [indexedRange(3, 0, 0), indexedRange(3, 1, 1)], [])).toBe(
        false,
      );
      expect(drawGlCustomDrawRecorderIndexedBatch(recorder, [indexedRange(3, 0, 0), indexedRange(3, 1, 0)], [])).toBe(
        true,
      );
    });
    expect(encoded).toBe(true);
    expect(gl.drawElementsInstanced).toHaveBeenCalledTimes(2);
  });
});

describe('drawGlCustomIndexed', () => {
  it('checks every index against the vertex buffers before drawing', () => {
    const { gl, state } = makeState();
    const pipeline = makePipeline(state);
    const vertices = createGlCustomBuffer(state, 32, GlCustomBufferUsage.VERTEX)!;
    const indices = createGlCustomBuffer(state, 8, GlCustomBufferUsage.INDEX)!;
    writeGlCustomBuffer(state, indices, 0, new Uint8Array(new Uint16Array([0, 1, 2, 3]).buffer));
    withDraw(state, (draw) => {
      setGlCustomDrawPipeline(draw, pipeline);
      setGlCustomDrawVertexBuffer(draw, 0, vertices, 0);
      expect(drawGlCustomIndexed(draw, 3, 1, 0, 0, 0)).toBe(false);
      setGlCustomDrawIndexBuffer(draw, indices, 'uint16', 0);
      expect(drawGlCustomIndexed(draw, 4, 1, 0, 0, 0)).toBe(true);
      expect(drawGlCustomIndexed(draw, 4, 1, 0, 1, 0)).toBe(false);
      // A negative base vertex is folded into the attribute offsets, so it needs bytes before them.
      expect(drawGlCustomIndexed(draw, 3, 1, 1, -1, 0)).toBe(false);
      setGlCustomDrawVertexBuffer(draw, 0, vertices, 8);
      expect(drawGlCustomIndexed(draw, 3, 1, 1, -1, 0)).toBe(true);
      expect(drawGlCustomIndexed(draw, 3, 1, 0, -1, 0)).toBe(false);
    });
    expect(gl.drawElementsInstanced).toHaveBeenCalledTimes(2);
    expect(gl.drawElementsInstanced).toHaveBeenLastCalledWith(gl.TRIANGLES, 3, gl.UNSIGNED_SHORT, 2, 1);
  });
});

describe('drawGlCustomIndexedBatch', () => {
  it("checks each range's indices and needs an index buffer", () => {
    const { gl, state } = makeState();
    const pipeline = makePipeline(state);
    const vertices = createGlCustomBuffer(state, 24, GlCustomBufferUsage.VERTEX)!;
    const indices = createGlCustomBuffer(state, 8, GlCustomBufferUsage.INDEX)!;
    writeGlCustomBuffer(state, indices, 0, new Uint8Array(new Uint16Array([0, 1, 2, 0]).buffer));
    withDraw(state, (draw) => {
      setGlCustomDrawPipeline(draw, pipeline);
      setGlCustomDrawVertexBuffer(draw, 0, vertices, 0);
      expect(drawGlCustomIndexedBatch(draw, [indexedRange(3, 0, 0)], [])).toBe(false);
      setGlCustomDrawIndexBuffer(draw, indices, 'uint16', 0);
      expect(drawGlCustomIndexedBatch(draw, [indexedRange(3, 0, 0), indexedRange(3, 1, 0)], [])).toBe(true);
      expect(gl.drawElementsInstanced).toHaveBeenCalledTimes(2);
      // Base vertex 1 makes index 2 read vertex 3, past the 3-vertex buffer.
      expect(drawGlCustomIndexedBatch(draw, [indexedRange(3, 0, 0), indexedRange(3, 0, 1)], [])).toBe(false);
      expect(gl.drawElementsInstanced).toHaveBeenCalledTimes(2);
    });
  });
});

describe('encodeGlCustomDrawRecorder', () => {
  it('replays in order and empties the recording', () => {
    const { gl, state } = makeState();
    const pipeline = makePipeline(state);
    const buffer = createGlCustomBuffer(state, 24, GlCustomBufferUsage.VERTEX)!;
    const pass = beginGlRenderPass(state, createGlScreenRenderTarget(gl));
    const first = beginGlCustomDraw(state)!;
    const recorder = createGlCustomDrawRecorder(first);
    endGlCustomDraw(first);
    setGlCustomDrawRecorderPipeline(recorder, pipeline);
    setGlCustomDrawRecorderVertexBuffer(recorder, 0, buffer, 0);
    drawGlCustomDrawRecorder(recorder, 3, 1, 0, 0);
    const draw = beginGlCustomDraw(state)!;
    expect(encodeGlCustomDrawRecorder(draw, recorder)).toBe(true);
    expect(encodeGlCustomDrawRecorder(draw, recorder)).toBe(true);
    // The replay empties the recorded bindings too, so a later draw needs its pipeline recorded again.
    expect(drawGlCustomDrawRecorder(recorder, 3, 1, 0, 0)).toBe(false);
    endGlCustomDraw(draw);
    endGlRenderPass(pass);
    expect(gl.drawArraysInstanced).toHaveBeenCalledTimes(1);
  });

  it('replays nothing into a draw on another pass, even one reusing the pooled pass handle', () => {
    const { gl, state } = makeState();
    const pipeline = makePipeline(state);
    const target = createGlScreenRenderTarget(gl);
    const pass = beginGlRenderPass(state, target);
    const first = beginGlCustomDraw(state)!;
    const recorder = createGlCustomDrawRecorder(first);
    endGlCustomDraw(first);
    endGlRenderPass(pass);
    setGlCustomDrawRecorderPipeline(recorder, pipeline);
    const next = beginGlRenderPass(state, target);
    expect(next).toBe(pass);
    vi.mocked(gl.useProgram).mockClear();
    const draw = beginGlCustomDraw(state)!;
    expect(encodeGlCustomDrawRecorder(draw, recorder)).toBe(false);
    expect(gl.useProgram).not.toHaveBeenCalled();
    endGlCustomDraw(draw);
    endGlRenderPass(next);
  });
});

describe('explainGlCustomDrawBatch', () => {
  it('names the first refused range or range zero for the whole batch', () => {
    const { state } = makeState();
    const pipeline = makePipeline(state);
    const vertices = createGlCustomBuffer(state, 24, GlCustomBufferUsage.VERTEX)!;
    withDraw(state, (draw) => {
      expect(explainGlCustomDrawBatch(draw, [range(3, 0)], [])).toBe(0);
      setGlCustomDrawPipeline(draw, pipeline);
      setGlCustomDrawVertexBuffer(draw, 0, vertices, 0);
      expect(explainGlCustomDrawBatch(draw, [], [])).toBe(-1);
      expect(explainGlCustomDrawBatch(draw, [range(3, 0), range(1, 2)], [])).toBe(-1);
      expect(explainGlCustomDrawBatch(draw, [range(3, 0), range(1, 2), range(2, 2)], [])).toBe(2);
      expect(explainGlCustomDrawBatch(draw, [range(3, 0)], [0])).toBe(0);
    });
  });
});

describe('explainGlCustomIndexedDrawBatch', () => {
  it('names the first range whose indices read out of range', () => {
    const { state } = makeState();
    const pipeline = makePipeline(state);
    const vertices = createGlCustomBuffer(state, 24, GlCustomBufferUsage.VERTEX)!;
    const indices = createGlCustomBuffer(state, 8, GlCustomBufferUsage.INDEX)!;
    writeGlCustomBuffer(state, indices, 0, new Uint8Array(new Uint16Array([0, 1, 2, 0]).buffer));
    withDraw(state, (draw) => {
      setGlCustomDrawPipeline(draw, pipeline);
      setGlCustomDrawVertexBuffer(draw, 0, vertices, 0);
      expect(explainGlCustomIndexedDrawBatch(draw, [indexedRange(3, 0, 0)], [])).toBe(0);
      setGlCustomDrawIndexBuffer(draw, indices, 'uint16', 0);
      expect(
        explainGlCustomIndexedDrawBatch(
          draw,
          [indexedRange(3, 0, 0), indexedRange(2, 2, 0), indexedRange(3, 1, 1)],
          [],
        ),
      ).toBe(2);
    });
  });
});

describe('explainGlCustomSamplerLodBias', () => {
  it('reports zero available, another finite bias unsupported and a non-finite one invalid', () => {
    expect(explainGlCustomSamplerLodBias(0)).toBe('available');
    expect(explainGlCustomSamplerLodBias(-0.5)).toBe('unsupported');
    expect(explainGlCustomSamplerLodBias(Number.NaN)).toBe('invalid');
    expect(explainGlCustomSamplerLodBias(Infinity)).toBe('invalid');
  });
});

describe('explainGlCustomShaderProgram', () => {
  it('returns the build log for failing sources and null for building ones', () => {
    const { gl, state } = makeState();
    expect(explainGlCustomShaderProgram(state, VERTEX, FRAGMENT)).toBeNull();
    vi.mocked(gl.getShaderParameter).mockReturnValue(false);
    vi.mocked(gl.getShaderInfoLog).mockReturnValue('ERROR: 0:1: syntax error');
    expect(explainGlCustomShaderProgram(state, VERTEX, 'nope')).toContain('syntax error');
  });
});

describe('explainGlCustomTexture', () => {
  it('reports the first rule a descriptor breaks', () => {
    const { state } = makeState();
    const status = (...args: Parameters<typeof createGlCustomTextureDescriptor>): string =>
      explainGlCustomTexture(state, createGlCustomTextureDescriptor(...args)).status;
    expect(status('2d', 'rgba8unorm', 8, 8, 1, 4)).toBe('creatable');
    expect(status('2d', 'rgba8unorm', 8, 8, 2, 1)).toBe('invalid-shape');
    expect(status('cube', 'rgba8unorm', 8, 4, 6, 1)).toBe('invalid-shape');
    expect(status('2d', 'rgba8unorm', 0, 8, 1, 1)).toBe('invalid-extent');
    expect(status('2d', 'rgba8unorm', 8, 8, 1, 5)).toBe('invalid-mip-level-count');
    expect(status('3d', 'bc1-rgba-unorm', 8, 8, 2, 1)).toBe('compressed-dimension');
    expect(status('2d', 'bc1-rgba-unorm', 6, 8, 1, 1)).toBe('unaligned-compressed-extent');
    expect(status('2d', 'astc-5x4-unorm', 10, 8, 1, 1)).toBe('missing-compression');
    expect(status('2d', 'astc-5x4-unorm', 8, 8, 1, 1)).toBe('unaligned-compressed-extent');
    expect(status('2d', 'depth24plus', 8, 8, 1, 1)).toBe('attachment-only-format');
  });

  it('names the compression family a missing format needs', () => {
    const { state } = makeBptcState();
    const explain = (format: GlCustomTextureFormat) =>
      explainGlCustomTexture(state, createGlCustomTextureDescriptor('2d', format, 8, 8, 1, 1));
    expect(explain('bc1-rgba-unorm-srgb')).toEqual({ missingCompression: 's3tc', status: 'missing-compression' });
    expect(explain('bc5-rg-snorm')).toEqual({ missingCompression: 'rgtc', status: 'missing-compression' });
    expect(explain('eac-r11unorm')).toEqual({ missingCompression: 'etc', status: 'missing-compression' });
    expect(explain('astc-8x8-unorm-srgb')).toEqual({ missingCompression: 'astc', status: 'missing-compression' });
    expect(explain('bc6h-rgb-ufloat')).toEqual({ missingCompression: 'none', status: 'creatable' });
  });
});

describe('generateGlCustomTextureMipmaps', () => {
  it('generates a full chain and refuses partial chains and float textures', () => {
    const { gl, state } = makeState();
    expect(generateGlCustomTextureMipmaps(state, makeTexture(state, '2d', 1, 4)!)).toBe(true);
    expect(gl.generateMipmap).toHaveBeenCalledWith(gl.TEXTURE_2D);
    expect(generateGlCustomTextureMipmaps(state, makeTexture(state, '2d', 1, 2)!)).toBe(false);
    const float = createGlCustomTexture(state, createGlCustomTextureDescriptor('2d', 'rgba32float', 8, 8, 1, 4))!;
    expect(generateGlCustomTextureMipmaps(state, float)).toBe(false);
    expect(generateGlCustomTextureMipmaps(state, makeTexture(state, '2d', 1, 1)!)).toBe(true);
    expect(gl.generateMipmap).toHaveBeenCalledTimes(1);
  });

  it('refuses a compressed format', () => {
    const { gl, state } = makeBptcState();
    const texture = createGlCustomTexture(state, createGlCustomTextureDescriptor('2d', 'bc7-rgba-unorm', 8, 8, 1, 4))!;
    expect(generateGlCustomTextureMipmaps(state, texture)).toBe(false);
    expect(gl.generateMipmap).not.toHaveBeenCalled();
  });
});

describe('getGlCustomTextureDescriptor', () => {
  it('returns a copy of the creation descriptor', () => {
    const { state } = makeState();
    const texture = makeTexture(state, 'cube', 6, 2)!;
    const descriptor = getGlCustomTextureDescriptor(texture);
    expect(descriptor).toEqual(createGlCustomTextureDescriptor('cube', 'rgba8unorm', 8, 8, 6, 2));
    descriptor.width = 1;
    expect(texture.descriptor.width).toBe(8);
  });
});

describe('getGlCustomTextureSampleCount', () => {
  it('reports one for a sampled texture and four for a multisampled attachment', () => {
    const { state } = makeAttachmentState();
    expect(getGlCustomTextureSampleCount(makeTexture(state, '2d', 1, 1)!)).toBe(1);
    expect(getGlCustomTextureSampleCount(createGlAttachmentTexture(state, 8, 4, 'rgba8unorm', 4)!)).toBe(4);
  });
});

describe('readGlCustomTexture', () => {
  it('reads each cube face through rgba and packs a narrow format', () => {
    const { gl, state } = makeAttachmentState();
    const cube = createGlCustomTexture(state, createGlCustomTextureDescriptor('cube', 'r8unorm', 8, 8, 6, 2))!;
    vi.mocked(gl.readPixels).mockImplementation(((...args: unknown[]) => {
      const pixels = args[6] as Uint8Array;
      for (let index = 0; index < pixels.length; index++) pixels[index] = index;
    }) as WebGL2RenderingContext['readPixels']);
    const out = new Uint8Array(4 * 2 * 2);
    expect(readGlCustomTexture(state, cube, 1, 0, 2, 3, 4, 2, 2, out)).toBe(true);
    expect(Array.from(out)).toEqual([0, 4, 8, 12, 16, 20, 24, 28, 0, 4, 8, 12, 16, 20, 24, 28]);
    expect(
      vi
        .mocked(gl.framebufferTexture2D)
        .mock.calls.slice(-2)
        .map((call) => call[2]),
    ).toEqual([gl.TEXTURE_CUBE_MAP_POSITIVE_X + 3, gl.TEXTURE_CUBE_MAP_POSITIVE_X + 4]);
    expect(gl.readPixels).toHaveBeenLastCalledWith(0, 2, 4, 2, gl.RGBA, gl.UNSIGNED_BYTE, expect.anything());
  });

  it('reads a half-float texture as floats and rounds each channel to half precision', () => {
    const { gl, state } = makeAttachmentState();
    const half = createGlAttachmentTexture(state, 1, 2, 'rgba16float', 1)!;
    const floats = [1, 0.5, -2, 65504, 1e-5, 1e6, 0, -0];
    vi.mocked(gl.readPixels).mockImplementation(((...args: unknown[]) => {
      (args[6] as Float32Array).set(floats);
    }) as WebGL2RenderingContext['readPixels']);
    const out = new Uint8Array(16);
    expect(readGlCustomTexture(state, half, 0, 0, 0, 0, 1, 2, 1, out)).toBe(true);
    expect(gl.readPixels).toHaveBeenLastCalledWith(0, 0, 1, 2, gl.RGBA, gl.FLOAT, expect.any(Float32Array));
    expect(Array.from(new Uint16Array(out.buffer))).toEqual([
      0x3c00, 0x3800, 0xc000, 0x7bff, 0x00a8, 0x7c00, 0x0000, 0x8000,
    ]);
  });

  it('refuses unreadable textures, regions outside the level and short buffers', () => {
    const { state } = makeBptcState();
    const color = createGlAttachmentTexture(state, 8, 4, 'rgba8unorm', 1)!;
    const depth = createGlAttachmentTexture(state, 8, 4, 'depth24plus', 1)!;
    const multisampled = createGlAttachmentTexture(state, 8, 4, 'rgba8unorm', 4);
    const compressed = createGlCustomTexture(
      state,
      createGlCustomTextureDescriptor('2d', 'bc7-rgba-unorm', 8, 4, 1, 1),
    )!;
    const read = (texture: GlCustomTexture, width: number, out: Uint8Array) =>
      readGlCustomTexture(state, texture, 0, 0, 0, 0, width, 4, 1, out);
    expect(read(color, 8, new Uint8Array(128))).toBe(true);
    expect(read(color, 9, new Uint8Array(256))).toBe(false);
    expect(read(color, 8, new Uint8Array(127))).toBe(false);
    expect(read(depth, 8, new Uint8Array(128))).toBe(false);
    if (multisampled !== null) expect(read(multisampled, 8, new Uint8Array(128))).toBe(false);
    expect(read(compressed, 8, new Uint8Array(128))).toBe(false);
  });
});

describe('setGlCustomDrawBlendConstant', () => {
  it('sets a finite constant, refuses a non-finite channel and resets the constant at the end', () => {
    const { gl, state } = makeState();
    withDraw(state, (draw) => {
      expect(setGlCustomDrawBlendConstant(draw, 0.5, 0.25, 1, 0.75)).toBe(true);
      expect(gl.blendColor).toHaveBeenLastCalledWith(0.5, 0.25, 1, 0.75);
      vi.mocked(gl.blendColor).mockClear();
      expect(setGlCustomDrawBlendConstant(draw, Number.NaN, 0, 0, 1)).toBe(false);
      expect(setGlCustomDrawBlendConstant(draw, 0, 0, Number.POSITIVE_INFINITY, 1)).toBe(false);
      expect(gl.blendColor).not.toHaveBeenCalled();
    });
    expect(gl.blendColor).toHaveBeenLastCalledWith(0, 0, 0, 0);
  });
});

describe('setGlCustomDrawIndexBuffer', () => {
  it('needs index usage and an aligned offset inside the buffer', () => {
    const { state } = makeState();
    const indices = createGlCustomBuffer(state, 8, GlCustomBufferUsage.INDEX)!;
    const vertices = createGlCustomBuffer(state, 8, GlCustomBufferUsage.VERTEX)!;
    withDraw(state, (draw) => {
      expect(setGlCustomDrawIndexBuffer(draw, indices, 'uint16', 2)).toBe(true);
      expect(setGlCustomDrawIndexBuffer(draw, indices, 'uint32', 2)).toBe(false);
      expect(setGlCustomDrawIndexBuffer(draw, indices, 'uint16', 8)).toBe(false);
      expect(setGlCustomDrawIndexBuffer(draw, vertices, 'uint16', 0)).toBe(false);
    });
  });
});

describe('setGlCustomDrawPipeline', () => {
  it('applies the program and fixed-function state', () => {
    const { gl, state } = makeState();
    const descriptor = makeDescriptor(state, 8);
    setGlCustomRenderPipelinePrimitive(descriptor, 'triangle-strip', 'back', 'cw');
    setGlCustomRenderPipelineDepth(descriptor, true, 'less');
    setGlCustomRenderPipelineBlend(descriptor, 'src-alpha', 'one-minus-src-alpha', 'add', 'one', 'one', 'max');
    setGlCustomRenderPipelineColorWriteMask(descriptor, GlCustomColorWrite.RED | GlCustomColorWrite.ALPHA);
    const pipeline = createGlCustomRenderPipeline(state, descriptor)!;
    withDraw(state, (draw) => {
      vi.mocked(gl.useProgram).mockClear();
      expect(setGlCustomDrawPipeline(draw, pipeline)).toBe(true);
      expect(gl.useProgram).toHaveBeenCalledWith(descriptor.program.native);
      expect(gl.isEnabled(gl.CULL_FACE)).toBe(true);
      expect(gl.cullFace).toHaveBeenLastCalledWith(gl.BACK);
      expect(gl.frontFace).toHaveBeenLastCalledWith(gl.CW);
      expect(gl.isEnabled(gl.DEPTH_TEST)).toBe(true);
      expect(gl.depthFunc).toHaveBeenLastCalledWith(gl.LESS);
      expect(gl.blendFuncSeparate).toHaveBeenLastCalledWith(gl.SRC_ALPHA, gl.ONE_MINUS_SRC_ALPHA, gl.ONE, gl.ONE);
      expect(gl.blendEquationSeparate).toHaveBeenLastCalledWith(gl.FUNC_ADD, gl.MAX);
      expect(gl.colorMask).toHaveBeenLastCalledWith(true, false, false, true);
    });
  });

  it('sets a stencil pipeline only on a caller stencil target', () => {
    const { gl, state } = makeAttachmentState();
    const stencil = makeStencilPipeline(state);
    const plain = makePipeline(state);
    withDraw(state, (draw) => expect(setGlCustomDrawPipeline(draw, stencil)).toBe(false));
    withCallerTargetDraw(state, 'depth24plus', (draw) => expect(setGlCustomDrawPipeline(draw, stencil)).toBe(false));
    withCallerTargetDraw(state, 'depth24plus-stencil8', (draw) => {
      vi.mocked(gl.stencilFuncSeparate).mockClear();
      expect(setGlCustomDrawPipeline(draw, stencil)).toBe(true);
      expect(gl.stencilFuncSeparate).toHaveBeenCalledWith(gl.FRONT, gl.ALWAYS, 0, 0xff);
      expect(gl.stencilOpSeparate).toHaveBeenLastCalledWith(gl.BACK, gl.KEEP, gl.KEEP, gl.REPLACE);
      expect(gl.stencilMaskSeparate).toHaveBeenLastCalledWith(gl.BACK, 0xff);
      expect(setGlCustomDrawPipeline(draw, plain)).toBe(true);
      expect(gl.isEnabled(gl.STENCIL_TEST)).toBe(false);
    });
  });
});

describe('setGlCustomDrawRecorderBlendConstant', () => {
  it('refuses a non-finite channel and sets the constant when replayed', () => {
    const { gl, state } = makeState();
    const encoded = recordAndEncode(state, (recorder) => {
      expect(setGlCustomDrawRecorderBlendConstant(recorder, 0, Number.NaN, 0, 1)).toBe(false);
      expect(setGlCustomDrawRecorderBlendConstant(recorder, 0.5, 0.25, 1, 0.75)).toBe(true);
    });
    expect(encoded).toBe(true);
    expect(vi.mocked(gl.blendColor).mock.calls).toEqual([
      [0.5, 0.25, 1, 0.75],
      [0, 0, 0, 0],
    ]);
  });
});

describe('setGlCustomDrawRecorderIndexBuffer', () => {
  it('needs index usage and an aligned offset', () => {
    const { state } = makeState();
    const indices = createGlCustomBuffer(state, 8, GlCustomBufferUsage.INDEX)!;
    const vertices = createGlCustomBuffer(state, 8, GlCustomBufferUsage.VERTEX)!;
    recordAndEncode(state, (recorder) => {
      expect(setGlCustomDrawRecorderIndexBuffer(recorder, indices, 'uint16', 2)).toBe(true);
      expect(setGlCustomDrawRecorderIndexBuffer(recorder, indices, 'uint32', 2)).toBe(false);
      expect(setGlCustomDrawRecorderIndexBuffer(recorder, vertices, 'uint16', 0)).toBe(false);
    });
  });
});

describe('setGlCustomDrawRecorderPipeline', () => {
  it('applies the pipeline when replayed', () => {
    const { gl, state } = makeState();
    const pipeline = makePipeline(state);
    vi.mocked(gl.useProgram).mockClear();
    expect(recordAndEncode(state, (recorder) => setGlCustomDrawRecorderPipeline(recorder, pipeline))).toBe(true);
    expect(gl.useProgram).toHaveBeenCalledWith(pipeline.descriptor.program.native);
  });
});

describe('setGlCustomDrawRecorderScissorRect', () => {
  it('flips the rectangle when replayed', () => {
    const { gl, state } = makeState();
    const encoded = recordAndEncode(state, (recorder) => {
      expect(setGlCustomDrawRecorderScissorRect(recorder, 2, 3, 4, 5)).toBe(true);
    });
    expect(encoded).toBe(true);
    expect(gl.scissor).toHaveBeenCalledWith(2, 92, 4, 5);
  });
});

describe('setGlCustomDrawRecorderStencilReference', () => {
  it("refuses a stencil reference and stencil pipeline in Flight's pass", () => {
    const { state } = makeAttachmentState();
    const stencil = makeStencilPipeline(state);
    const encoded = recordAndEncode(state, (recorder) => {
      expect(setGlCustomDrawRecorderStencilReference(recorder, 1)).toBe(false);
      expect(setGlCustomDrawRecorderPipeline(recorder, stencil)).toBe(false);
    });
    expect(encoded).toBe(true);
  });

  it('sets a reference on a caller stencil target when replayed', () => {
    const { gl, state } = makeAttachmentState();
    const stencil = makeStencilPipeline(state);
    let recorder: GlCustomDrawRecorder | null = null;
    withCallerTargetDraw(state, 'depth24plus-stencil8', (draw) => {
      recorder = createGlCustomDrawRecorder(draw);
      expect(setGlCustomDrawRecorderPipeline(recorder, stencil)).toBe(true);
      expect(setGlCustomDrawRecorderStencilReference(recorder, 256)).toBe(false);
      expect(setGlCustomDrawRecorderStencilReference(recorder, 7)).toBe(true);
      expect(encodeGlCustomDrawRecorder(draw, recorder)).toBe(true);
    });
    expect(recorder).not.toBeNull();
    expect(gl.stencilFuncSeparate).toHaveBeenCalledWith(gl.BACK, gl.ALWAYS, 7, 0xff);
  });
});

describe('setGlCustomDrawRecorderTexture', () => {
  it('binds the view and sampler when replayed', () => {
    const { gl, state } = makeState();
    const view = createGlCustomTextureView(makeTexture(state, '2d', 1, 1)!, 0, 1)!;
    const sampler = createGlCustomSampler(state, createGlCustomSamplerDescriptor('linear', 'repeat'))!;
    const encoded = recordAndEncode(state, (recorder) => {
      expect(setGlCustomDrawRecorderTexture(recorder, 2, view, sampler)).toBe(true);
      expect(setGlCustomDrawRecorderTexture(recorder, 16, view, sampler)).toBe(false);
    });
    expect(encoded).toBe(true);
    expect(gl.bindSampler).toHaveBeenCalledWith(2, sampler.native);
  });
});

describe('setGlCustomDrawRecorderUniformBuffer', () => {
  it('checks the aligned range and binds it when replayed', () => {
    const { gl, state } = makeState();
    const uniforms = createGlCustomBuffer(state, 512, GlCustomBufferUsage.UNIFORM)!;
    vi.mocked(gl.bindBufferRange).mockClear();
    const encoded = recordAndEncode(state, (recorder) => {
      expect(setGlCustomDrawRecorderUniformBuffer(recorder, 1, uniforms, 256, 64)).toBe(true);
      expect(setGlCustomDrawRecorderUniformBuffer(recorder, 1, uniforms, 128, 64)).toBe(false);
    });
    expect(encoded).toBe(true);
    expect(vi.mocked(gl.bindBufferRange).mock.calls).toEqual([[gl.UNIFORM_BUFFER, 1, uniforms.native, 256, 64]]);
  });
});

describe('setGlCustomDrawRecorderVertexBuffer', () => {
  it('needs vertex usage and an aligned offset', () => {
    const { state } = makeState();
    const vertices = createGlCustomBuffer(state, 16, GlCustomBufferUsage.VERTEX)!;
    const uniforms = createGlCustomBuffer(state, 16, GlCustomBufferUsage.UNIFORM)!;
    recordAndEncode(state, (recorder) => {
      expect(setGlCustomDrawRecorderVertexBuffer(recorder, 0, vertices, 4)).toBe(true);
      expect(setGlCustomDrawRecorderVertexBuffer(recorder, 0, vertices, 2)).toBe(false);
      expect(setGlCustomDrawRecorderVertexBuffer(recorder, 0, uniforms, 0)).toBe(false);
    });
  });
});

describe('setGlCustomDrawRecorderViewport', () => {
  it('checks the depth range and sets it when replayed', () => {
    const { gl, state } = makeState();
    const encoded = recordAndEncode(state, (recorder) => {
      expect(setGlCustomDrawRecorderViewport(recorder, 1, 2, 8, 6, 0.25, 0.75)).toBe(true);
      expect(setGlCustomDrawRecorderViewport(recorder, 0, 0, 8, 6, 0.8, 0.2)).toBe(false);
    });
    expect(encoded).toBe(true);
    expect(gl.depthRange).toHaveBeenCalledWith(0.25, 0.75);
  });
});

describe('setGlCustomDrawScissorRect', () => {
  it('flips the top-left rectangle to GL rows inside the target', () => {
    const { gl, state } = makeState();
    withDraw(state, (draw) => {
      expect(setGlCustomDrawScissorRect(draw, 2, 3, 4, 5)).toBe(true);
      expect(gl.scissor).toHaveBeenLastCalledWith(2, 92, 4, 5);
      expect(setGlCustomDrawScissorRect(draw, 198, 0, 4, 4)).toBe(false);
      expect(setGlCustomDrawScissorRect(draw, 0, 98, 4, 4)).toBe(false);
    });
  });
});

describe('setGlCustomDrawStencilReference', () => {
  it('sets a reference only on a caller stencil target', () => {
    const { gl, state } = makeAttachmentState();
    const stencil = makeStencilPipeline(state);
    withDraw(state, (draw) => expect(setGlCustomDrawStencilReference(draw, 1)).toBe(false));
    withCallerTargetDraw(state, 'depth24plus-stencil8', (draw) => {
      expect(setGlCustomDrawPipeline(draw, stencil)).toBe(true);
      expect(setGlCustomDrawStencilReference(draw, 7)).toBe(true);
      expect(gl.stencilFuncSeparate).toHaveBeenLastCalledWith(gl.BACK, gl.ALWAYS, 7, 0xff);
      expect(setGlCustomDrawStencilReference(draw, 256)).toBe(false);
    });
  });
});

describe('setGlCustomDrawTexture', () => {
  it('binds the view range and sampler and restores non-2D targets when the draw ends', () => {
    const { gl, state } = makeState();
    const array = makeTexture(state, '2d-array', 2, 3)!;
    const view = createGlCustomTextureView(array, 1, 2)!;
    const sampler = createGlCustomSampler(state, createGlCustomSamplerDescriptor('linear', 'repeat'))!;
    withDraw(state, (draw) => {
      expect(setGlCustomDrawTexture(draw, 3, view, sampler)).toBe(true);
      expect(gl.texParameteri).toHaveBeenCalledWith(gl.TEXTURE_2D_ARRAY, gl.TEXTURE_BASE_LEVEL, 1);
      expect(gl.texParameteri).toHaveBeenCalledWith(gl.TEXTURE_2D_ARRAY, gl.TEXTURE_MAX_LEVEL, 2);
      expect(gl.bindSampler).toHaveBeenLastCalledWith(3, sampler.native);
      expect(setGlCustomDrawTexture(draw, 16, view, sampler)).toBe(false);
    });
    expect(gl.bindSampler).toHaveBeenLastCalledWith(3, null);
    expect(gl.bindTexture).toHaveBeenCalledWith(gl.TEXTURE_2D_ARRAY, undefined);
  });
});

describe('setGlCustomDrawUniformBuffer', () => {
  it('binds an aligned range and unbinds it when the draw ends', () => {
    const { gl, state } = makeState();
    const uniforms = createGlCustomBuffer(state, 512, GlCustomBufferUsage.UNIFORM)!;
    const vertices = createGlCustomBuffer(state, 512, GlCustomBufferUsage.VERTEX)!;
    withDraw(state, (draw) => {
      expect(setGlCustomDrawUniformBuffer(draw, 2, uniforms, 256, 64)).toBe(true);
      expect(gl.bindBufferRange).toHaveBeenLastCalledWith(gl.UNIFORM_BUFFER, 2, uniforms.native, 256, 64);
      expect(setGlCustomDrawUniformBuffer(draw, 2, uniforms, 128, 64)).toBe(false);
      expect(setGlCustomDrawUniformBuffer(draw, 2, uniforms, 256, 512)).toBe(false);
      expect(setGlCustomDrawUniformBuffer(draw, 24, uniforms, 0, 64)).toBe(false);
      expect(setGlCustomDrawUniformBuffer(draw, 0, vertices, 0, 64)).toBe(false);
    });
    expect(gl.bindBufferBase).toHaveBeenLastCalledWith(gl.UNIFORM_BUFFER, 2, null);
  });
});

describe('setGlCustomDrawVertexBuffer', () => {
  it('needs vertex usage, a slot under the limit and an aligned offset inside the buffer', () => {
    const { state } = makeState();
    const vertices = createGlCustomBuffer(state, 16, GlCustomBufferUsage.VERTEX)!;
    const uniforms = createGlCustomBuffer(state, 16, GlCustomBufferUsage.UNIFORM)!;
    withDraw(state, (draw) => {
      expect(setGlCustomDrawVertexBuffer(draw, 3, vertices, 4)).toBe(true);
      expect(setGlCustomDrawVertexBuffer(draw, 16, vertices, 0)).toBe(false);
      expect(setGlCustomDrawVertexBuffer(draw, 0, vertices, 2)).toBe(false);
      expect(setGlCustomDrawVertexBuffer(draw, 0, vertices, 16)).toBe(false);
      expect(setGlCustomDrawVertexBuffer(draw, 0, uniforms, 0)).toBe(false);
    });
  });
});

describe('setGlCustomDrawViewport', () => {
  it('flips the top-left viewport to GL rows and resets the depth range at the end', () => {
    const { gl, state } = makeState();
    withDraw(state, (draw) => {
      expect(setGlCustomDrawViewport(draw, 1, 2, 8, 6, 0.25, 0.75)).toBe(true);
      expect(gl.viewport).toHaveBeenLastCalledWith(1, 92, 8, 6);
      expect(gl.depthRange).toHaveBeenLastCalledWith(0.25, 0.75);
      expect(setGlCustomDrawViewport(draw, 0, 0, 0, 6, 0, 1)).toBe(false);
      expect(setGlCustomDrawViewport(draw, 0, 0, 8, 6, 0.8, 0.2)).toBe(false);
      expect(setGlCustomDrawViewport(draw, 0, 0, 8, 6, 0, 2)).toBe(false);
    });
    expect(gl.depthRange).toHaveBeenLastCalledWith(0, 1);
  });
});

describe('setGlCustomRenderPipelineBlend', () => {
  it('sets separate colour and alpha components', () => {
    const { state } = makeState();
    const descriptor = createGlCustomRenderPipelineDescriptor(makeProgram(state));
    expect(
      setGlCustomRenderPipelineBlend(descriptor, 'src-alpha', 'one-minus-src-alpha', 'add', 'one', 'one', 'max'),
    ).toBe(true);
    expect(descriptor.blend).toEqual({
      alpha: { dstFactor: 'one', operation: 'max', srcFactor: 'one' },
      color: { dstFactor: 'one-minus-src-alpha', operation: 'add', srcFactor: 'src-alpha' },
    });
  });

  it('refuses a min or max operation with factors other than one', () => {
    const { state } = makeState();
    const descriptor = createGlCustomRenderPipelineDescriptor(makeProgram(state));
    expect(setGlCustomRenderPipelineBlend(descriptor, 'one', 'one', 'add', 'src-alpha', 'one', 'min')).toBe(false);
    expect(descriptor.blend).toBeNull();
  });
});

describe('setGlCustomRenderPipelineColorWriteMask', () => {
  it('sets known channel bits and refuses others', () => {
    const { state } = makeState();
    const descriptor = createGlCustomRenderPipelineDescriptor(makeProgram(state));
    expect(setGlCustomRenderPipelineColorWriteMask(descriptor, 5)).toBe(true);
    expect(setGlCustomRenderPipelineColorWriteMask(descriptor, 16)).toBe(false);
    expect(descriptor.colorWriteMask).toBe(5);
  });
});

describe('setGlCustomRenderPipelineDepth', () => {
  it('sets the depth write and compare function', () => {
    const { state } = makeState();
    const descriptor = createGlCustomRenderPipelineDescriptor(makeProgram(state));
    expect(setGlCustomRenderPipelineDepth(descriptor, true, 'less-equal')).toBe(true);
    expect(descriptor.depthWrite).toBe(true);
    expect(descriptor.depthCompare).toBe('less-equal');
  });
});

describe('setGlCustomRenderPipelinePrimitive', () => {
  it('sets the topology, cull mode and front face', () => {
    const { state } = makeState();
    const descriptor = createGlCustomRenderPipelineDescriptor(makeProgram(state));
    expect(setGlCustomRenderPipelinePrimitive(descriptor, 'line-strip', 'back', 'cw')).toBe(true);
    expect(descriptor).toMatchObject({ cullMode: 'back', frontFace: 'cw', topology: 'line-strip' });
  });
});

describe('setGlCustomRenderPipelineStencilFace', () => {
  it('sets the front, back or both faces', () => {
    const { state } = makeState();
    const descriptor = makeDescriptor(state, 8);
    expect(setGlCustomRenderPipelineStencilFace(descriptor, 'back', 'equal', 'zero', 'invert', 'increment-wrap')).toBe(
      true,
    );
    expect(descriptor.stencilFront.compare).toBe('always');
    expect(descriptor.stencilBack).toEqual({
      compare: 'equal',
      depthFailOperation: 'invert',
      failOperation: 'zero',
      passOperation: 'increment-wrap',
    });
    expect(setGlCustomRenderPipelineStencilFace(descriptor, 'both', 'less', 'keep', 'keep', 'keep')).toBe(true);
    expect(descriptor.stencilFront).toEqual(descriptor.stencilBack);
  });
});

describe('setGlCustomRenderPipelineStencilMasks', () => {
  it('sets eight-bit masks and refuses wider ones', () => {
    const { state } = makeState();
    const descriptor = makeDescriptor(state, 8);
    expect([descriptor.stencilReadMask, descriptor.stencilWriteMask]).toEqual([0xff, 0]);
    expect(setGlCustomRenderPipelineStencilMasks(descriptor, 0x0f, 0xf0)).toBe(true);
    expect(setGlCustomRenderPipelineStencilMasks(descriptor, 0x100, 0)).toBe(false);
    expect([descriptor.stencilReadMask, descriptor.stencilWriteMask]).toEqual([0x0f, 0xf0]);
  });
});

describe('setGlCustomSamplerDescriptorAddressModes', () => {
  it('sets each axis', () => {
    const descriptor = createGlCustomSamplerDescriptor('linear', 'repeat');
    expect(setGlCustomSamplerDescriptorAddressModes(descriptor, 'clamp-to-edge', 'mirror-repeat', 'repeat')).toBe(true);
    expect([descriptor.addressModeU, descriptor.addressModeV, descriptor.addressModeW]).toEqual([
      'clamp-to-edge',
      'mirror-repeat',
      'repeat',
    ]);
  });
});

describe('setGlCustomSamplerDescriptorFilters', () => {
  it('sets each filter', () => {
    const descriptor = createGlCustomSamplerDescriptor('linear', 'repeat');
    expect(setGlCustomSamplerDescriptorFilters(descriptor, 'nearest', 'linear', 'nearest')).toBe(true);
    expect([descriptor.magFilter, descriptor.minFilter, descriptor.mipmapFilter]).toEqual([
      'nearest',
      'linear',
      'nearest',
    ]);
  });
});

describe('setGlCustomSamplerDescriptorLodBias', () => {
  it('accepts only zero', () => {
    const descriptor = createGlCustomSamplerDescriptor('linear', 'repeat');
    const before = { ...descriptor };
    expect(setGlCustomSamplerDescriptorLodBias(descriptor, 0)).toBe(true);
    expect(setGlCustomSamplerDescriptorLodBias(descriptor, 0.5)).toBe(false);
    expect(descriptor).toEqual(before);
  });
});

describe('setGlCustomSamplerDescriptorLodClamps', () => {
  it('sets a valid range and refuses an invalid one', () => {
    const descriptor = createGlCustomSamplerDescriptor('linear', 'repeat');
    expect(setGlCustomSamplerDescriptorLodClamps(descriptor, 1, Infinity)).toBe(true);
    expect(setGlCustomSamplerDescriptorLodClamps(descriptor, -1, 2)).toBe(false);
    expect(setGlCustomSamplerDescriptorLodClamps(descriptor, 2, 1)).toBe(false);
    expect(setGlCustomSamplerDescriptorLodClamps(descriptor, 0, Number.NaN)).toBe(false);
    expect([descriptor.lodMinClamp, descriptor.lodMaxClamp]).toEqual([1, Infinity]);
  });
});

describe('setGlCustomSamplerDescriptorMaxAnisotropy', () => {
  it('sets one to sixteen', () => {
    const descriptor = createGlCustomSamplerDescriptor('linear', 'repeat');
    expect(setGlCustomSamplerDescriptorMaxAnisotropy(descriptor, 16)).toBe(true);
    expect(setGlCustomSamplerDescriptorMaxAnisotropy(descriptor, 0)).toBe(false);
    expect(setGlCustomSamplerDescriptorMaxAnisotropy(descriptor, 17)).toBe(false);
    expect(setGlCustomSamplerDescriptorMaxAnisotropy(descriptor, 1.5)).toBe(false);
    expect(descriptor.maxAnisotropy).toBe(16);
  });
});

describe('writeGlCustomBuffer', () => {
  it('writes aligned ranges inside the buffer and keeps the index copy current', () => {
    const { gl, state } = makeState();
    const indices = createGlCustomBuffer(state, 8, GlCustomBufferUsage.INDEX)!;
    const bytes = new Uint8Array([1, 2, 3, 4]);
    expect(writeGlCustomBuffer(state, indices, 4, bytes)).toBe(true);
    expect(gl.bufferSubData).toHaveBeenCalledWith(gl.ELEMENT_ARRAY_BUFFER, 4, bytes);
    expect(Array.from(indices.shadow!)).toEqual([0, 0, 0, 0, 1, 2, 3, 4]);
    expect(writeGlCustomBuffer(state, indices, 6, bytes)).toBe(false);
    expect(writeGlCustomBuffer(state, indices, 8, bytes)).toBe(false);
    expect(writeGlCustomBuffer(state, indices, 0, new Uint8Array(0))).toBe(false);
  });
});

describe('writeGlCustomTexture', () => {
  it('writes a region of one level and of cube faces, restoring the unpack alignment', () => {
    const { gl, state } = makeState();
    const texture = makeTexture(state, '2d', 1, 2)!;
    expect(writeGlCustomTexture(state, texture, 1, [0, 0, 0], [4, 4, 1], new Uint8Array(64))).toBe(true);
    expect(gl.texSubImage2D).toHaveBeenLastCalledWith(
      gl.TEXTURE_2D,
      1,
      0,
      0,
      4,
      4,
      gl.RGBA,
      gl.UNSIGNED_BYTE,
      expect.anything(),
    );
    expect(gl.pixelStorei).toHaveBeenLastCalledWith(gl.UNPACK_ALIGNMENT, 4);
    expect(writeGlCustomTexture(state, texture, 1, [1, 0, 0], [4, 4, 1], new Uint8Array(64))).toBe(false);
    expect(writeGlCustomTexture(state, texture, 0, [0, 0, 0], [4, 4, 1], new Uint8Array(60))).toBe(false);
    const cube = makeTexture(state, 'cube', 6, 1)!;
    vi.mocked(gl.texSubImage2D).mockClear();
    expect(writeGlCustomTexture(state, cube, 0, [0, 0, 2], [8, 8, 2], new Uint8Array(512))).toBe(true);
    expect(vi.mocked(gl.texSubImage2D).mock.calls.map(([target]) => target)).toEqual([
      gl.TEXTURE_CUBE_MAP_POSITIVE_X + 2,
      gl.TEXTURE_CUBE_MAP_POSITIVE_X + 3,
    ]);
  });

  it('writes whole blocks of a compressed format', () => {
    const { gl, state } = makeBptcState();
    const texture = createGlCustomTexture(
      state,
      createGlCustomTextureDescriptor('2d', 'bc7-rgba-unorm', 12, 12, 1, 2),
    )!;
    const blocks = new Uint8Array(32).fill(7);
    expect(writeGlCustomTexture(state, texture, 0, [4, 0, 0], [8, 4, 1], blocks)).toBe(true);
    expect(gl.compressedTexSubImage2D).toHaveBeenLastCalledWith(gl.TEXTURE_2D, 0, 4, 0, 8, 4, 0x8e8c, blocks);
    // Level 1 is 6 x 6, two blocks a side; GL takes the size clipped to the level.
    expect(writeGlCustomTexture(state, texture, 1, [0, 0, 0], [8, 8, 1], new Uint8Array(64))).toBe(true);
    expect(vi.mocked(gl.compressedTexSubImage2D).mock.lastCall?.slice(4, 6)).toEqual([6, 6]);
    vi.mocked(gl.compressedTexSubImage2D).mockClear();
    expect(writeGlCustomTexture(state, texture, 0, [2, 0, 0], [8, 4, 1], new Uint8Array(32))).toBe(false);
    expect(writeGlCustomTexture(state, texture, 0, [0, 0, 0], [6, 4, 1], new Uint8Array(32))).toBe(false);
    expect(writeGlCustomTexture(state, texture, 0, [0, 0, 0], [8, 4, 1], new Uint8Array(16))).toBe(false);
    expect(writeGlCustomTexture(state, texture, 0, [8, 0, 0], [8, 4, 1], new Uint8Array(32))).toBe(false);
    expect(gl.compressedTexSubImage2D).not.toHaveBeenCalled();
  });
});
