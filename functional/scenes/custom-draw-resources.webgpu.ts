// custom-draw-resources — validates Flight's caller-drawing resources and validated draw commands on
// WebGPU: buffers, a shader module, a written and mipmapped texture sampled through a view of one level,
// a bind group layout and bind group with a
// dynamic uniform offset, a render pipeline with a per-vertex and a per-instance buffer, and an
// indexed instanced draw, all built and recorded through render-wgpu between two Flight draws.
//
// Flight draws a blue rectangle. A custom draw then draws one indexed unit quad twice: the first
// instance fills YELLOW_QUAD with the texture, the second fills RED_QUAD with the same texture tinted
// by its instance colour (yellow times magenta is red). The texture's 2x2 level 0 is written yellow
// and its 1x1 level 1 is only ever rendered by mip generation; the view covers level 1 alone, so
// without the generated level both quads would be black. Their pixel placement comes
// from a uniform read at a dynamic offset of 256 bytes; the uniform at offset 0 would put both quads
// off screen. The caller's scissor stops at x = SCISSOR_RIGHT, so the right part of RED_QUAD is cut.
// Flight then draws a green rectangle over the yellow quad, which lands only if Flight restored its
// own state. The validated commands' refusals (a draw before a pipeline, a uniform buffer bound as a
// vertex buffer, an unaligned dynamic offset, an indexed draw past the index buffer) are asserted
// while the scene builds, and invalid WGSL must be reported through the device's error scope.
import {
  WgpuCustomBufferUsage,
  WgpuShaderStage,
  appendWgpuBindGroupBuffer,
  appendWgpuBindGroupLayoutBuffer,
  appendWgpuBindGroupLayoutSampler,
  appendWgpuBindGroupLayoutTexture,
  appendWgpuBindGroupSampler,
  appendWgpuBindGroupTextureView,
  appendWgpuRenderPipelineBindGroupLayout,
  appendWgpuRenderPipelineVertexAttribute,
  appendWgpuRenderPipelineVertexBuffer,
  beginWgpuCustomDraw,
  createWgpuBindGroup,
  createWgpuBindGroupDescriptor,
  createWgpuBindGroupLayout,
  createWgpuBindGroupLayoutDescriptor,
  createWgpuBuffer,
  createWgpuCustomDrawRenderPipeline,
  createWgpuRenderPipelineDescriptor,
  createWgpuSampler,
  createWgpuSamplerDescriptor,
  createWgpuShaderModule,
  createWgpuTexture,
  createWgpuTextureDescriptor,
  createWgpuTextureView,
  drawWgpuCustom,
  drawWgpuCustomIndexed,
  endWgpuCustomDraw,
  generateWgpuTextureMipmaps,
  setWgpuCustomDrawBindGroup,
  setWgpuCustomDrawIndexBuffer,
  setWgpuCustomDrawPipeline,
  setWgpuCustomDrawScissorRect,
  setWgpuCustomDrawVertexBuffer,
  setWgpuTextureDescriptorFormat,
  setWgpuTextureDescriptorMipLevelCount,
  writeWgpuBuffer,
  writeWgpuTexture,
} from '@flighthq/render-wgpu/contract';
import type { WgpuDevice } from '@flighthq/render-wgpu/contract';
import type { Bitmap, Node2D } from '@flighthq/sdk';
import {
  addNodeChild,
  appendShapeBeginFill,
  appendShapeEndFill,
  appendShapeRectangle,
  beginWgpuRenderPass,
  createDisplayObject,
  createMatrix,
  createShape,
  endWgpuRenderPass,
  getBitmapPixelRgb,
  prepareScene2DRender,
  renderWgpuScene2D,
  ShapeKind,
} from '@flighthq/sdk';
import { createFunctionalTarget, declareAntialiasingPolicy } from '@ft/render';

