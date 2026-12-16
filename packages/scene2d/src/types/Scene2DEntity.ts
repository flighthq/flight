import type { Entity, EntityRuntime, EntityRuntimeKey } from '@flighthq/entity/contract';

export interface Scene2DEntity extends Entity {
  [EntityRuntimeKey]: EntityRuntime | undefined;
}
