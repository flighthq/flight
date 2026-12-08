import type { WgpuCanvasContext, WgpuDevice, WgpuFeatureName, WgpuGpu } from '@flighthq/render-wgpu/contract';

import { webHostWgpuContext } from './webHostWgpuContext.ts';
import { createWebSurfaceFromElement } from './webSurfaceHandle.ts';

const adapterFeatures = new Set<WgpuFeatureName>();
const requestDevice = vi.fn(() =>
  Promise.resolve({
    destroy: vi.fn(),
    features: new Set(),
    limits: { maxTextureDimension2D: 8192 },
  }),
);

function installMinimalWgpuMock(): void {
  if (globalThis.navigator == null) {
    Object.defineProperty(globalThis, 'navigator', { value: {}, configurable: true, writable: true });
  }
  Object.defineProperty(globalThis.navigator, 'gpu', {
    value: {
      getPreferredCanvasFormat: () => 'bgra8unorm',
      requestAdapter: () =>
        Promise.resolve({
          features: adapterFeatures,
          limits: { maxBindGroups: 8 },
          requestDevice,
        }),
    } as unknown as WgpuGpu,
    configurable: true,
    writable: true,
  });

  const origGetContext = HTMLCanvasElement.prototype.getContext;
  (HTMLCanvasElement.prototype as { getContext: unknown }).getContext = function (
    this: HTMLCanvasElement,
    contextId: string,
    options?: unknown,
  ) {
    if (contextId === 'webgpu') {
      return { configure: vi.fn(), getCurrentTexture: vi.fn(), unconfigure: vi.fn() } as unknown as WgpuCanvasContext;
    }
    return (origGetContext as Function).call(this, contextId, options);
  };
}

beforeAll(installMinimalWgpuMock);

describe('webHostWgpuContext', () => {
  it('returns an entity that can acquire a WebGPU device through a surface', async () => {
    const canvas = document.createElement('canvas');
    const target = createWebSurfaceFromElement(canvas);
    const acquisition = await webHostWgpuContext.acquire(target, {});

    expect(acquisition.device).toBeDefined();
    expect(acquisition.format).toBe('bgra8unorm');
    expect(acquisition.ownership).toBe('flight');
    expect(acquisition.surface).toBe(canvas);

    webHostWgpuContext.release(acquisition);
  });

  it('requests the compression families supported by the adapter', async () => {
    adapterFeatures.add('texture-compression-bc');
    adapterFeatures.add('texture-compression-astc');
    try {
      const target = createWebSurfaceFromElement(document.createElement('canvas'));
      const acquisition = await webHostWgpuContext.acquire(target, {});

      expect(requestDevice).toHaveBeenLastCalledWith(
        expect.objectContaining({ requiredFeatures: ['texture-compression-bc', 'texture-compression-astc'] }),
      );
      webHostWgpuContext.release(acquisition);
    } finally {
      adapterFeatures.clear();
    }
  });

  it('reports WebGPU support through isSupported', () => {
    expect(webHostWgpuContext.isSupported()).toBe(true);
  });

  it('returns null from attachSurface when the surface is not backed by a canvas', () => {
    const unregisteredSurface = createWebSurfaceFromElement(document.createElement('div'));

    expect(
      webHostWgpuContext.attachSurface(unregisteredSurface, {
        alphaMode: 'premultiplied',
        device: {} as WgpuDevice,
        format: 'bgra8unorm',
      }),
    ).toBeNull();
  });
});
