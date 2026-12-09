// custom-shader-batch — validates CustomShaderMaterial on the 2D batch nodes (WebGPU): a TriangleBatch and a
// QuadBatch drawn through caller WGSL hooks Flight composes into its own batch program.
//
// The fragment hook proves three things the stock batch shader cannot produce: it samples the NODE texture
// at a mirrored UV (so the red-left / green-right texture reads green-left / red-right), it samples a NAMED
// material texture at a fixed arbitrary UV (0.25, 0.75), the only quadrant of that texture that is blue, and
// scales that blue by a material uniform (level 0.5), and it writes a per-vertex / per-quad attribute stream
// (`shade`) into red. The vertex hook tries to move every vertex to the origin; Flight writes the position
// after the hook from the batch geometry, so the shapes must still land where their geometry says. A third
// batch names a shader key with no registered source and must draw nothing at all.
import { createWebImageResourceFromCanvas } from '@flighthq/host-web';
import type { Bitmap } from '@flighthq/sdk';
import {
  addNodeChild,
  addTextureAtlasRegion,
  createCustomShaderMaterial,
  createDisplayObject,
  createQuadBatch,
  createRectangle,
  createTexture,
  createTextureAtlas,
  createTriangleBatch,
  getBitmapPixelRgb,
  wgpuCustomShaderQuadBatchRenderer,
  wgpuCustomShaderTriangleBatchRenderer,
  invalidateNodeLocalTransform,
  invalidateTriangleBatch,
  QuadBatchKind,
  registerWgpuCustomBatchShader,
  registerNodeRenderer,
  resizeTriangleBatch,
  setQuadBatchLocalBoundsRectangle,
  setTriangleBatchIndexRange,
  setTriangleBatchPositionRange,
  setTriangleBatchUvRange,
  TriangleBatchKind,
} from '@flighthq/sdk';
import type { Texture2D, WgpuRenderState } from '@flighthq/sdk';
import { createFunctionalTarget, declareAntialiasingPolicy } from '@ft/render';

const WIDTH = 800;
const HEIGHT = 600;
// The custom TriangleBatch quad and the no-source TriangleBatch quad, as [x, y, width, height].
const CUSTOM = [60, 100, 300, 200] as const;
const MISSING = [60, 360, 300, 200] as const;
// The QuadBatch draws two 64x64 quads (the atlas region size) at these node-local offsets.
const QUAD = 64;
const QUAD_BASE_X = 460;
const QUAD_BASE_Y = 140;
const QUAD_OFFSETS = [0, 160];

declareAntialiasingPolicy('aa');

const target = await createFunctionalTarget({
  width: WIDTH,
  height: HEIGHT,
  background: 0x000000ff,
  kinds: [QuadBatchKind],
  expectedImageDescription:
    'On an opaque black 800x600 field, a 300x200 rectangle at (60,100) is drawn by a custom shader: its left ' +
    'half reads as a cyan-green with a faint red ramp and its right half as a pink-magenta, because the hook ' +
    'samples the red-left/green-right texture mirrored, writes a left-to-right red ramp from a per-vertex ' +
    'stream, and adds half-intensity blue taken from a second texture. Green is full on the left half and ' +
    'zero on the right; red climbs from 0 at the left edge to full at the right edge; blue is a constant ' +
    'half intensity across it. To the right, two 64x64 squares at (460,140) and (620,140) show the same ' +
    'mirrored texture with half blue, split at their vertical midlines: the first, with per-quad stream 0, ' +
    'is green-cyan on its left half and dark navy on its right; the second, with stream 1, is pale yellow on ' +
    'its left half and pink on its right. ' +
    'The 300x200 area at (60,360) is pure black: that batch names a shader key with no source and draws ' +
    'nothing. Every other pixel is black.',
});
const state = target.state as WgpuRenderState;
registerNodeRenderer(state, TriangleBatchKind, wgpuCustomShaderTriangleBatchRenderer);
registerNodeRenderer(state, QuadBatchKind, wgpuCustomShaderQuadBatchRenderer);
registerWgpuCustomBatchShader(state, 'custom-shader-batch', {
  fragment: `fn flightCustomFragment(color : vec4f, v : FlightVertex) -> vec4f {
  let mirrored = flightSampleNodeTexture(vec2f(1.0 - v.texCoord.x, v.texCoord.y));
  let blue = flightSampleTexture_tint(vec2f(0.25, 0.75)).b;
  return vec4f(v.shade, mirrored.g, blue * custom.level.x, 1.0);
}`,
  vertex: `fn flightCustomVertex(v : FlightVertex) -> FlightVertex {
  var out = v;
  out.position = vec4f(0.0, 0.0, 0.0, 1.0);
  return out;
}`,
});

// Left half red, right half green; the custom hook reads it mirrored.
const nodeTexture = canvasTexture(64, 64, (ctx) => {
  ctx.fillStyle = 'rgb(255,0,0)';
  ctx.fillRect(0, 0, 32, 64);
  ctx.fillStyle = 'rgb(0,255,0)';
  ctx.fillRect(32, 0, 32, 64);
});
// Black except the bottom-left quadrant, which is blue: only UV (u < 0.5, v > 0.5) reads blue.
const tintTexture = canvasTexture(64, 64, (ctx) => {
  ctx.fillStyle = 'rgb(0,0,0)';
  ctx.fillRect(0, 0, 64, 64);
  ctx.fillStyle = 'rgb(0,0,255)';
  ctx.fillRect(0, 32, 32, 32);
});
const material = createCustomShaderMaterial({
  shaderKey: 'custom-shader-batch',
  textures: { tint: tintTexture },
  uniforms: { level: 0.5 },
});

