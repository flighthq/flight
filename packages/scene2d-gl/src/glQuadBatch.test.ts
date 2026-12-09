import { CustomShaderMaterialKind, createCustomShaderMaterial } from '@flighthq/materials/contract';
import { getGlRenderStateRuntime } from '@flighthq/render-gl/contract';
import {
  RenderRegistryTable,
  enableRenderRegistriesGuards,
  explainRenderRegistriesMisses,
} from '@flighthq/render/contract';
import type { RenderProxy2D } from '@flighthq/render/contract';
import { TextureAtlasRotation } from '@flighthq/textureatlas/contract';

import { glQuadBatchRenderer } from './glQuadBatch.ts';
import { flushGlQuadBatchWriter } from './glQuadBatchWriter.ts';
import { registerGlStandardMaterial } from './glStandardMaterial.ts';
import { createGlState } from './glTestHelper.ts';

function makeAtlas() {
  const img = document.createElement('img');
  const image = createImageResource(img);
  image.width = 64;
  image.height = 64;
  return {
    regions: [{ rotation: TextureAtlasRotation.None, x: 0, y: 0, width: 32, height: 32 }],
    texture: createTexture({ dimension: '2d', source: image }),
  };
}

function createAtlasGlState() {
  const result = createGlState();
  registerGlImageTextureResolver(result.state);
  return result;
}

function makeQuadBatchNode(data: Record<string, unknown> = {}): RenderProxy2D {
  return {
    source: {
      data: {
        atlas: makeAtlas(),
        instanceCount: 1,
        ids: new Int32Array([0]),
        transforms: new Float32Array([0, 0]),
        transformType: 'vector2',
        ...data,
      },
    },
    blendMode: 0,
    alpha: 1,
    material: null,
    materialData: null,
    renderer: null,
    traverseChildren: false,
    transform2D: { a: 1, b: 0, c: 0, d: 1, tx: 0, ty: 0 },
  } as unknown as RenderProxy2D;
}

describe('glQuadBatchRenderer', () => {
  it('has a createData function', () => {
    expect(typeof glQuadBatchRenderer.createData).toBe('function');
  });

  it('has a submit function', () => {
    expect(typeof glQuadBatchRenderer.submit).toBe('function');
  });
});

