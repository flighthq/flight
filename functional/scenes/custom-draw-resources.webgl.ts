// custom-draw-resources — validates Flight's caller-drawing resources and validated draw commands on
// WebGL 2: buffers, a GLSL program, a written and mipmapped texture sampled through a view of one level,
// a sampler, a render pipeline with a uniform block, a sampler unit, a per-vertex and a per-instance
// buffer, a uniform range bound at an offset, and an indexed instanced draw, all built and recorded
// through render-gl between two Flight draws.
//
// Flight draws a blue rectangle. A custom draw then draws one indexed unit quad twice: the first
// instance fills YELLOW_QUAD with the texture, the second fills RED_QUAD with the same texture tinted
// by its instance colour (yellow times magenta is red). The texture's 2x2 level 0 is written yellow
// and its 1x1 level 1 is only ever rendered by mip generation; the view covers level 1 alone, so
// without the generated level both quads would be black. Their pixel placement comes from a uniform
// range bound at an offset of 256 bytes; the range at offset 0 would put both quads off screen. The
// caller's scissor stops at x = SCISSOR_RIGHT, so the right part of RED_QUAD is cut. Flight then draws
// a green rectangle over the yellow quad, which lands only if Flight restored its own state. The
// validated commands' refusals (a draw before a pipeline, a uniform buffer bound as a vertex buffer,
// an unaligned uniform offset, an indexed draw past the index buffer, an instance past the instance
// buffer) are asserted while the scene builds, and invalid GLSL must be explained.
import {
  GlCustomBufferUsage,
  appendGlCustomRenderPipelineTextureUnit,
  appendGlCustomRenderPipelineUniformBlock,
  appendGlCustomRenderPipelineVertexAttribute,
  appendGlCustomRenderPipelineVertexBuffer,
  beginGlCustomDraw,
  createGlCustomBuffer,
  createGlCustomRenderPipeline,
  createGlCustomRenderPipelineDescriptor,
  createGlCustomSampler,
  createGlCustomSamplerDescriptor,
  createGlCustomShaderProgram,
  createGlCustomTexture,
  createGlCustomTextureDescriptor,
  createGlCustomTextureView,
  createGlScreenRenderTarget,
  drawGlCustom,
  drawGlCustomIndexed,
  endGlCustomDraw,
  explainGlCustomShaderProgram,
  generateGlCustomTextureMipmaps,
  setGlCustomDrawIndexBuffer,
  setGlCustomDrawPipeline,
  setGlCustomDrawScissorRect,
  setGlCustomDrawTexture,
  setGlCustomDrawUniformBuffer,
  setGlCustomDrawVertexBuffer,
  writeGlCustomBuffer,
  writeGlCustomTexture,
} from '@flighthq/render-gl/contract';
import type { Bitmap, Node2D } from '@flighthq/sdk';
import {
  addNodeChild,
  appendShapeBeginFill,
  appendShapeEndFill,
  appendShapeRectangle,
  beginGlRenderPass,
  createDisplayObject,
  createMatrix,
  createShape,
  endGlRenderPass,
  getBitmapPixelRgb,
  prepareScene2DRender,
  renderGlScene2D,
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
const PLACEMENT_BINDING = 0;
const TEXTURE_UNIT = 1;

const QUAD_VERTEX = `#version 300 es
layout(std140) uniform Placement { vec2 u_scale; vec2 u_offset; };
layout(location = 0) in vec2 a_corner;
layout(location = 1) in vec2 a_origin;
layout(location = 2) in vec2 a_size;
layout(location = 3) in vec4 a_tint;
out vec4 v_tint;
void main() {
  gl_Position = vec4((a_origin + a_corner * a_size) * u_scale + u_offset, 0.5, 1.0);
  v_tint = a_tint;
}`;
const QUAD_FRAGMENT = `#version 300 es
precision mediump float;
uniform sampler2D u_texture;
in vec4 v_tint;
out vec4 o_color;
void main() { o_color = texture(u_texture, vec2(0.5, 0.5)) * v_tint; }`;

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
if (target.kind !== 'webgl') throw new Error('[custom-draw-resources] runs on the WebGL target only');
const { state, scale } = target;
const screen = createGlScreenRenderTarget(state.gl);

// Invalid GLSL builds nothing and explains why.
if (createGlCustomShaderProgram(state, QUAD_VERTEX, 'broken(') !== null) throw new Error('invalid GLSL built');
if (explainGlCustomShaderProgram(state, QUAD_VERTEX, 'broken(') === null) throw new Error('invalid GLSL unexplained');

const physicalWidth = WIDTH * scale;
const physicalHeight = HEIGHT * scale;
const program = createGlCustomShaderProgram(state, QUAD_VERTEX, QUAD_FRAGMENT)!;
const corners = createGlCustomBuffer(state, 32, GlCustomBufferUsage.VERTEX)!;
const indices = createGlCustomBuffer(state, 12, GlCustomBufferUsage.INDEX)!;
const instances = createGlCustomBuffer(state, 64, GlCustomBufferUsage.VERTEX)!;
const placement = createGlCustomBuffer(state, 512, GlCustomBufferUsage.UNIFORM)!;
if (createGlCustomBuffer(state, 6, GlCustomBufferUsage.VERTEX) !== null)
  throw new Error('an unaligned buffer was created');
writeGlCustomBuffer(state, corners, 0, new Uint8Array(new Float32Array([0, 0, 1, 0, 1, 1, 0, 1]).buffer));
writeGlCustomBuffer(state, indices, 0, new Uint8Array(new Uint16Array([0, 1, 2, 0, 2, 3]).buffer));
const instanceData = new Float32Array([...YELLOW_QUAD, 1, 1, 1, 1, ...RED_QUAD, 1, 0, 1, 1]);
writeGlCustomBuffer(state, instances, 0, new Uint8Array(instanceData.buffer));
// Offset 0 places everything off screen; offset 256 maps logical pixels to clip space.
const placementData = new Float32Array(128);
placementData.set([0, 0, 5, 5], 0);
placementData.set([(2 * scale) / physicalWidth, (-2 * scale) / physicalHeight, -1, 1], 64);
writeGlCustomBuffer(state, placement, 0, new Uint8Array(placementData.buffer));

const texture = createGlCustomTexture(state, createGlCustomTextureDescriptor('2d', 'rgba8unorm', 2, 2, 1, 2))!;
const yellowTexels = new Uint8Array([255, 255, 0, 255, 255, 255, 0, 255, 255, 255, 0, 255, 255, 255, 0, 255]);
expectRefused('a write past level 0', writeGlCustomTexture(state, texture, 0, [1, 0, 0], [2, 2, 1], yellowTexels));
expectAccepted('level 0 texels', writeGlCustomTexture(state, texture, 0, [0, 0, 0], [2, 2, 1], yellowTexels));
expectAccepted('mip generation', generateGlCustomTextureMipmaps(state, texture));
const view = createGlCustomTextureView(texture, 1, 1)!;
const sampler = createGlCustomSampler(state, createGlCustomSamplerDescriptor('nearest', 'clamp-to-edge'))!;

const pipelineDescriptor = createGlCustomRenderPipelineDescriptor(program);
appendGlCustomRenderPipelineUniformBlock(pipelineDescriptor, 'Placement', PLACEMENT_BINDING);
appendGlCustomRenderPipelineTextureUnit(pipelineDescriptor, 'u_texture', TEXTURE_UNIT);
appendGlCustomRenderPipelineVertexBuffer(pipelineDescriptor, 8, 'vertex');
appendGlCustomRenderPipelineVertexAttribute(pipelineDescriptor, 'float32x2', 0, 0);
appendGlCustomRenderPipelineVertexBuffer(pipelineDescriptor, 32, 'instance');
appendGlCustomRenderPipelineVertexAttribute(pipelineDescriptor, 'float32x2', 0, 1);
appendGlCustomRenderPipelineVertexAttribute(pipelineDescriptor, 'float32x2', 8, 2);
appendGlCustomRenderPipelineVertexAttribute(pipelineDescriptor, 'float32x4', 16, 3);
const pipeline = createGlCustomRenderPipeline(state, pipelineDescriptor)!;

const under = createDisplayObject();
addNodeChild(under, fillRectangle(BLUE, 0x0000ffff));
const over = createDisplayObject();
addNodeChild(over, fillRectangle(GREEN, 0x00ff00ff));
prepareScene2DRender(state, under);
prepareScene2DRender(state, over);
const dpiTransform = createMatrix(scale, 0, 0, scale, 0, 0);
const pass = beginGlRenderPass(state, screen, { color: [32 / 255, 32 / 255, 32 / 255, 1], depth: 1.0 });
renderGlScene2D(pass, under, dpiTransform);

const draw = beginGlCustomDraw(state)!;
expectRefused('a draw before its pipeline', drawGlCustom(draw, 6, 1, 0, 0));
expectAccepted('the pipeline', setGlCustomDrawPipeline(draw, pipeline));
expectRefused('an unaligned uniform offset', setGlCustomDrawUniformBuffer(draw, PLACEMENT_BINDING, placement, 4, 16));
expectAccepted('the uniform range', setGlCustomDrawUniformBuffer(draw, PLACEMENT_BINDING, placement, 256, 16));
expectAccepted('the texture', setGlCustomDrawTexture(draw, TEXTURE_UNIT, view, sampler));
expectRefused('a uniform buffer as a vertex buffer', setGlCustomDrawVertexBuffer(draw, 0, placement, 0));
expectAccepted('the corner buffer', setGlCustomDrawVertexBuffer(draw, 0, corners, 0));
expectAccepted('the instance buffer', setGlCustomDrawVertexBuffer(draw, 1, instances, 0));
expectAccepted('the index buffer', setGlCustomDrawIndexBuffer(draw, indices, 'uint16', 0));
expectRefused('an indexed draw past the index buffer', drawGlCustomIndexed(draw, 7, 2, 0, 0, 0));
expectRefused('an instance past the instance buffer', drawGlCustomIndexed(draw, 6, 3, 0, 0, 0));
expectAccepted('the scissor', setGlCustomDrawScissorRect(draw, 0, 0, SCISSOR_RIGHT * scale, physicalHeight));
expectAccepted('the indexed draw', drawGlCustomIndexed(draw, 6, 2, 0, 0, 0));
endGlCustomDraw(draw);
expectRefused('a command after the end', drawGlCustomIndexed(draw, 6, 2, 0, 0, 0));

renderGlScene2D(pass, over, dpiTransform);
endGlRenderPass(pass);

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
