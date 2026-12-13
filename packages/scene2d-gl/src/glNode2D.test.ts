import { createBitmap } from '@flighthq/bitmap/contract';
import { createMatrix } from '@flighthq/geometry/contract';
import { addNodeChild } from '@flighthq/node/contract';
import {
  beginGlRenderPass,
  createGlRenderState,
  createGlScreenRenderTarget,
  endGlRenderPass,
  registerGlBitmapTextureResolver,
  registerGlCustomNodeRenderer,
} from '@flighthq/render-gl/contract';
import type { GlRenderPass, GlRenderState, GlRenderTarget } from '@flighthq/render-gl/contract';
import { getOrCreateRenderProxy2D, prepareScene2DRender, registerNodeRenderer } from '@flighthq/render/contract';
import { createDisplayObject, createSprite, DisplayObjectKind, SpriteKind } from '@flighthq/scene2d/contract';
import { createTexture } from '@flighthq/texture/contract';

import { glScene2DRenderer, drawGlScene2D, renderGlScene2D } from './glNode2D.ts';
import * as glQuadBatchWriter from './glQuadBatchWriter.ts';
import { glSpriteRenderer } from './glSprite.ts';
import { registerGlStandardMaterial } from './glStandardMaterial.ts';
import { createGlState } from './glTestHelper.ts';

function makeState(): GlRenderState {
  const canvas = document.createElement('canvas');
  canvas.width = 200;
  canvas.height = 100;
  return createGlRenderState(canvas.getContext('webgl2')!);
}

function mockPass(state: GlRenderState): GlRenderPass {
  return { gl: state.gl, state, target: {} as GlRenderTarget } as GlRenderPass;
}

function makeRenderer() {
  return {
    createData: () => null,
    submit: vi.fn(),
  } as any;
}

describe('drawGlScene2D', () => {
  it('does not draw plain display object geometry', () => {
    const state = makeState();
    expect(() => drawGlScene2D(state, {} as any)).not.toThrow();
  });
});

describe('glScene2DRenderer', () => {
  it('has draw, and createData functions', () => {
    expect(glScene2DRenderer.createData({} as any, {} as any)).toBeNull();
    expect(glScene2DRenderer.submit).toBe(drawGlScene2D);
  });
});

describe('renderGlScene2D', () => {
  it('draws a custom kind between two ordinary sprite batches in the same pass', () => {
    const { state, gl } = createGlState();
    registerGlBitmapTextureResolver(state);
    registerGlStandardMaterial(state);
    registerNodeRenderer(state, SpriteKind, glSpriteRenderer);
    const root = createDisplayObject();
    const custom = createDisplayObject();
    custom.kind = 'flight.test.CustomGlDraw';
    const texture = createTexture({ dimension: '2d', source: createBitmap(8, 8, 0xffffffff) });
    const first = createSprite();
    const last = createSprite();
    Object.assign(first.data, { texture });
    Object.assign(last.data, { texture });
    addNodeChild(root, first);
    addNodeChild(root, custom);
    addNodeChild(root, last);

    const drawSprite = vi.spyOn(gl, 'drawElementsInstanced');
    const drawCustom = vi.fn((context: typeof gl) => {
      expect(drawSprite).toHaveBeenCalledTimes(1);
      context.clear(context.COLOR_BUFFER_BIT);
      context.useProgram(null);
    });
    registerGlCustomNodeRenderer(state, custom.kind, drawCustom);
    prepareScene2DRender(state, root);
    const pass = beginGlRenderPass(state, createGlScreenRenderTarget(gl));
    renderGlScene2D(pass, root);
    endGlRenderPass(pass);

    expect(drawCustom).toHaveBeenCalledTimes(1);
    expect(drawSprite).toHaveBeenCalledTimes(2);
  });

  it('establishes its own cull, depth, and blend state rather than inheriting it from a previous 3D pass', () => {
    const state = makeState();
    const gl = state.gl;
    const enabled = new Set<number>([gl.CULL_FACE, gl.DEPTH_TEST]);
    (gl.isEnabled as ReturnType<typeof vi.fn>).mockImplementation((cap: number) => enabled.has(cap));
    (gl.enable as ReturnType<typeof vi.fn>).mockImplementation((cap: number) => enabled.add(cap));
    (gl.disable as ReturnType<typeof vi.fn>).mockImplementation((cap: number) => enabled.delete(cap));

    renderGlScene2D(mockPass(state), createDisplayObject());

    expect(enabled.has(gl.CULL_FACE)).toBe(false);
    expect(enabled.has(gl.DEPTH_TEST)).toBe(false);
    expect(enabled.has(gl.BLEND)).toBe(true);
  });

  it('does not throw for an empty display object', () => {
    const state = makeState();
    const obj = createDisplayObject();
    prepareScene2DRender(state, obj);
    expect(() => renderGlScene2D(mockPass(state), obj)).not.toThrow();
  });

  it('calls renderer.submit for a visible object with a renderer', () => {
    const state = makeState();
    const renderer = makeRenderer();
    registerNodeRenderer(state, DisplayObjectKind, renderer);
    const obj = createDisplayObject();
    const data = getOrCreateRenderProxy2D(state, obj);
    prepareScene2DRender(state, obj);

    renderGlScene2D(mockPass(state), obj);

    expect(renderer.submit).toHaveBeenCalledWith(state, data);
  });

  it('restores draw state and finalizes clips when renderer.submit throws', () => {
    const state = makeState();
    const renderer = makeRenderer();
    renderer.submit.mockImplementation(() => {
      throw new Error('draw failed');
    });
    registerNodeRenderer(state, DisplayObjectKind, renderer);
    const obj = createDisplayObject();
    prepareScene2DRender(state, obj);
    const data = getOrCreateRenderProxy2D(state, obj);
    const originalTransform = data.transform2D;
    const clipHooks = {
      finalize: vi.fn(),
      popClip: vi.fn(),
      pushClip: vi.fn(),
    };
    state.displayObjectClipHooks = clipHooks;
    const flush = vi.spyOn(glQuadBatchWriter, 'flushGlQuadBatchWriter').mockImplementation(() => {});

    expect(() => renderGlScene2D(mockPass(state), obj, createMatrix(2, 0, 0, 2, 10, 20))).toThrow('draw failed');

    expect(data.transform2D).toBe(originalTransform);
    expect(flush).toHaveBeenCalledWith(state);
    expect(clipHooks.finalize).toHaveBeenCalledWith(state);
  });

  it('skips objects with zero alpha', () => {
    const state = makeState();
    const renderer = makeRenderer();
    registerNodeRenderer(state, DisplayObjectKind, renderer);
    const obj = createDisplayObject();
    obj.alpha = 0;
    prepareScene2DRender(state, obj);

    renderGlScene2D(mockPass(state), obj);

    expect(renderer.submit).not.toHaveBeenCalled();
  });

  it('traverses children and draws visible ones', () => {
    const state = makeState();
    const renderer = makeRenderer();
    registerNodeRenderer(state, DisplayObjectKind, renderer);
    const parent = createDisplayObject();
    const child = createDisplayObject();
    addNodeChild(parent, child);
    prepareScene2DRender(state, parent);

    renderGlScene2D(mockPass(state), parent);

    expect(renderer.submit).toHaveBeenCalledTimes(2);
  });
});