describe('glQuadBatchRenderer.submit', () => {
  it('returns early without drawing when atlas is null', () => {
    const { state, gl } = createAtlasGlState();
    registerGlStandardMaterial(state);
    glQuadBatchRenderer.submit(state, makeQuadBatchNode({ atlas: null }));
    flushGlQuadBatchWriter(state as any);
    expect(gl.drawElementsInstanced).not.toHaveBeenCalled();
  });

  it('returns early without drawing when atlas.texture is null', () => {
    const { state, gl } = createAtlasGlState();
    registerGlStandardMaterial(state);
    glQuadBatchRenderer.submit(state, makeQuadBatchNode({ atlas: { regions: [], texture: null } }));
    flushGlQuadBatchWriter(state as any);
    expect(gl.drawElementsInstanced).not.toHaveBeenCalled();
  });

  it('returns early without drawing when atlas Texture is unbound', () => {
    const { state, gl } = createAtlasGlState();
    registerGlStandardMaterial(state);
    glQuadBatchRenderer.submit(state, makeQuadBatchNode({ atlas: { regions: [], texture: createTexture() } }));
    flushGlQuadBatchWriter(state as any);
    expect(gl.drawElementsInstanced).not.toHaveBeenCalled();
  });

  it('returns early without drawing when instanceCount is 0', () => {
    const { state, gl } = createAtlasGlState();
    registerGlStandardMaterial(state);
    glQuadBatchRenderer.submit(state, makeQuadBatchNode({ instanceCount: 0 }));
    flushGlQuadBatchWriter(state as any);
    expect(gl.drawElementsInstanced).not.toHaveBeenCalled();
  });

  it('draws nothing for a CustomShaderMaterial, with no standard stand-in, and reports the miss', () => {
    const { state, gl } = createAtlasGlState();
    registerGlStandardMaterial(state);
    enableRenderRegistriesGuards(state, null);
    const material = createCustomShaderMaterial({ shaderKey: 'k' });
    glQuadBatchRenderer.submit(state, { ...makeQuadBatchNode(), material } as RenderProxy2D);
    flushGlQuadBatchWriter(state as any);
    expect(gl.drawElementsInstanced).not.toHaveBeenCalled();
    expect(explainRenderRegistriesMisses(state).misses).toEqual([
      { kind: CustomShaderMaterialKind, registry: RenderRegistryTable.MaterialRenderer },
    ]);
  });

  it('draws all valid instances in a single instanced call with vector2 transform type', () => {
    const { state, gl } = createAtlasGlState();
    registerGlStandardMaterial(state);
    glQuadBatchRenderer.submit(
      state,
      makeQuadBatchNode({
        instanceCount: 2,
        ids: new Int32Array([0, 0]),
        transforms: new Float32Array([0, 0, 10, 20]),
        transformType: 'vector2',
      }),
    );
    flushGlQuadBatchWriter(state as any);
    expect(gl.drawElementsInstanced).toHaveBeenCalledTimes(1);
    expect(gl.drawElementsInstanced).toHaveBeenCalledWith(expect.anything(), 6, expect.anything(), 0, 2);
  });

  it('packs a rotated region with upright geometry and affine UV axes', () => {
    const { state } = createAtlasGlState();
    registerGlStandardMaterial(state);
    const atlas = makeAtlas();
    atlas.regions[0].width = 20;
    atlas.regions[0].height = 40;
    atlas.regions[0].rotation = TextureAtlasRotation.Clockwise90;

    glQuadBatchRenderer.submit(state, makeQuadBatchNode({ atlas }));

    const data = getGlRenderStateRuntime(state).quadBatchWriterInstanceData;
    expect(data[0]).toBeCloseTo(40);
    expect(data[3]).toBeCloseTo(20);
    expect(data[6]).toBeCloseTo(20 / 64);
    expect(data[7]).toBeCloseTo(0);
    expect(data[8]).toBeCloseTo(0);
    expect(data[9]).toBeCloseTo(40 / 64);
    expect(data[10]).toBeCloseTo(-20 / 64);
    expect(data[11]).toBeCloseTo(0);
  });

  it('packs libGDX counterclockwise regions with the opposite affine UV axes', () => {
    const { state } = createAtlasGlState();
    registerGlStandardMaterial(state);
    const atlas = makeAtlas();
    atlas.regions[0].width = 20;
    atlas.regions[0].height = 40;
    atlas.regions[0].rotation = TextureAtlasRotation.Counterclockwise90;

    glQuadBatchRenderer.submit(state, makeQuadBatchNode({ atlas }));

    const data = getGlRenderStateRuntime(state).quadBatchWriterInstanceData;
    expect(data[6]).toBeCloseTo(0);
    expect(data[7]).toBeCloseTo(40 / 64);
    expect(data[9]).toBeCloseTo(-40 / 64);
    expect(data[10]).toBeCloseTo(20 / 64);
  });

  it('excludes out-of-range ids from the instanced draw count', () => {
    const { state, gl } = createAtlasGlState();
    registerGlStandardMaterial(state);
    glQuadBatchRenderer.submit(
      state,
      makeQuadBatchNode({
        instanceCount: 3,
        ids: new Int32Array([0, 99, 0]),
        transforms: new Float32Array([0, 0, 0, 0, 0, 0]),
        transformType: 'vector2',
      }),
    );
    flushGlQuadBatchWriter(state as any);
    expect(gl.drawElementsInstanced).toHaveBeenCalledTimes(1);
    expect(gl.drawElementsInstanced).toHaveBeenCalledWith(expect.anything(), 6, expect.anything(), 0, 2);
  });

  it('draws all valid instances in a single instanced call with full matrix transform type', () => {
    const { state, gl } = createAtlasGlState();
    registerGlStandardMaterial(state);
    const transforms = new Float32Array([1, 0, 0, 1, 0, 0]);
    glQuadBatchRenderer.submit(
      state,
      makeQuadBatchNode({
        instanceCount: 1,
        ids: new Int32Array([0]),
        transforms,
        transformType: 'matrix',
      }),
    );
    flushGlQuadBatchWriter(state as any);
    expect(gl.drawElementsInstanced).toHaveBeenCalledTimes(1);
    expect(gl.drawElementsInstanced).toHaveBeenCalledWith(expect.anything(), 6, expect.anything(), 0, 1);
  });
});
import {
  createImageResource,
  registerTestImageDimensionResolver,
  unregisterTestImageDimensionResolver,
} from '@flighthq/image/contract';
import { registerGlImageTextureResolver } from '@flighthq/render-gl/contract';
import { createTexture } from '@flighthq/texture/contract';

// A test that wraps a host handle supplies the host: the resource measures through the registered
// resolver, and clearing after each test keeps this file from covering for another's missing one.
beforeEach(() => {
  registerTestImageDimensionResolver();
});

afterEach(() => {
  unregisterTestImageDimensionResolver();
});