const WIDTH = 800;
const HEIGHT = 600;
// Logical rectangles as [x, y, width, height].
const BLUE = [100, 150, 300, 300] as const;
const YELLOW_QUAD = [300, 100, 300, 200] as const;
const RED_QUAD = [150, 480, 600, 60] as const;
const GREEN = [450, 250, 100, 150] as const;
const SCISSOR_RIGHT = 650;

const QUAD_WGSL = `
struct Placement { scale : vec2f, offset : vec2f, }
@group(0) @binding(0) var<uniform> placement : Placement;
@group(0) @binding(1) var tex : texture_2d<f32>;
@group(0) @binding(2) var samp : sampler;
struct VOut { @builtin(position) pos : vec4f, @location(0) tint : vec4f, }
@vertex fn vs(@location(0) corner : vec2f, @location(1) origin : vec2f, @location(2) size : vec2f,
              @location(3) tint : vec4f) -> VOut {
  var out : VOut;
  out.pos = vec4f((origin + corner * size) * placement.scale + placement.offset, 0.5, 1.0);
  out.tint = tint;
  return out;
}
@fragment fn fs(in : VOut) -> @location(0) vec4f {
  return textureSample(tex, samp, vec2f(0.5, 0.5)) * in.tint;
}`;

declareAntialiasingPolicy('no-aa');

const target = await createFunctionalTarget({
  width: WIDTH,
  height: HEIGHT,
  background: 0x202020ff,
  kinds: [ShapeKind],
  expectedImageDescription:
    'On an opaque near-black 800x600 field (a very dark grey, RGB 32 32 32): a blue rectangle spanning x 100-400, y 150-450; a ' +
    'yellow rectangle spanning x 300-600, y 100-300 drawn on top of the blue where they overlap (x 300-400, y 150-300 is ' +
    'yellow); a green rectangle spanning x 450-550, y 250-400 drawn on top of the yellow where they overlap; and a red ' +
    'band spanning x 150-650, y 480-540 that stops at x 650 where the caller scissor ends. All edges are hard and ' +
    'axis-aligned and every rectangle is one flat colour. Every other pixel is the near-black field, including x 650-750 ' +
    'of the band row.',
});
if (target.kind !== 'webgpu') throw new Error('[custom-draw-resources] runs on the WebGPU target only');
const { screen, state, scale } = target;
// WgpuDevice names only the members portable code calls; error scopes are the browser GPUDevice's own
// asynchronous validation channel, which this browser-only scene reads directly.
const device = state.device as WgpuDevice & WgpuErrorScopeDevice;

// Invalid WGSL is refused by the device asynchronously, through its error scope.
device.pushErrorScope('validation');
createWgpuShaderModule(state, 'fn broken(');
if ((await device.popErrorScope()) === null) throw new Error('invalid WGSL was not reported by the device');

const physicalWidth = WIDTH * scale;
const physicalHeight = HEIGHT * scale;
const module = createWgpuShaderModule(state, QUAD_WGSL);
const corners = createWgpuBuffer(state, 32, WgpuCustomBufferUsage.VERTEX)!;
const indices = createWgpuBuffer(state, 12, WgpuCustomBufferUsage.INDEX)!;
const instances = createWgpuBuffer(state, 64, WgpuCustomBufferUsage.VERTEX)!;
const placement = createWgpuBuffer(state, 512, WgpuCustomBufferUsage.UNIFORM)!;
if (createWgpuBuffer(state, 6, WgpuCustomBufferUsage.VERTEX) !== null)
  throw new Error('an unaligned buffer was created');
writeWgpuBuffer(state, corners, 0, new Uint8Array(new Float32Array([0, 0, 1, 0, 1, 1, 0, 1]).buffer));
writeWgpuBuffer(state, indices, 0, new Uint8Array(new Uint16Array([0, 1, 2, 0, 2, 3]).buffer));
const instanceData = new Float32Array([...YELLOW_QUAD, 1, 1, 1, 1, ...RED_QUAD, 1, 0, 1, 1]);
writeWgpuBuffer(state, instances, 0, new Uint8Array(instanceData.buffer));
// Offset 0 places everything off screen; offset 256 maps logical pixels to clip space.
const placementData = new Float32Array(128);
placementData.set([0, 0, 5, 5], 0);
placementData.set([(2 * scale) / physicalWidth, (-2 * scale) / physicalHeight, -1, 1], 64);
writeWgpuBuffer(state, placement, 0, new Uint8Array(placementData.buffer));

