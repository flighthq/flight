import type {
  ProgressBarController as ProgressBarControllerRaw,
  ProgressBarControllerOptions,
} from '@flighthq/gui/contract';
import {
  createProgressBarController,
  disposeProgressBarController,
  getProgressBarControllerValue,
  setProgressBarControllerValue,
} from '@flighthq/gui/contract';

import { Entity, getEntityWrapperAs } from './entity.ts';

export class ProgressBarController extends Entity {
  declare readonly raw: ProgressBarControllerRaw;

  constructor(raw: ProgressBarControllerRaw) {
    super(raw);
  }

  static create(options: Readonly<ProgressBarControllerOptions>): ProgressBarController {
    return new ProgressBarController(createProgressBarController(options));
  }

  static override from(raw: ProgressBarControllerRaw): ProgressBarController {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) return new ProgressBarController(raw);
    if (wrapper instanceof ProgressBarController) return wrapper;
    throw new TypeError('Cannot create ProgressBarController: the entity already has a different wrapper');
  }

  get value(): number {
    return getProgressBarControllerValue(this.raw);
  }

  set value(value: number) {
    setProgressBarControllerValue(this.raw, value);
  }

  dispose(): void {
    disposeProgressBarController(this.raw);
  }
}
