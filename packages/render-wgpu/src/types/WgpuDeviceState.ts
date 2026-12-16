import type { Entity, EntityRuntime, EntityRuntimeKey } from '@flighthq/entity/contract';

import type { WgpuDevice } from './WgpuDevice.ts';

export interface WgpuDeviceState extends Entity {
  [EntityRuntimeKey]: EntityRuntime | undefined;
  device: WgpuDevice;
}