const textureDescriptor = createWgpuTextureDescriptor(2, 2)!;
expectAccepted('an rgba8unorm format', setWgpuTextureDescriptorFormat(textureDescriptor, 'rgba8unorm'));
expectAccepted('the full mip chain', setWgpuTextureDescriptorMipLevelCount(textureDescriptor, 0));
const texture = createWgpuTexture(state, textureDescriptor)!;
const yellowTexels = new Uint8Array([255, 255, 0, 255, 255, 255, 0, 255, 255, 255, 0, 255, 255, 255, 0, 255]);
expectRefused('a write past level 0', writeWgpuTexture(state, texture, 0, 1, 0, 0, 2, 2, 1, yellowTexels, 8, 2));
expectAccepted('level 0 texels', writeWgpuTexture(state, texture, 0, 0, 0, 0, 2, 2, 1, yellowTexels, 8, 2));
expectAccepted('mip generation', generateWgpuTextureMipmaps(state, texture));
const view = createWgpuTextureView(state, texture, '2d', 1, 1, 0, 0)!;
const sampler = createWgpuSampler(state, createWgpuSamplerDescriptor('nearest', 'clamp-to-edge'))!;

const layoutDescriptor = createWgpuBindGroupLayoutDescriptor();
appendWgpuBindGroupLayoutBuffer(layoutDescriptor, 0, WgpuShaderStage.VERTEX, false, true);
appendWgpuBindGroupLayoutTexture(layoutDescriptor, 1, WgpuShaderStage.FRAGMENT, '2d');
appendWgpuBindGroupLayoutSampler(layoutDescriptor, 2, WgpuShaderStage.FRAGMENT, false);
const layout = createWgpuBindGroupLayout(state, layoutDescriptor)!;
const groupDescriptor = createWgpuBindGroupDescriptor(layout);
appendWgpuBindGroupBuffer(groupDescriptor, 0, placement, 0, 16);
appendWgpuBindGroupTextureView(groupDescriptor, 1, view);
if (createWgpuBindGroup(state, groupDescriptor) !== null) throw new Error('a group missing a binding was created');
appendWgpuBindGroupSampler(groupDescriptor, 2, sampler);
const group = createWgpuBindGroup(state, groupDescriptor)!;

const pipelineDescriptor = createWgpuRenderPipelineDescriptor(module, 'vs', 'fs');
appendWgpuRenderPipelineBindGroupLayout(pipelineDescriptor, layout);
appendWgpuRenderPipelineVertexBuffer(pipelineDescriptor, 8, 'vertex');
appendWgpuRenderPipelineVertexAttribute(pipelineDescriptor, 'float32x2', 0, 0);
appendWgpuRenderPipelineVertexBuffer(pipelineDescriptor, 32, 'instance');
appendWgpuRenderPipelineVertexAttribute(pipelineDescriptor, 'float32x2', 0, 1);
appendWgpuRenderPipelineVertexAttribute(pipelineDescriptor, 'float32x2', 8, 2);
appendWgpuRenderPipelineVertexAttribute(pipelineDescriptor, 'float32x4', 16, 3);

const under = createDisplayObject();
addNodeChild(under, fillRectangle(BLUE, 0x0000ffff));
const over = createDisplayObject();
addNodeChild(over, fillRectangle(GREEN, 0x00ff00ff));
prepareScene2DRender(state, under);
prepareScene2DRender(state, over);
const dpiTransform = createMatrix(scale, 0, 0, scale, 0, 0);
const pass = beginWgpuRenderPass(state, screen, { color: [32 / 255, 32 / 255, 32 / 255, 1], depth: 1.0 });
renderWgpuScene2D(pass, under, dpiTransform);

