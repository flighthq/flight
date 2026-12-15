// scene2d-cache-clip-alpha — a cached node's own clip and alpha composite exactly as the live node would,
// when the cache origin is nonzero and the parent is transformed.
//
// Clip panel: a parent scaled 2x at (100, 100) holds a cached container whose white content starts at local
// (30, 30), so its cache origin is nonzero, and whose own clip keeps local 40..90 (device 180..280). A clip
// shifted by the cache origin lands on device 240..340 instead, so (200, 200) goes black and (300, 300) white.
//
// Alpha panel: a parent at alpha 0.8 holds a cached container at alpha 0.5. The cache is group opacity: the
// bake leaves the node's own alpha out and the composite applies 0.5 * 0.8 once, so white over black reads
// 102. Applying the node alpha in both the bake and the composite reads 51; dropping the parent's reads 128.
//
// Canvas, WebGL and WebGPU bake through the engine; DOM caches are custom-baked, so the DOM cells draw the
// content into the cache canvas at full opacity and place it by the cache transform.
import { webHostCanvas } from '@flighthq/host-web';
import { ensureDomRenderCacheTarget } from '@flighthq/scene2d-dom/contract';
import type { Bitmap, Node2D } from '@flighthq/sdk';
import {
  addNodeChild,
  appendShapeBeginFill,
  appendShapeEndFill,
  appendShapeRectangle,
  createCanvasCacheState,
  createClipRegionFromRectangle,
  createDisplayObject,
  createGlCacheState,
  createRenderCache,
  createShape,
  createWgpuCacheState,
  setMatrix,
  getBitmapPixelRgb,
  getCanvasRenderStateTextureResolvers,
  refreshCanvasRenderCache,
  refreshGlRenderCache,
  refreshWgpuRenderCache,
  setNode2DClip,
  ShapeKind,
  useRenderCache,
} from '@flighthq/sdk';
import { createFunctionalTarget, declareAntialiasingPolicy } from '@ft/render';

declareAntialiasingPolicy('no-aa');

const target = await createFunctionalTarget({
  contextAttributes: { antialias: false },
  width: 800,
  height: 600,
  background: 0x000000ff,
  kinds: [ShapeKind],
  cache: true,
  clip: true,
  expectedImageDescription:
    'An 800x600 opaque black field with two flat, axis-aligned squares. On the left, a pure white 100x100 ' +
    'square spans x 180-280, y 180-280, with straight edges; the black field around it, including near ' +
    'x 300, y 300 and near x 170, y 170, is pure black. On the right, a flat mid-grey 100x100 square of ' +
    'value 102 (40% white over black) spans x 520-620, y 120-220. Neither square is doubled, offset, ' +
    'softened or graded.',
});

function whiteRect(x: number, y: number, size: number): Node2D {
  const shape = createShape();
  appendShapeBeginFill(shape, 0xffffffff, 1);
  appendShapeRectangle(shape, x, y, size, size);
  appendShapeEndFill(shape);
  return shape;
}

const root = createDisplayObject();

// Clip panel: parent scaled 2x at (100, 100); the cached child's content starts at local (30, 30), so the
// cache origin is nonzero, and its own clip keeps local 40..90.
const clipParent = createDisplayObject();
clipParent.x = 100;
clipParent.y = 100;
clipParent.scaleX = 2;
clipParent.scaleY = 2;
const clipped = createDisplayObject();
addNodeChild(clipped, whiteRect(30, 30, 100));
setNode2DClip(clipped, createClipRegionFromRectangle({ x: 40, y: 40, width: 50, height: 50 }));
addNodeChild(clipParent, clipped);
addNodeChild(root, clipParent);

// Alpha panel: parent alpha 0.8 at (500, 100); cached child alpha 0.5 with content at local (20, 20).
const alphaParent = createDisplayObject();
alphaParent.x = 500;
alphaParent.y = 100;
alphaParent.alpha = 0.8;
const faded = createDisplayObject();
faded.alpha = 0.5;
addNodeChild(faded, whiteRect(20, 20, 100));
addNodeChild(alphaParent, faded);
addNodeChild(root, alphaParent);

for (const source of [clipped, faded]) {
  const cache = createRenderCache();
  if (target.kind === 'canvas') {
    const cacheState = createCanvasCacheState(
      target.state,
      target.state.registries,
      getCanvasRenderStateTextureResolvers(target.state),
      { pixelRatio: target.state.pixelRatio, sceneGraphSyncPolicy: target.state.sceneGraphSyncPolicy },
    );
    refreshCanvasRenderCache(target.state, cacheState, cache, source);
  } else if (target.kind === 'webgl') {
    const cacheState = createGlCacheState(target.state, {
      ...target.state.registries,
      pixelRatio: target.state.pixelRatio,
      sceneGraphSyncPolicy: target.state.sceneGraphSyncPolicy,
    });
    refreshGlRenderCache(target.state, cacheState, cache, source);
  } else if (target.kind === 'webgpu') {
    const cacheState = createWgpuCacheState(target.state, target.state.deviceState, {
      ...target.state.registries,
      format: target.state.format,
      pixelRatio: target.state.pixelRatio,
      sceneGraphSyncPolicy: target.state.sceneGraphSyncPolicy,
    });
    refreshWgpuRenderCache(target.state, cacheState, cache, source);
  } else if (target.kind === 'dom') {
    // DOM caches are custom-baked: draw the source's 100x100 white content at full opacity and place it at
    // its content origin, (30, 30) or (20, 20) in the node's local space.
    const origin = source === clipped ? 30 : 20;
    const bake = ensureDomRenderCacheTarget(webHostCanvas, target.state, cache, 100, 100);
    bake.context.fillStyle = '#ffffff';
    bake.context.fillRect(0, 0, 100, 100);
    setMatrix(cache.transform, 1, 0, 0, 1, origin, origin);
  } else {
    continue;
  }
  useRenderCache(target.state, source, cache);
}

target.render(root);

export function assertRender(bitmap: Readonly<Bitmap>): void {
  const sample = (x: number, y: number): number => getBitmapPixelRgb(bitmap, x, y);
  // Clip: local 40..90 under scale 2 at 100 is device 180..280.
  const clipInside = sample(200, 200);
  const clipInsideLate = sample(270, 270);
  const clipOutside = sample(300, 300);
  // Alpha: white at 0.5 * 0.8 over black is 102.
  const alphaRed = (sample(570, 170) >> 16) & 0xff;
  const problems: string[] = [];
  if (clipInside !== 0xffffff) problems.push(`clip inside 0x${clipInside.toString(16)}`);
  if (clipInsideLate !== 0xffffff) problems.push(`clip inside late 0x${clipInsideLate.toString(16)}`);
  if (clipOutside !== 0) problems.push(`clip outside 0x${clipOutside.toString(16)}`);
  if (Math.abs(alphaRed - 102) > 3) problems.push(`alpha ${alphaRed}`);
  const values = `clipInside=0x${clipInside.toString(16)} clipInsideLate=0x${clipInsideLate.toString(16)} clipOutside=0x${clipOutside.toString(16)} alphaRed=${alphaRed}`;
  if (problems.length > 0) throw new Error(`${problems.join('; ')} [${values}]`);
}
