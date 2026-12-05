import { allocateEntity, createEntityRuntime } from '@flighthq/entity/contract';
import { EntityRuntimeKey } from '@flighthq/entity/contract';
import type { NativeSurfaceHandle, Surface, SurfaceRuntime } from '@flighthq/surface/contract';

import type {
  HostWgpuCapability,
  WgpuCanvasContext,
  WgpuDeviceDescriptor,
  WgpuFeatureName,
  WgpuGpu,
  WgpuHostAcquisition,
  WgpuSurfaceAttachResult,
} from './contract.render-wgpu-types.ts';
import { WgpuTextureUsage } from './contract.render-wgpu-types.ts';

// Builds a Surface around an existing canvas, the way a host's create lane would. Reads the runtime slot
// directly rather than through @flighthq/surface so this test double adds no package dependency.
export function createTestWgpuSurface(canvas: HTMLCanvasElement): Surface {
  const surface = allocateEntity<Surface>();
  const runtime = createEntityRuntime() as SurfaceRuntime;
  runtime.handle = canvas;
  surface[EntityRuntimeKey] = runtime;
  return surface;
}

export const testWgpuHost: HostWgpuCapability = initializeTestWgpuHost();

function initializeTestWgpuHost(): HostWgpuCapability {
  return {
    create: (_window, width, height): NativeSurfaceHandle => {
      const canvas = document.createElement('canvas');
      canvas.width = width;
      canvas.height = height;
      return canvas;
    },
    acquire: async (surface, options): Promise<WgpuHostAcquisition> => {
      const canvas = testCanvas(surface);
      if (canvas === null) throw new Error('Test surface is not backed by a canvas.');

      const gpu = getWebWgpu();
      if (gpu === null) throw new Error('WebGPU is not supported in this browser.');

      const adapter = await gpu.requestAdapter(
        options.powerPreference !== undefined ? { powerPreference: options.powerPreference } : undefined,
      );
      if (adapter === null) throw new Error('Failed to get WebGPU adapter.');

      const requiredLimits: Record<string, number> = {};
      if (adapter.limits.maxBindGroups >= 5) requiredLimits.maxBindGroups = 5;
      const requiredFeatures = (
        ['texture-compression-bc', 'texture-compression-etc2', 'texture-compression-astc'] as WgpuFeatureName[]
      ).filter((feature) => adapter.features.has(feature));
      const descriptor: WgpuDeviceDescriptor = {};
      if (Object.keys(requiredLimits).length > 0) descriptor.requiredLimits = requiredLimits;
      if (requiredFeatures.length > 0) descriptor.requiredFeatures = requiredFeatures;
      const device = await adapter.requestDevice(descriptor);

      try {
        const format = options.format ?? gpu.getPreferredCanvasFormat();
        const context = getWebWgpuCanvasContext(canvas);
        if (context === null) throw new Error('Failed to get WebGPU canvas context.');
        const acquisition = allocateEntity<WgpuHostAcquisition>();
        acquisition.context = context;
        acquisition.device = device;
        acquisition.format = format;
        acquisition.ownership = 'flight';
        acquisition.surface = canvas;
        return acquisition;
      } catch (error) {
        device.destroy();
        throw error;
      }
    },
    attachSurface: (surface, attachment): WgpuSurfaceAttachResult | null => {
      const canvas = testCanvas(surface);
      if (canvas === null) return null;
      const context = getWebWgpuCanvasContext(canvas);
      if (context === null) return null;
      context.configure({
        device: attachment.device,
        format: attachment.format,
        alphaMode: attachment.alphaMode,
        usage: WgpuTextureUsage.RENDER_ATTACHMENT | WgpuTextureUsage.COPY_SRC,
      });
      return { context, surface: canvas };
    },
    isSupported: (): boolean => {
      return getWebWgpu() !== null;
    },
    release: (acquisition): void => {
      acquisition.context.unconfigure();
      acquisition.device.destroy();
    },
  } as HostWgpuCapability;
}

function testCanvas(surface: Readonly<Surface>): HTMLCanvasElement | null {
  const handle = (surface[EntityRuntimeKey] as SurfaceRuntime).handle;
  return handle instanceof HTMLCanvasElement ? handle : null;
}

function getWebWgpu(): WgpuGpu | null {
  if (typeof navigator === 'undefined') return null;
  try {
    const gpu = navigator.gpu;
    return gpu === undefined ? null : (gpu as unknown as WgpuGpu);
  } catch {
    return null;
  }
}

function getWebWgpuCanvasContext(canvas: HTMLCanvasElement): WgpuCanvasContext | null {
  // Browser WebGPU handles are nominal in @webgpu/types. The test host only combines handles from
  // this browser device, so cross that type-only barrier at the same boundary as the production host.
  return canvas.getContext('webgpu') as unknown as WgpuCanvasContext | null;
}
