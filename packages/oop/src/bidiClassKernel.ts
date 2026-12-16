import type {
  BidiClassKernel as BidiClassKernelRaw,
  BidiClassKernelExplanation,
  BidiDirection,
  BidiRun,
} from '@flighthq/textbidi/contract';
import { explainBidiClassKernel, getBidiRuns, resolveBidiLevels } from '@flighthq/textbidi/contract';

import { Entity, getEntityWrapperAs } from './entity.ts';

export class BidiClassKernel extends Entity {
  declare readonly raw: BidiClassKernelRaw;

  constructor(raw: BidiClassKernelRaw) {
    super(raw);
  }

  static override from(raw: BidiClassKernelRaw): BidiClassKernel {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) return new BidiClassKernel(raw);
    if (wrapper instanceof BidiClassKernel) return wrapper;
    throw new TypeError('Cannot create BidiClassKernel: the entity already has a different wrapper');
  }

  get getBidiClass(): BidiClassKernelRaw['getBidiClass'] {
    return this.raw.getBidiClass;
  }

  /** Describes the selected kernel and the coverage boundary Flight can state for it. */
  explain(): BidiClassKernelExplanation {
    return explainBidiClassKernel(this.raw);
  }

  getRuns(text: string, baseDirection: BidiDirection): readonly BidiRun[] {
    return getBidiRuns(this.raw, text, baseDirection);
  }

  resolveLevels(text: string, baseDirection: BidiDirection): Uint8Array {
    return resolveBidiLevels(this.raw, text, baseDirection);
  }
}
