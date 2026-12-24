import type { HostWgpuCapabilities, HostWgpuCapability } from '@flighthq/render-wgpu/contract';

import { webHostWgpuContext } from './webHostWgpuContext.ts';

export const webHostWgpu: {
  context: HostWgpuCapability;
} = {
  context: webHostWgpuContext,
} satisfies HostWgpuCapabilities;
