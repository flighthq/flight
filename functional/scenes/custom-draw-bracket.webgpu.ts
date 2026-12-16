// custom-draw-bracket — validates the explicit WebGPU custom draw bracket: caller WebGPU commands recorded
// into Flight's open pass between two Flight draws, with Flight's own state restored afterwards.
//
// Flight draws a blue rectangle; then beginWgpuCustomDraw lends the pass and the caller builds its own
// pipeline from getWgpuCustomDrawTarget, sets a viewport over YELLOW_VIEWPORT and a scissor that stops at
// x = SCISSOR_RIGHT, and draws a full-viewport yellow quad; then Flight draws two green rectangles. Yellow
// over blue proves the custom draw lands after Flight's earlier geometry (begin flushes it). Green over
// yellow proves Flight's later geometry lands after the custom draw. The second green rectangle sits right
// of the caller's scissor and outside its viewport: it lands, at its own place and size, only because
// endWgpuCustomDraw restored Flight's viewport and scissor. The bracket's refusals (a nested custom draw, a
// pass begin or end while the draw holds the pass, the target and commands after the end) are asserted while
// the scene builds; any violation is a page error.
import {
  beginWgpuCustomDraw,
  endWgpuCustomDraw,
  getWgpuCustomDrawPass,
  getWgpuCustomDrawTarget,
} from '@flighthq/render-wgpu/contract';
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
const YELLOW_VIEWPORT = [300, 100, 300, 200] as const;
const GREEN_OVER = [450, 250, 100, 150] as const;
const GREEN_RESTORED = [650, 400, 100, 100] as const;
const SCISSOR_RIGHT = 620;

const QUAD_WGSL = `
@vertex fn vs(@builtin(vertex_index) index : u32) -> @builtin(position) vec4f {
  var corners = array<vec2f, 6>(
    vec2f(-1.0, -1.0), vec2f(1.0, -1.0), vec2f(1.0, 1.0),
    vec2f(-1.0, -1.0), vec2f(1.0, 1.0), vec2f(-1.0, 1.0));
  return vec4f(corners[index], 0.5, 1.0);
}
@fragment fn fs() -> @location(0) vec4f {
  return vec4f(1.0, 1.0, 0.0, 1.0);
}`;

declareAntialiasingPolicy('no-aa');

const target = await createFunctionalTarget({
  width: WIDTH,
  height: HEIGHT,
  background: 0x202020ff,
  kinds: [ShapeKind],
  expectedImageDescription:
    'On an opaque near-black 800x600 field (a very dark grey, RGB 32 32 32): a blue rectangle spanning x 100-400, y 150-450; a ' +
    'yellow rectangle spanning x 300-600, y 100-300 drawn on top of the blue where they overlap (x 300-400, ' +
    'y 150-300 is yellow); a green rectangle spanning x 450-550, y 250-400 drawn on top of the yellow where ' +
    'they overlap (x 450-550, y 250-300 is green); and a second green 100x100 square spanning x 650-750, ' +
    'y 400-500 on the bare field. All edges are hard and axis-aligned and every rectangle is one flat colour. ' +
    'Every other pixel is the near-black field, including x 280-300 just left of the yellow above the blue.',
});
if (target.kind !== 'webgpu') throw new Error('[custom-draw-bracket] runs on the WebGPU target only');
const { screen, state, scale } = target;
const device = state.device;

const under = createDisplayObject();
addNodeChild(under, fillRectangle(BLUE, 0x0000ffff));
const over = createDisplayObject();
addNodeChild(over, fillRectangle(GREEN_OVER, 0x00ff00ff));
addNodeChild(over, fillRectangle(GREEN_RESTORED, 0x00ff00ff));

if (beginWgpuCustomDraw(state) !== null) throw new Error('a custom draw opened outside any pass');
prepareScene2DRender(state, under);
prepareScene2DRender(state, over);
const dpiTransform = createMatrix(scale, 0, 0, scale, 0, 0);
const pass = beginWgpuRenderPass(state, screen, { color: [32 / 255, 32 / 255, 32 / 255, 1], depth: 1.0 });
renderWgpuScene2D(pass, under, dpiTransform);

