import { createBitmap } from '@flighthq/bitmap/contract';
import { createRectangle } from '@flighthq/geometry/contract';
import type { Material } from '@flighthq/materials/contract';
import {
  getGlRenderStateRuntime,
  registerGlBitmapTextureResolver,
  registerGlQuadMaterialRenderer,
} from '@flighthq/render-gl/contract';
import type {
  GlColorAdjustmentMaterialFeature,
  GlQuadMaterialRenderer,
  GlRenderState,
} from '@flighthq/render-gl/contract';
import {
  getOrCreateRenderProxy2D,
  prepareScene2DRender,
  registerNodeRenderer,
  BatchFormat,
} from '@flighthq/render/contract';
import type { RenderProxy2D } from '@flighthq/render/contract';
import { createScale9Sprite } from '@flighthq/scene2d/contract';
import type { Scale9Sprite } from '@flighthq/scene2d/contract';
import { Scale9SpriteKind } from '@flighthq/scene2d/contract';
import { createTexture } from '@flighthq/texture/contract';

import { glScale9SpriteRenderer, drawGlScale9Sprite } from './glScale9Sprite.ts';
import { registerGlStandardMaterial } from './glStandardMaterial.ts';
import { createGlState } from './glTestHelper.ts';

const INSTANCE_FLOATS = 13;

function createTestScale9Sprite(width = 40, height = 30): Scale9Sprite {
  const texture = createTexture({ dimension: '2d', source: createBitmap(width, height) });
  return ((created) => {
    Object.assign(created.data, { texture });
    return created;
  })(createScale9Sprite(createRectangle(10, 5, 15, 10)));
}

function prepareScale9Sprite(state: GlRenderState, source: Scale9Sprite): RenderProxy2D {
  registerNodeRenderer(state, Scale9SpriteKind, glScale9SpriteRenderer);
  prepareScene2DRender(state, source);
  return getOrCreateRenderProxy2D(state, source);
}

describe('drawGlScale9Sprite', () => {
  it('emits all nine stretched quads with matching texture segments', () => {
    const { state } = createGlState();
    registerGlBitmapTextureResolver(state);
    registerGlStandardMaterial(state);
    const source = createTestScale9Sprite();
    source.x = 7;
    source.y = 11;
    source.scaleX = 2;
    source.scaleY = 3;

    drawGlScale9Sprite(state, prepareScale9Sprite(state, source));

    const runtime = getGlRenderStateRuntime(state);
    expect(runtime.quadBatchWriterCount).toBe(9);
    const expectedSegments = [
      [7, 11, 10, 5, 0, 0, 0.25, 1 / 6],
      [17, 11, 55, 5, 0.25, 0, 0.625, 1 / 6],
      [72, 11, 15, 5, 0.625, 0, 1, 1 / 6],
      [7, 16, 10, 70, 0, 1 / 6, 0.25, 0.5],
      [17, 16, 55, 70, 0.25, 1 / 6, 0.625, 0.5],
      [72, 16, 15, 70, 0.625, 1 / 6, 1, 0.5],
      [7, 86, 10, 15, 0, 0.5, 0.25, 1],
      [17, 86, 55, 15, 0.25, 0.5, 0.625, 1],
      [72, 86, 15, 15, 0.625, 0.5, 1, 1],
    ].map((segment) => segment.map(Math.fround));
    const actualSegments = Array.from({ length: 9 }, (_, index) => {
      const base = index * INSTANCE_FLOATS;
      expect(runtime.quadBatchWriterInstanceData[base + 12]).toBe(1);
      const d = runtime.quadBatchWriterInstanceData;
      return [
        d[base + 4],
        d[base + 5],
        d[base],
        d[base + 3],
        d[base + 6],
        d[base + 7],
        d[base + 6] + d[base + 8],
        d[base + 7] + d[base + 11],
      ];
    });
    for (let segment = 0; segment < expectedSegments.length; segment++) {
      for (let value = 0; value < expectedSegments[segment].length; value++) {
        expect(actualSegments[segment][value]).toBeCloseTo(expectedSegments[segment][value]);
      }
    }
  });

  it('records material and color data from index zero after a texture-change flush', () => {
    const { gl, state } = createGlState();
    registerGlBitmapTextureResolver(state);
    const material = { kind: 'flight.test.Scale9Material' } as Material;
    const packInstance = vi.fn();
    const materialRenderer: GlQuadMaterialRenderer = {
      bind: vi.fn(),
      instanceFloatCount: 1,
      packInstance,
    };
    registerGlQuadMaterialRenderer(state, material.kind, materialRenderer);
    const record = vi.fn();
    const colorAdjustmentFeature: GlColorAdjustmentMaterialFeature = {
      drawShapeMeshes: vi.fn(),
      drawTextureRenderTargetResult: vi.fn(),
      flush: vi.fn(() => false),
      fragmentShaderChunk: '',
      matrixFragmentShaderChunk: '',
      record,
    };
    const runtime = getGlRenderStateRuntime(state);
    runtime.registries.colorAdjustmentFeature = colorAdjustmentFeature;

    const first = createTestScale9Sprite();
    first.material = material;
    const firstProxy = prepareScale9Sprite(state, first);
    const second = createTestScale9Sprite();
    second.material = material;
    const secondProxy = prepareScale9Sprite(state, second);

    drawGlScale9Sprite(state, firstProxy);
    expect(runtime.quadBatchWriterCount).toBe(9);
    packInstance.mockClear();
    record.mockClear();

    drawGlScale9Sprite(state, secondProxy);

    expect(gl.drawElementsInstanced).toHaveBeenCalledOnce();
    expect(gl.drawElementsInstanced).toHaveBeenCalledWith(expect.anything(), 6, expect.anything(), 0, 9);
    expect(runtime.quadBatchWriterCount).toBe(9);
    expect(packInstance.mock.calls.map((call) => call[3])).toEqual([0, 1, 2, 3, 4, 5, 6, 7, 8]);
    expect(record.mock.calls.map((call) => call[2])).toEqual([0, 1, 2, 3, 4, 5, 6, 7, 8]);
  });
});

describe('glScale9SpriteRenderer', () => {
  it('declares the quad format, identity hooks, and dedicated submit function', () => {
    expect(glScale9SpriteRenderer.format).toBe(BatchFormat.Quad);
    expect(typeof glScale9SpriteRenderer.createData).toBe('function');
    expect(typeof glScale9SpriteRenderer.isDirty).toBe('function');
    expect(glScale9SpriteRenderer.submit).toBe(drawGlScale9Sprite);
  });
});
