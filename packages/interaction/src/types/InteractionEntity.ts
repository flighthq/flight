import type { Entity, EntityRuntime, EntityRuntimeKey } from '@flighthq/entity/contract';

/** Structural entity contract retained while the compatibility runtime key remains public. */
export interface InteractionEntity extends Entity {
  [EntityRuntimeKey]: EntityRuntime | undefined;
}
