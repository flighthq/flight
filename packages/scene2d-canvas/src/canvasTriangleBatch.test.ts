import {
  createImageResource,
  registerTestImageDimensionResolver,
  unregisterTestImageDimensionResolver,
} from '@flighthq/image/contract';
import { createCustomShaderMaterial } from '@flighthq/materials/contract';
import { getOrCreateRenderProxy2D } from '@flighthq/render/contract';
import { createTexture } from '@flighthq/texture/contract';
import {
  createTriangleBatch,
  resizeTriangleBatch,
  setTriangleBatchColorRange,
  setTriangleBatchIndexRange,
  setTriangleBatchPositionRange,
  setTriangleBatchUvRange,
} from '@flighthq/trianglebatch/contract';
import type { TriangleBatch } from '@flighthq/trianglebatch/contract';

import { registerCanvasImageTextureResolver } from './canvasImageTextureResolver.ts';
import { getCanvasRenderStateTextureResolvers } from './canvasTestSupport.ts';
import { createCanvasRenderState } from './canvasTestSupport.ts';
import { canvasTriangleBatchRenderer, drawCanvasTriangleBatch } from './canvasTriangleBatch.ts';

beforeEach(() => {
  registerTestImageDimensionResolver();
});

afterEach(() => {
  unregisterTestImageDimensionResolver();
});

function makeState() {
  const state = createCanvasRenderState(document.createElement('canvas'));
  registerCanvasImageTextureResolver(getCanvasRenderStateTextureResolvers(state));
  return state;
}

// Two triangles over (0,0)-(10,10): the first clockwise in y-down space (positive area), the second
// counter-clockwise (negative area).
function square(): TriangleBatch {
  const batch = createTriangleBatch();
  resizeTriangleBatch(batch, 4, 6);
  setTriangleBatchPositionRange(batch, 0, [0, 0, 10, 0, 10, 10, 0, 10]);
  setTriangleBatchIndexRange(batch, 0, [0, 1, 2, 0, 3, 2]);
  return batch;
}

describe('canvasTriangleBatchRenderer', () => {
  it('submits through drawCanvasTriangleBatch and keeps no per-node data', () => {
    expect(canvasTriangleBatchRenderer.submit).toBe(drawCanvasTriangleBatch);
    expect(canvasTriangleBatchRenderer.createData({} as never, square())).toBeNull();
  });
});

describe('drawCanvasTriangleBatch', () => {
  it('fills each untextured triangle with its average vertex color in index order', () => {
    const state = makeState();
    const batch = square();
    setTriangleBatchColorRange(batch, 0, [0xff0000ff, 0xff0000ff, 0xff0000ff, 0x0000ff80]);
    const styles: string[] = [];
    const fill = vi.spyOn(state.context, 'fill').mockImplementation(() => {
      styles.push(String(state.context.fillStyle));
    });
    drawCanvasTriangleBatch(state, getOrCreateRenderProxy2D(state, batch));
    expect(fill).toHaveBeenCalledTimes(2);
    expect(styles[0]).toBe('#f00');
    expect(styles[1]).not.toBe('#f00');
  });

  it('draws a batch carrying a CustomShaderMaterial with its standard fill, as Canvas runs no shader', () => {
    const state = makeState();
    const batch = square();
    batch.material = createCustomShaderMaterial({ shaderKey: 'k' });
    const fill = vi.spyOn(state.context, 'fill');
    const renderProxy = getOrCreateRenderProxy2D(state, batch);
    renderProxy.material = batch.material;
    drawCanvasTriangleBatch(state, renderProxy);
    expect(fill).toHaveBeenCalledTimes(2);
  });

  it('culls by local winding and skips out-of-range and zero-area triangles', () => {
    const state = makeState();
    const batch = square();
    batch.data.culling = 'positive';
    const fill = vi.spyOn(state.context, 'fill');
    drawCanvasTriangleBatch(state, getOrCreateRenderProxy2D(state, batch));
    expect(fill).toHaveBeenCalledTimes(1);
    fill.mockClear();
    const degenerate = createTriangleBatch();
    resizeTriangleBatch(degenerate, 3, 6);
    setTriangleBatchPositionRange(degenerate, 0, [0, 0, 5, 5, 10, 10]);
    setTriangleBatchIndexRange(degenerate, 0, [0, 1, 2, 0, 1, 7]);
    drawCanvasTriangleBatch(state, getOrCreateRenderProxy2D(state, degenerate));
    expect(fill).not.toHaveBeenCalled();
  });

  it('clips each textured triangle and maps its uv corners onto it', () => {
    const state = makeState();
    const image = createImageResource(document.createElement('img'));
    image.width = 20;
    image.height = 20;
    const batch = square();
    batch.data.texture = createTexture({ dimension: '2d', source: image });
    setTriangleBatchUvRange(batch, 0, [0, 0, 0, 1, 0, 0, 1, 1, 0, 0, 1, 0]);
    const clip = vi.spyOn(state.context, 'clip');
    const transform = vi.spyOn(state.context, 'transform');
    const draw = vi.spyOn(state.context, 'drawImage');
    drawCanvasTriangleBatch(state, getOrCreateRenderProxy2D(state, batch));
    expect(clip).toHaveBeenCalledTimes(2);
    expect(draw).toHaveBeenCalledTimes(2);
    // A 20px view mapped onto a 10px square is a half scale with no offset.
    expect(transform.mock.calls[0]).toEqual([0.5, 0, 0, 0.5, 0, 0]);
  });

  it('draws nothing when the texture cannot be resolved', () => {
    const state = createCanvasRenderState(document.createElement('canvas'));
    const batch = square();
    batch.data.texture = createTexture();
    const fill = vi.spyOn(state.context, 'fill');
    const draw = vi.spyOn(state.context, 'drawImage');
    drawCanvasTriangleBatch(state, getOrCreateRenderProxy2D(state, batch));
    expect(fill).not.toHaveBeenCalled();
    expect(draw).not.toHaveBeenCalled();
  });
});
