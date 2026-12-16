import type { Entity, EntityRuntime, EntityRuntimeKey } from '@flighthq/entity/contract';

export interface GuiEntity extends Entity {
  [EntityRuntimeKey]: EntityRuntime | undefined;
}