const draw = beginWgpuCustomDraw(state)!;
const pipeline = createWgpuCustomDrawRenderPipeline(draw, pipelineDescriptor)!;
expectRefused('a draw before its pipeline', drawWgpuCustom(draw, 6, 1, 0, 0));
expectAccepted('the pipeline', setWgpuCustomDrawPipeline(draw, pipeline));
expectRefused('an unaligned dynamic offset', setWgpuCustomDrawBindGroup(draw, 0, group, new Uint32Array([4])));
expectAccepted('the bind group', setWgpuCustomDrawBindGroup(draw, 0, group, new Uint32Array([256])));
expectRefused('a uniform buffer as a vertex buffer', setWgpuCustomDrawVertexBuffer(draw, 0, placement, 0));
expectAccepted('the corner buffer', setWgpuCustomDrawVertexBuffer(draw, 0, corners, 0));
expectAccepted('the instance buffer', setWgpuCustomDrawVertexBuffer(draw, 1, instances, 0));
expectAccepted('the index buffer', setWgpuCustomDrawIndexBuffer(draw, indices, 'uint16', 0));
expectRefused('an indexed draw past the index buffer', drawWgpuCustomIndexed(draw, 7, 2, 0, 0, 0));
expectRefused('an instance past the instance buffer', drawWgpuCustomIndexed(draw, 6, 3, 0, 0, 0));
expectAccepted('the scissor', setWgpuCustomDrawScissorRect(draw, 0, 0, SCISSOR_RIGHT * scale, physicalHeight));
expectAccepted('the indexed draw', drawWgpuCustomIndexed(draw, 6, 2, 0, 0, 0));
endWgpuCustomDraw(draw);
expectRefused('a command after the end', drawWgpuCustomIndexed(draw, 6, 2, 0, 0, 0));

renderWgpuScene2D(pass, over, dpiTransform);
endWgpuRenderPass(pass);

export function assertRender(frame: Readonly<Bitmap>): void {
  const s = frame.width / WIDTH;
  const at = (x: number, y: number): number => getBitmapPixelRgb(frame, Math.round(x * s), Math.round(y * s));
  const field = 0x202020;
  expectRgb('blue under the custom draw', at(200, 400), 0x0000ff);
  expectRgb('yellow from the texture', at(350, 200), 0xffff00);
  expectRgb('yellow alone', at(580, 120), 0xffff00);
  expectRgb('green over the yellow', at(500, 275), 0x00ff00);
  expectRgb('red from the tinted second instance', at(200, 510), 0xff0000);
  expectRgb('red up to the scissor', at(640, 510), 0xff0000);
  // Right of the caller's scissor: the second instance was cut there.
  expectRgb('field right of the scissor', at(700, 510), field);
  expectRgb('field above the yellow', at(450, 90), field);
  expectRgb('field', at(760, 50), field);
}

function expectAccepted(label: string, accepted: boolean): void {
  if (!accepted) throw new Error(`${label} was refused`);
}

function expectRefused(label: string, accepted: boolean): void {
  if (accepted) throw new Error(`${label} was accepted`);
}

function expectRgb(label: string, actual: number, expected: number): void {
  if (actual !== expected) {
    throw new Error(`${label}: expected #${hex(expected)}, got #${hex(actual)}`);
  }
}

function fillRectangle(rect: readonly [number, number, number, number], color: number): Node2D {
  const [x, y, width, height] = rect;
  const shape = createShape();
  appendShapeBeginFill(shape, color, 1);
  appendShapeRectangle(shape, 0, 0, width, height);
  appendShapeEndFill(shape);
  shape.x = x;
  shape.y = y;
  return shape;
}

function hex(value: number): string {
  return value.toString(16).padStart(6, '0');
}

interface WgpuErrorScopeDevice {
  popErrorScope(): Promise<unknown>;
  pushErrorScope(filter: 'validation'): void;
}
