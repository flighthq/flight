import {
  beginWgpuRenderPass,
  beginWgpuScreenRenderPassForTest,
  createWgpuTextureRenderTarget,
  endWgpuRenderPass,
  submitWgpuFrame,
} from '@flighthq/render-wgpu/contract';
import { getWgpuRenderStateRuntime } from '@flighthq/render-wgpu/contract';
import { createWgpuRenderStateForTest, installWgpuMock } from '@flighthq/render-wgpu/contract';

import { popWgpuClipRectangle, pushWgpuClipRectangle } from './wgpuClipRectangle.ts';

beforeAll(() => {
  installWgpuMock();
});

describe('popWgpuClipRectangle', () => {
  it('pops the scissor rect from the stack', async () => {
    const state = await createWgpuRenderStateForTest();
    beginWgpuScreenRenderPassForTest(state);
    const runtime = getWgpuRenderStateRuntime(state);

    pushWgpuClipRectangle(state, { x: 0, y: 0, width: 50, height: 50 }, { a: 1, b: 0, c: 0, d: 1, tx: 0, ty: 0 });
    popWgpuClipRectangle(state);

    expect(runtime.scissorStack.length).toBe(0);
    expect(runtime.currentScissorRect).toBeNull();
    submitWgpuFrame(state);
  });

  it('is safe to pop from empty stack', async () => {
    const state = await createWgpuRenderStateForTest();
    beginWgpuScreenRenderPassForTest(state);
    expect(() => popWgpuClipRectangle(state)).not.toThrow();
    submitWgpuFrame(state);
  });
});

describe('pushWgpuClipRectangle', () => {
  it('keeps its scissor on the enclosing pass across an inner pass', async () => {
    const state = await createWgpuRenderStateForTest();
    const outer = beginWgpuScreenRenderPassForTest(state);
    pushWgpuClipRectangle(state, { x: 10, y: 20, width: 30, height: 40 }, { a: 1, b: 0, c: 0, d: 1, tx: 0, ty: 0 });

    const inner = beginWgpuRenderPass(state, createWgpuTextureRenderTarget(state, 32, 32));
    endWgpuRenderPass(inner);

    expect(outer.physicalScissor).toEqual([10, 20, 30, 40]);
    popWgpuClipRectangle(state);
    endWgpuRenderPass(outer);
  });

  it('pushes a scissor rect onto the stack', async () => {
    const state = await createWgpuRenderStateForTest();
    beginWgpuScreenRenderPassForTest(state);
    const runtime = getWgpuRenderStateRuntime(state);

    pushWgpuClipRectangle(state, { x: 10, y: 10, width: 100, height: 100 }, { a: 1, b: 0, c: 0, d: 1, tx: 0, ty: 0 });

    expect(runtime.scissorStack.length).toBe(1);
    expect(runtime.currentScissorRect).not.toBeNull();
    submitWgpuFrame(state);
  });
});
