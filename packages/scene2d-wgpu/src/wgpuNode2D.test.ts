import { EntityRuntimeKey } from '@flighthq/entity/contract';
import { createMatrix } from '@flighthq/geometry/contract';
import { addNodeChild } from '@flighthq/node/contract';
import type { WgpuDevice, WgpuRenderState } from '@flighthq/render-wgpu/contract';
import {
  beginWgpuScreenRenderPassForTest,
  submitWgpuFrame,
  createWgpuDeviceState,
  createWgpuRenderStateRuntime,
  endWgpuRenderPass,
  getWgpuRenderStateRuntime,
  registerWgpuCustomNodeRenderer,
  registerWgpuRenderTextureResolver,
  renderIntoWgpuRenderTexture,
} from '@flighthq/render-wgpu/contract';
import { createWgpuRenderStateForTest, installWgpuMock } from '@flighthq/render-wgpu/contract';
import {
  getOrCreateRenderProxy2D,
  getRenderStateRuntime,
  prepareScene2DRender,
  registerNodeRenderer,
} from '@flighthq/render/contract';
import { createDisplayObject, createSprite, DisplayObjectKind, SpriteKind } from '@flighthq/scene2d/contract';
import { createRenderTexture } from '@flighthq/texture/contract';
import { describe, expect, it } from 'vitest';

import { wgpuScene2DRenderer, drawWgpuScene2D, renderWgpuScene2D } from './wgpuNode2D.ts';
import * as wgpuQuadBatchWriter from './wgpuQuadBatchWriter.ts';
import { wgpuSpriteRenderer } from './wgpuSprite.ts';
import { registerWgpuStandardMaterial } from './wgpuStandardMaterial.ts';

beforeAll(() => {
  installWgpuMock();
});

describe('drawWgpuScene2D', () => {
  it('is a no-op (plain display objects have no geometry)', async () => {
    const state = await createWgpuRenderStateForTest();
    beginWgpuScreenRenderPassForTest(state);
    const renderProxy = { source: createDisplayObject() } as never;
    expect(() => drawWgpuScene2D(state, renderProxy)).not.toThrow();
    submitWgpuFrame(state);
  });
});

describe('renderWgpuScene2D', () => {
  it('draws a custom kind between two ordinary sprite batches in the same encoder', async () => {
    const state = await createWgpuRenderStateForTest();
    registerWgpuRenderTextureResolver(state);
    registerWgpuStandardMaterial(state);
    registerNodeRenderer(state, SpriteKind, wgpuSpriteRenderer);
    const root = createDisplayObject();
    const custom = createDisplayObject();
    custom.kind = 'flight.test.CustomWgpuDraw';
    const texture = createRenderTexture({ height: 8, width: 8 });
    renderIntoWgpuRenderTexture(state, texture, () => {}, { color: [1, 1, 1, 1] });
    const first = createSprite();
    const last = createSprite();
    Object.assign(first.data, { texture });
    Object.assign(last.data, { texture });
    addNodeChild(root, first);
    addNodeChild(root, custom);
    addNodeChild(root, last);

    registerWgpuCustomNodeRenderer(state, custom.kind, (encoder) => encoder.draw(3, 1, 0, 0));
    prepareScene2DRender(state, root);
    const pass = beginWgpuScreenRenderPassForTest(state);
    const draw = vi.spyOn(getWgpuRenderStateRuntime(state).renderPass!, 'draw');
    renderWgpuScene2D(pass, root);
    endWgpuRenderPass(pass);

    expect(draw.mock.calls).toEqual([
      [6, 1, 0, 0],
      [3, 1, 0, 0],
      [6, 1, 0, 0],
    ]);
  });

  it('restores draw state and finalizes clips when renderer.submit throws', async () => {
    const state = await createWgpuRenderStateForTest();
    const renderer = {
      createData: () => null,
      submit: vi.fn(() => {
        throw new Error('draw failed');
      }),
    };
    registerNodeRenderer(state, DisplayObjectKind, renderer);
    const obj = createDisplayObject();
    prepareScene2DRender(state, obj);
    const data = getOrCreateRenderProxy2D(state, obj);
    const originalTransform = data.transform2D;
    const clipHooks = { finalize: vi.fn(), popClip: vi.fn(), pushClip: vi.fn() };
    state.displayObjectClipHooks = clipHooks;
    const pass = beginWgpuScreenRenderPassForTest(state);
    const flush = vi.spyOn(wgpuQuadBatchWriter, 'flushWgpuQuadBatchWriter');

    expect(() => renderWgpuScene2D(pass, obj, createMatrix(2, 0, 0, 2, 10, 20))).toThrow('draw failed');

    expect(data.transform2D).toBe(originalTransform);
    expect(flush).toHaveBeenCalledWith(state);
    expect(clipHooks.finalize).toHaveBeenCalledWith(state);
    flush.mockRestore();
    submitWgpuFrame(state);
  });

  it('traverses a display object without error', async () => {
    const state = await createWgpuRenderStateForTest();
    const pass = beginWgpuScreenRenderPassForTest(state);
    const root = createDisplayObject();
    expect(() => renderWgpuScene2D(pass, root)).not.toThrow();
    submitWgpuFrame(state);
  });
});

describe('wgpuScene2DRenderer', () => {
  it('registers wgpuScene2DRenderer under DisplayObjectKind', () => {
    const state = createRegistrationTestState();
    registerNodeRenderer(state, DisplayObjectKind, wgpuScene2DRenderer);
    expect(getRenderStateRuntime(state).registries.nodeRenderers.get(DisplayObjectKind)).toBe(wgpuScene2DRenderer);
  });

  it('has createData and draw functions', () => {
    expect(typeof wgpuScene2DRenderer.createData).toBe('function');
    expect(typeof wgpuScene2DRenderer.submit).toBe('function');
  });
});

function createRegistrationTestState(): WgpuRenderState {
  const state = {} as WgpuRenderState;
  state[EntityRuntimeKey] = createWgpuRenderStateRuntime(createWgpuDeviceState({} as WgpuDevice));
  return state;
}
