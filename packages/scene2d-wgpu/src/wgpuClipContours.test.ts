import { createClipRegionFromContours } from '@flighthq/clip/contract';
import { createMatrix, setRectangle } from '@flighthq/geometry/contract';
import { getNodeLocalBoundsRectangle } from '@flighthq/node/contract';
import {
  WgpuBufferUsage,
  beginWgpuScreenRenderPassForTest,
  createWgpuRenderStateForTest,
  getWgpuRenderStateRuntime,
  installWgpuMock,
} from '@flighthq/render-wgpu/contract';
import type { WgpuRenderPassEncoder, WgpuRenderState } from '@flighthq/render-wgpu/contract';
import { createRenderCache, getRenderProxy2D } from '@flighthq/render/contract';
import { createDisplayObject, setNode2DClip } from '@flighthq/scene2d/contract';

import { createWgpuCacheState, refreshWgpuRenderCache } from './wgpuCache.ts';
import { enableWgpuClipSupport } from './wgpuClip.ts';
import { popWgpuClipContours, pushWgpuClipContours } from './wgpuClipContours.ts';

beforeAll(() => {
  installWgpuMock();
});

const SQUARE = [[0, 0, 50, 0, 50, 50, 0, 50]];

function makePassSpy(): WgpuRenderPassEncoder {
  return {
    setPipeline: vi.fn(),
    setBindGroup: vi.fn(),
    setVertexBuffer: vi.fn(),
    setStencilReference: vi.fn(),
    draw: vi.fn(),
  } as unknown as WgpuRenderPassEncoder;
}

// A real screen pass, with its encoder swapped for a spy: the draw path reads the pass viewport for its
// projection, so a state with only a fake encoder attached has no coordinate space to draw into.
async function makeState(): Promise<WgpuRenderState> {
  const state = await createWgpuRenderStateForTest();
  beginWgpuScreenRenderPassForTest(state);
  getWgpuRenderStateRuntime(state).renderPass = makePassSpy();
  return state;
}

describe('popWgpuClipContours', () => {
  it('decrements the stencil depth and pops the contour stack', async () => {
    const state = await makeState();
    const runtime = getWgpuRenderStateRuntime(state);
    pushWgpuClipContours(state, SQUARE, 'nonZero', createMatrix());
    expect(runtime.currentMaskDepth).toBe(1);
    expect(runtime.clipContourStack.length).toBe(1);

    popWgpuClipContours(state);

    expect(runtime.currentMaskDepth).toBe(0);
    expect(runtime.clipContourStack.length).toBe(0);
  });

  it('redraws the stored geometry with the erase pipeline to undo its stencil region', async () => {
    const state = await makeState();
    pushWgpuClipContours(state, SQUARE, 'nonZero', createMatrix());
    const pass = getWgpuRenderStateRuntime(state).renderPass as unknown as {
      setStencilReference: ReturnType<typeof vi.fn>;
      draw: ReturnType<typeof vi.fn>;
    };
    pass.setStencilReference.mockClear();
    pass.draw.mockClear();

    popWgpuClipContours(state);

    // Erase decrements the region stamped at depth 1, so the reference is the removed depth (1).
    expect(pass.setStencilReference).toHaveBeenCalledWith(1);
    expect(pass.draw).toHaveBeenCalled();
  });
});

describe('pushWgpuClipContours', () => {
  it('projects a contour into its cache target and restores the source transform', async () => {
    const owner = await createWgpuRenderStateForTest();
    const state = createWgpuCacheState(owner, owner.deviceState);
    enableWgpuClipSupport(state);
    const upload = vi.spyOn(state.device.queue, 'writeBuffer');
    const source = createDisplayObject();
    source.x = 150;
    source.y = 80;
    source.scaleX = 2;
    source.scaleY = 2;
    setRectangle(getNodeLocalBoundsRectangle(source), -10, -6, 50, 50);
    setNode2DClip(source, createClipRegionFromContours(SQUARE, 'nonZero'));
    const cache = createRenderCache();

    expect(refreshWgpuRenderCache(owner, state, cache, source, { padding: 7 })).toBe(true);

    const uniform = upload.mock.calls
      .filter(([buffer]) => (buffer.usage & WgpuBufferUsage.UNIFORM) !== 0)
      .map(([, , data]) => data)
      .find((data): data is Float32Array => data instanceof Float32Array && data.length === 12);
    expect(uniform?.[0]).toBeCloseTo(2 / 64);
    expect(uniform?.[5]).toBeCloseTo(2 / 64);
    expect(uniform?.[8]).toBeCloseTo((2 * 17) / 64 - 1);
    expect(uniform?.[9]).toBeCloseTo(1 - (2 * 51) / 64);
    expect(cache.transform).toMatchObject({ tx: -17, ty: -13 });
    expect(getRenderProxy2D(state, source)?.transform2D).toMatchObject({ a: 2, d: 2, tx: 150, ty: 80 });
  });

  it('increments the stencil depth and records the clip on the stack', async () => {
    const state = await makeState();
    const runtime = getWgpuRenderStateRuntime(state);

    pushWgpuClipContours(state, SQUARE, 'nonZero', createMatrix());

    expect(runtime.currentMaskDepth).toBe(1);
    expect(runtime.clipContourStack.length).toBe(1);
    expect(runtime.clipContourStack[0].vertexCount).toBe(6);
  });

  it('uploads triangles that exclude a concave notch', async () => {
    const state = await makeState();
    const upload = vi.spyOn(state.device.queue, 'writeBuffer');
    const contour = [0, 0, 6, 0, 6, 6, 4, 6, 4, 2, 2, 2, 2, 6, 0, 6];

    pushWgpuClipContours(state, [contour], 'nonZero', createMatrix());

    const entry = getWgpuRenderStateRuntime(state).clipContourStack[0];
    const triangles = upload.mock.calls.find(([buffer]) => buffer === entry.vertexBuffer)?.[2] as Float32Array;
    let twiceArea = 0;
    for (let i = 0; i < triangles.length; i += 6) {
      const [ax, ay, bx, by, cx, cy] = triangles.subarray(i, i + 6);
      const area = (bx - ax) * (cy - ay) - (by - ay) * (cx - ax);
      expect(area).toBeGreaterThan(0);
      twiceArea += area;
    }
    expect(entry.vertexCount).toBe(18);
    expect(twiceArea).toBe(2 * (36 - 8));
  });

  it('draws the contour with the parent depth as the stencil reference', async () => {
    const state = await makeState();
    const pass = getWgpuRenderStateRuntime(state).renderPass as unknown as {
      setPipeline: ReturnType<typeof vi.fn>;
      setStencilReference: ReturnType<typeof vi.fn>;
      draw: ReturnType<typeof vi.fn>;
    };

    pushWgpuClipContours(state, SQUARE, 'nonZero', createMatrix());

    expect(pass.setStencilReference).toHaveBeenCalledWith(0); // first clip increments from depth 0
    expect(pass.setPipeline).toHaveBeenCalled();
    expect(pass.draw).toHaveBeenCalled();
  });

  it('nests: a second clip increments from depth 1', async () => {
    const state = await makeState();
    const runtime = getWgpuRenderStateRuntime(state);
    pushWgpuClipContours(state, SQUARE, 'nonZero', createMatrix());
    const pass = runtime.renderPass as unknown as { setStencilReference: ReturnType<typeof vi.fn> };
    pass.setStencilReference.mockClear();

    pushWgpuClipContours(state, SQUARE, 'nonZero', createMatrix());

    expect(runtime.currentMaskDepth).toBe(2);
    expect(pass.setStencilReference).toHaveBeenCalledWith(1);
  });
});