const draw = beginWgpuCustomDraw(state);
if (draw === null) throw new Error('the custom draw did not open inside the pass');
if (beginWgpuCustomDraw(state) !== null) throw new Error('a second custom draw opened on the same pass');
expectThrows('pass begin', () => beginWgpuRenderPass(state, screen));
expectThrows('pass end', () => endWgpuRenderPass(pass));
const drawTarget = getWgpuCustomDrawTarget(draw);
const encoder = getWgpuCustomDrawPass(draw);
if (drawTarget === null || encoder === null) throw new Error('the open custom draw lent no target or pass');
if (drawTarget.width !== Math.round(WIDTH * scale)) throw new Error('the custom draw target is not physical');
const module = device.createShaderModule({ code: QUAD_WGSL });
const stencil = { compare: drawTarget.stencilReference === 0 ? 'always' : 'equal' } as const;
const pipeline = device.createRenderPipeline({
  layout: 'auto',
  vertex: { module, entryPoint: 'vs' },
  fragment: { module, entryPoint: 'fs', targets: [{ format: drawTarget.colorFormat }] },
  depthStencil: {
    format: drawTarget.depthStencilFormat,
    depthWriteEnabled: false,
    depthCompare: 'always',
    stencilFront: stencil,
    stencilBack: stencil,
  },
  multisample: { count: drawTarget.sampleCount },
});
const [vx, vy, vw, vh] = YELLOW_VIEWPORT;
encoder.setPipeline(pipeline);
encoder.setViewport(vx * scale, vy * scale, vw * scale, vh * scale, 0, 1);
encoder.setScissorRect(0, 0, Math.round(SCISSOR_RIGHT * scale), drawTarget.height);
encoder.draw(6);
endWgpuCustomDraw(draw);
if (getWgpuCustomDrawTarget(draw) !== null) throw new Error('an ended custom draw still reports a target');
if (getWgpuCustomDrawPass(draw) !== null) throw new Error('an ended custom draw still lends its pass');
expectThrows('command after end', () => encoder.draw(6));

renderWgpuScene2D(pass, over, dpiTransform);
endWgpuRenderPass(pass);

export function assertRender(frame: Readonly<Bitmap>): void {
  const s = frame.width / WIDTH;
  const at = (x: number, y: number): number => getBitmapPixelRgb(frame, Math.round(x * s), Math.round(y * s));
  const field = 0x202020;
  expectRgb('blue under the custom draw', at(200, 400), 0x0000ff);
  expectRgb('yellow alone', at(450, 150), 0xffff00);
  expectRgb('yellow over the earlier blue', at(350, 200), 0xffff00);
  expectRgb('green over the yellow', at(500, 275), 0x00ff00);
  expectRgb('green below the yellow', at(500, 375), 0x00ff00);
  // Right of the caller's scissor and outside its viewport: present only if Flight's state was restored.
  expectRgb('green after restoration', at(700, 450), 0x00ff00);
  expectRgb('green restored to its own size', at(652, 402), 0x00ff00);
  expectRgb('field right of the restored green', at(760, 450), field);
  // The caller's viewport bounds the quad: just outside it is still field.
  expectRgb('field left of the viewport', at(290, 120), field);
  expectRgb('field above the viewport', at(450, 90), field);
  expectRgb('field', at(760, 50), field);
}

function expectRgb(label: string, actual: number, expected: number): void {
  if (actual !== expected) {
    throw new Error(`${label}: expected #${hex(expected)}, got #${hex(actual)}`);
  }
}

function expectThrows(label: string, action: () => unknown): void {
  try {
    action();
  } catch {
    return;
  }
  throw new Error(`${label} was accepted while the custom draw held the pass`);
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
