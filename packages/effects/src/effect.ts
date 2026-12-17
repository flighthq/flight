import type { EntityConstruction, Kind } from '@flighthq/entity/contract';

import type { Effect } from './types.ts';

export function initializeEffect<T extends Effect>(out: EntityConstruction<T>, kind: Kind): void {
  out.kind = kind;
}

/** Names a step for later custom shader inputs. An empty name removes the label. */
export function setEffectStepName(effect: Effect, name: string): void {
  if (name) effect.stepName = name;
  else delete effect.stepName;
}
