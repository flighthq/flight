import * as flightNode from '@flighthq/node/contract';
import { enableRenderRegistriesGuards, explainRenderRegistriesMisses, BatchFormat } from '@flighthq/render/contract';
import { RenderRegistryTable } from '@flighthq/render/contract';
import type { RenderProxy2D } from '@flighthq/render/contract';
import {
  appendShapeBeginFill,
  appendShapeBeginGradientFill,
  appendShapeEndFill,
  appendShapeRectangle,
  createShape,
} from '@flighthq/shape/contract';

import { glMeshShapeRenderer, drawGlMeshShape } from './glMeshShapeRenderer.ts';
import { registerGlShapeRasterizer } from './glShapeRasterizer.ts';
import { createGlState } from './glTestHelper.ts';

beforeEach(() => {
  vi.spyOn(flightNode, 'getNodeLocalBoundsRectangle').mockImplementation((() => ({
    x: 0,
    y: 0,
    width: 64,
    height: 48,
  })) as never);
  vi.spyOn(flightNode, 'getNodeLocalContentRevision').mockImplementation(
    ((source: { data?: { version?: number } } | null | undefined) => source?.data?.version ?? 0) as never,
  );
});

afterEach(() => vi.restoreAllMocks());

function makeShapeData() {
  return {
    surface: null,
    lastContentId: -1,
    allocH: 0,
    allocW: 0,
    lastPixelRatioX: 0,
    lastPixelRatioY: 0,
    maxTextureSize: 0,
    lastW: 0,
    lastH: 0,
    meshVersion: -1,
    meshes: null,
  };
}

function makeShapeNode(data: Record<string, unknown>, rendererData: unknown = makeShapeData()): RenderProxy2D {
  return {
    source: { data: { commands: [], version: 0, ...data } },
    rendererData,
    blendMode: 0,
    alpha: 1,
    material: null,
    materialData: null,
    transform2D: { a: 1, b: 0, c: 0, d: 1, tx: 0, ty: 0 },
  } as unknown as RenderProxy2D;
}

function solidShape() {
  const shape = createShape();
  appendShapeBeginFill(shape, 0x00cc00ff);
  appendShapeRectangle(shape, 8, 8, 32, 24);
  appendShapeEndFill(shape);
  return shape;
}

function gradientShape() {
  const shape = createShape();
  appendShapeBeginGradientFill(shape, 'linear', [0xff0000ff, 0x0000ffff], [1, 1], [0, 255], null);
  appendShapeRectangle(shape, 8, 8, 32, 24);
  appendShapeEndFill(shape);
  return shape;
}

describe('drawGlMeshShape', () => {
  it('draws a solid fill as a GPU mesh and reports that it drew', () => {
    const { state, gl } = createGlState();
    const drew = drawGlMeshShape(state, makeShapeNode({ commands: solidShape().data.commands, version: 1 }));
    expect(drew).toBe(true);
    expect(gl.drawElements).toHaveBeenCalled();
  });

  it('reports false for a fill with no tessellated form, which is the hybrid fall-through signal', () => {
    const { state } = createGlState();
    expect(drawGlMeshShape(state, makeShapeNode({ commands: gradientShape().data.commands, version: 1 }))).toBe(false);
  });

  it('reports false for an empty command list and for absent renderer data', () => {
    const { state } = createGlState();
    expect(drawGlMeshShape(state, makeShapeNode({ commands: [], version: 1 }))).toBe(false);
    expect(drawGlMeshShape(state, makeShapeNode({ commands: solidShape().data.commands, version: 1 }, null))).toBe(
      false,
    );
  });
});

describe('glMeshShapeRenderer', () => {
  it('declares BatchFormat.Quad and the shared shape data lifecycle', () => {
    expect(glMeshShapeRenderer.format).toBe(BatchFormat.Quad);
    expect(typeof glMeshShapeRenderer.createData).toBe('function');
    expect(typeof glMeshShapeRenderer.destroyData).toBe('function');
  });

  it('reports no miss for a shape with nothing to draw', () => {
    const { state } = createGlState();
    enableRenderRegistriesGuards(state, null);
    const regionless = createShape();
    appendShapeBeginFill(regionless, 0x00cc00ff);
    appendShapeEndFill(regionless);
    glMeshShapeRenderer.submit!(state, makeShapeNode({ commands: [], version: 1 }));
    glMeshShapeRenderer.submit!(state, makeShapeNode({ commands: regionless.data.commands, version: 1 }));
    expect(explainRenderRegistriesMisses(state).misses).toEqual([]);
  });

  it('never rasterizes, even with a rasterizer registered and a fill that cannot tessellate', () => {
    // The whole point of pinning this strategy: a registered rasterizer is not consulted, so an app can
    // choose the GPU path and know the canvas replay is dead weight it did not ship.
    const { state } = createGlState();
    const rasterizer = vi.fn();
    registerGlShapeRasterizer(state, rasterizer);
    glMeshShapeRenderer.submit!(state, makeShapeNode({ commands: gradientShape().data.commands, version: 1 }));
    expect(rasterizer).not.toHaveBeenCalled();
  });

  it('reports a ShapeRasterizer miss rather than silently dropping an untessellatable fill', () => {
    const { state } = createGlState();
    enableRenderRegistriesGuards(state, null);
    glMeshShapeRenderer.submit!(state, makeShapeNode({ commands: gradientShape().data.commands, version: 1 }));
    expect(explainRenderRegistriesMisses(state).misses).toContainEqual({
      kind: 'Shape',
      registry: RenderRegistryTable.ShapeRasterizer,
    });
  });
});
