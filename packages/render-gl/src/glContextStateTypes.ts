import type { Entity, EntityRuntime } from '@flighthq/entity/contract';
import type { EntityRuntimeKey } from '@flighthq/entity/contract';

import type { GlContext } from './types.ts';

export interface GlContextState extends Entity {
  [EntityRuntimeKey]: EntityRuntime | undefined;
  readonly gl: GlContext;
}
