import type { TooltipController as TooltipControllerRaw, TooltipControllerOptions } from '@flighthq/gui/contract';
import {
  createTooltipController,
  disposeTooltipController,
  hideTooltipController,
  showTooltipController,
} from '@flighthq/gui/contract';

import { Entity, getEntityWrapperAs } from './entity.ts';

export class TooltipController extends Entity {
  declare readonly raw: TooltipControllerRaw;

  constructor(raw: TooltipControllerRaw) {
    super(raw);
  }

  static create(options: Readonly<TooltipControllerOptions>): TooltipController {
    return new TooltipController(createTooltipController(options));
  }

  static override from(raw: TooltipControllerRaw): TooltipController {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) return new TooltipController(raw);
    if (wrapper instanceof TooltipController) return wrapper;
    throw new TypeError('Cannot create TooltipController: the entity already has a different wrapper');
  }

  dispose(): void {
    disposeTooltipController(this.raw);
  }

  hide(): void {
    hideTooltipController(this.raw);
  }

  show(): void {
    showTooltipController(this.raw);
  }
}
