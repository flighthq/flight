import { describe, expect, it } from 'vitest';

import type { WgpuAdapter } from './WgpuAdapter.ts';
import type { WgpuBuffer } from './WgpuBuffer.ts';
import type { WgpuCanvasContext } from './WgpuCanvasContext.ts';
import type { WgpuCommandEncoder } from './WgpuCommandEncoder.ts';
import type { WgpuDevice } from './WgpuDevice.ts';
import type { WgpuGpu } from './WgpuGpu.ts';
import type { WgpuQueue } from './WgpuQueue.ts';
import type { WgpuRenderPassEncoder } from './WgpuRenderPassEncoder.ts';
import type { WgpuTexture } from './WgpuTexture.ts';
import type { WgpuTextureFormat } from './WgpuTextureFormat.ts';

type BrowserCoversFlightMembers<Flight, Browser> = Exclude<keyof Flight, keyof Browser> extends never ? true : false;

// @webgpu/types brands every browser handle. Flight deliberately does not: the same contract also admits
// native handles, so web hosts cross that nominal barrier at acquisition. Keep checking that the portable
// contract calls only members present on the browser objects without pretending native handles carry brands.
describe('WgpuGpu', () => {
  it('uses only members exposed by the browser WebGPU objects', () => {
    const coverage: readonly true[] = [
      true satisfies BrowserCoversFlightMembers<WgpuGpu, GPU>,
      true satisfies BrowserCoversFlightMembers<WgpuAdapter, GPUAdapter>,
      true satisfies BrowserCoversFlightMembers<WgpuDevice, GPUDevice>,
      true satisfies BrowserCoversFlightMembers<WgpuQueue, GPUQueue>,
      true satisfies BrowserCoversFlightMembers<WgpuCommandEncoder, GPUCommandEncoder>,
      true satisfies BrowserCoversFlightMembers<WgpuRenderPassEncoder, GPURenderPassEncoder>,
      true satisfies BrowserCoversFlightMembers<WgpuBuffer, GPUBuffer>,
      true satisfies BrowserCoversFlightMembers<WgpuTexture, GPUTexture>,
      true satisfies BrowserCoversFlightMembers<WgpuCanvasContext, GPUCanvasContext>,
      true satisfies Exclude<WgpuTextureFormat, GPUTextureFormat> extends never ? true : false,
    ];
    expect(coverage.every(Boolean)).toBe(true);
  });
});
