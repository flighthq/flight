import type { Entity, EntityRuntime, EntityRuntimeKey } from '@flighthq/entity/contract';

export interface RendererData extends Entity {
  [EntityRuntimeKey]: EntityRuntime | undefined;
}
