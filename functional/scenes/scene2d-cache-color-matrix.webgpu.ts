import { createWebImageResourceFromCanvas } from '@flighthq/host-web';
import type { Bitmap, WgpuRenderState, Node2D } from '@flighthq/sdk';
import {
  addNodeChild,
  addTextureAtlasRegion,
  createColorMatrixAdjustment,
  createDisplayObject,
  createRenderCache,
  createSprite,
  createTexture,
  createTextureAtlas,
  createWgpuCacheState,
  getBitmapPixelRgb,
  getTextureAtlasRegionTexture,
  invalidateNodeLocalTransform,
  refreshWgpuRenderCache,
  registerWgpuColorAdjustmentMaterialFeature,
  setNodeColorAdjustments,
  SpriteKind,
  useRenderCache,
} from '@flighthq/sdk';
import { createFunctionalTarget, declareAntialiasingPolicy } from '@ft/render';

declareAntialiasingPolicy('no-aa');

// A full colour matrix (channel mixing, not a scale-and-bias tint) on a sprite inside a render-cache
// subtree. The matrix trades red and blue, so a red source must come out blue whether the sprite is
// drawn directly or baked into the cache and composited from it.
const REGION = 160;
const SQUARE_Y = 220;
// Rows produce R, G, B, A from (r, g, b, a, 1): red and blue trade places.
const SWAP_RED_BLUE = new Float32Array([0, 0, 1, 0, 0, 0, 1, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0, 1, 0]);

const target = await createFunctionalTarget({
  contextAttributes: { antialias: false },
  width: 800,
  height: 600,
  background: 0x000000ff,
  kinds: [SpriteKind],
  cache: true,
  expectedImageDescription:
    'On an opaque black 800x600 field, three flat, fully opaque BLUE 160x160 squares sit on one row, tops at ' +
    'y=220, left edges at x=60, 320 and 580, separated by 100-pixel black gaps. All three are the same pure ' +
    'blue - zero red, zero green, full blue - with no gradient. THE ROW IS THE POINT: the left square is ' +
    'drawn blue directly; the middle one is a RED source whose red-blue swapping colour matrix runs at draw ' +
    'time; the right one is the same red source with the same matrix, baked into a render cache and ' +
    'composited from it. A red middle or right square means that route dropped the matrix. Every other ' +
    'pixel is black.',
});
// This file runs only on the webgpu backend, so the harness state is a WgpuRenderState.
const state = target.state as WgpuRenderState;
registerWgpuColorAdjustmentMaterialFeature(state);

function makeSprite(color: string, x: number, swapped: boolean): Node2D {
  const element = document.createElement('canvas');
  element.width = REGION;
  element.height = REGION;
  const context = element.getContext('2d')!;
  context.fillStyle = color;
  context.fillRect(0, 0, REGION, REGION);
  const atlas = createTextureAtlas({
    texture: createTexture({
      dimension: '2d',
      source: createWebImageResourceFromCanvas(element),
    }),
  });
  addTextureAtlasRegion(atlas, 0, 0, REGION, REGION);
  const sprite = createSprite();
  sprite.data.texture = getTextureAtlasRegionTexture(atlas, 0);
  sprite.x = x;
  sprite.y = SQUARE_Y;
  if (swapped) setNodeColorAdjustments(sprite, [createColorMatrixAdjustment(SWAP_RED_BLUE)]);
  invalidateNodeLocalTransform(sprite);
  return sprite;
}

const root = createDisplayObject();
const cached = createDisplayObject();
addNodeChild(cached, makeSprite('rgb(255,0,0)', 580, true));
addNodeChild(root, cached);
addNodeChild(root, makeSprite('rgb(255,0,0)', 320, true));
addNodeChild(root, makeSprite('rgb(0,0,255)', 60, false));

const cache = createRenderCache();
const cacheState = createWgpuCacheState(state, state.deviceState, {
  ...state.registries,
  format: state.format,
  pixelRatio: state.pixelRatio,
  sceneGraphSyncPolicy: state.sceneGraphSyncPolicy,
});
refreshWgpuRenderCache(state, cacheState, cache, cached);
useRenderCache(state, cached, cache);

target.render(root);

// Each square's centre must equal the directly drawn blue reference, so a route that skipped the
// matrix (red) fails rather than any other colour passing.
export function assertRender(bitmap: Readonly<Bitmap>): void {
  const centre = (x: number): number => getBitmapPixelRgb(bitmap, x + REGION / 2, SQUARE_Y + REGION / 2);
  const reference = centre(60);
  const problems: string[] = [];
  if (reference !== 0x0000ff) problems.push(`reference 0x${reference.toString(16)}`);
  if (centre(320) !== reference) problems.push(`direct matrix 0x${centre(320).toString(16)}`);
  if (centre(580) !== reference) problems.push(`cached matrix 0x${centre(580).toString(16)}`);
  if (problems.length > 0) throw new Error(`[scene2d-cache-color-matrix] ${problems.join('; ')}`);
}
