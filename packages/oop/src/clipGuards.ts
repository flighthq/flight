import type { ClipGuards as ClipGuardsRaw } from '@flighthq/clip/contract';
import { createClipGuards } from '@flighthq/clip/contract';
import type { LogState as LogStateRaw } from '@flighthq/log/contract';

import { Entity, getEntityWrapperAs } from './entity.ts';
import { LogState } from './logState.ts';

export class ClipGuards extends Entity {
  declare readonly raw: ClipGuardsRaw;

  constructor(raw: ClipGuardsRaw) {
    super(raw);
  }

  /**
   * Creates the opt-in clip diagnostics value. The clock is captured now but sampled only when a
   * guarded entry point reports a misuse.
   */
  static create(logState: LogState | Readonly<LogStateRaw>, clock: () => number): ClipGuards {
    return new ClipGuards(createClipGuards(logState instanceof Entity ? logState.raw : logState, clock));
  }

  static override from(raw: ClipGuardsRaw): ClipGuards {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) return new ClipGuards(raw);
    if (wrapper instanceof ClipGuards) return wrapper;
    throw new TypeError('Cannot create ClipGuards: the entity already has a different wrapper');
  }

  get clock(): () => number {
    return this.raw.clock;
  }

  set clock(value: () => number) {
    this.raw.clock = value;
  }

  get logState(): LogState {
    const raw = this.raw.logState;
    return LogState.from(raw);
  }

  set logState(value: LogState | LogStateRaw) {
    this.raw.logState = value instanceof Entity ? value.raw : value;
  }
}