const root = createDisplayObject();
addNodeChild(root, makeTriangleQuad(CUSTOM, material));
addNodeChild(root, makeTriangleQuad(MISSING, createCustomShaderMaterial({ shaderKey: 'no-such-source' })));

const atlas = createTextureAtlas({ texture: nodeTexture });
addTextureAtlasRegion(atlas, 0, 0, QUAD, QUAD);
const quads = createQuadBatch();
quads.data.atlas = atlas;
quads.data.transformType = 'vector2';
quads.data.instanceCount = QUAD_OFFSETS.length;
quads.data.ids = new Uint16Array(QUAD_OFFSETS.length);
quads.data.transforms = new Float32Array(QUAD_OFFSETS.flatMap((x) => [x, 0]));
quads.data.attributes = { shade: { components: 1, values: new Float32Array([0, 1]) } };
quads.material = material;
quads.x = QUAD_BASE_X;
quads.y = QUAD_BASE_Y;
setQuadBatchLocalBoundsRectangle(quads, createRectangle(0, 0, QUAD_OFFSETS[1] + QUAD, QUAD));
addNodeChild(root, quads);
invalidateNodeLocalTransform(quads);

target.render(root);

function canvasTexture(width: number, height: number, paint: (ctx: CanvasRenderingContext2D) => void): Texture2D {
  const canvas = document.createElement('canvas');
  canvas.width = width;
  canvas.height = height;
  paint(canvas.getContext('2d')!);
  return createTexture({ dimension: '2d', source: createWebImageResourceFromCanvas(canvas) });
}

// One axis-aligned quad as two triangles, textured with the full node texture, with a `shade` stream of 0
// on its left edge and 1 on its right.
function makeTriangleQuad(rect: readonly [number, number, number, number], quadMaterial: typeof material) {
  const [x, y, w, h] = rect;
  const batch = createTriangleBatch();
  resizeTriangleBatch(batch, 4, 6);
  setTriangleBatchPositionRange(batch, 0, [x, y, x + w, y, x + w, y + h, x, y + h]);
  setTriangleBatchUvRange(batch, 0, [0, 0, 0, 1, 0, 0, 1, 1, 0, 0, 1, 0]);
  setTriangleBatchIndexRange(batch, 0, [0, 1, 2, 0, 2, 3]);
  batch.data.texture = nodeTexture;
  batch.data.attributes = { shade: { components: 1, values: new Float32Array([0, 1, 1, 0]) } };
  invalidateTriangleBatch(batch);
  batch.material = quadMaterial;
  return batch;
}

export function assertRender(frame: Readonly<Bitmap>): void {
  const s = frame.width / WIDTH;
  const at = (x: number, y: number): number => getBitmapPixelRgb(frame, Math.round(x * s), Math.round(y * s));
  const [cx, cy, cw, ch] = CUSTOM;
  // A quarter in from each side: shade 0.25 / 0.75, the mirrored texture green / red, blue at half.
  expectRgb('triangle left quarter', at(cx + cw * 0.25, cy + ch / 2), [64, 255, 128]);
  expectRgb('triangle right quarter', at(cx + cw * 0.75, cy + ch / 2), [191, 0, 128]);
  // The vertex hook could not move the geometry: the rectangle's own corners are drawn, the origin is not.
  expectRgb('triangle near top-left corner', at(cx + 4, cy + 4), [3, 255, 128]);
  expectRgb('origin', at(4, 4), [0, 0, 0]);
  // A batch whose key has no source draws nothing, not the standard material.
  const [mx, my, mw, mh] = MISSING;
  expectRgb('missing-source batch', at(mx + mw / 2, my + mh / 2), [0, 0, 0]);
  // Per-quad stream: the first quad has no red, the second full red; both read the mirrored left (green).
  expectRgb('quad 0', at(QUAD_BASE_X + QUAD * 0.25, QUAD_BASE_Y + QUAD / 2), [0, 255, 128]);
  expectRgb('quad 0 right', at(QUAD_BASE_X + QUAD * 0.75, QUAD_BASE_Y + QUAD / 2), [0, 0, 128]);
  expectRgb('quad 1', at(QUAD_BASE_X + QUAD_OFFSETS[1] + QUAD * 0.25, QUAD_BASE_Y + QUAD / 2), [255, 255, 128]);
  expectRgb('quad 1 right', at(QUAD_BASE_X + QUAD_OFFSETS[1] + QUAD * 0.75, QUAD_BASE_Y + QUAD / 2), [255, 0, 128]);
}

function expectRgb(label: string, rgb: number, expected: readonly [number, number, number]): void {
  const actual = [(rgb >> 16) & 255, (rgb >> 8) & 255, rgb & 255];
  if (actual.some((value, i) => Math.abs(value - expected[i]) > 24)) {
    throw new Error(`[custom-shader-batch] ${label}: expected rgb(${expected}) got rgb(${actual})`);
  }
}
