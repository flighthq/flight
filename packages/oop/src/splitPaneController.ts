import type {
  SplitPaneController as SplitPaneControllerRaw,
  SplitPaneControllerOptions,
  SplitPaneControllerSignals,
} from '@flighthq/gui/contract';
import {
  createSplitPaneController,
  disposeSplitPaneController,
  getSplitPaneControllerPosition,
  getSplitPaneControllerSignals,
  setSplitPaneControllerPosition,
} from '@flighthq/gui/contract';

import { Entity, getEntityWrapperAs } from './entity.ts';

export class SplitPaneController extends Entity {
  declare readonly raw: SplitPaneControllerRaw;

  constructor(raw: SplitPaneControllerRaw) {
    super(raw);
  }

  static create(options: Readonly<SplitPaneControllerOptions>): SplitPaneController {
    return new SplitPaneController(createSplitPaneController(options));
  }

  static override from(raw: SplitPaneControllerRaw): SplitPaneController {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) return new SplitPaneController(raw);
    if (wrapper instanceof SplitPaneController) return wrapper;
    throw new TypeError('Cannot create SplitPaneController: the entity already has a different wrapper');
  }

  get position(): number {
    return getSplitPaneControllerPosition(this.raw);
  }

  set position(position: number) {
    setSplitPaneControllerPosition(this.raw, position);
  }

  get signals(): Readonly<SplitPaneControllerSignals> {
    return getSplitPaneControllerSignals(this.raw);
  }

  dispose(): void {
    disposeSplitPaneController(this.raw);
  }
}
