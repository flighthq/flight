import type { LassoSelection as LassoSelectionRaw } from '@flighthq/selection/contract';
import {
  addLassoSelectionPoint,
  beginLassoSelection,
  createLassoSelection,
  endLassoSelection,
  getLassoSelectionPath,
} from '@flighthq/selection/contract';

import { Entity, getEntityWrapperAs } from './entity.ts';
import { Path } from './path.ts';

export class LassoSelection extends Entity {
  declare readonly raw: LassoSelectionRaw;

  constructor(raw: LassoSelectionRaw = createLassoSelection()) {
    super(raw);
  }

  static create(): LassoSelection {
    return new LassoSelection(createLassoSelection());
  }

  static override from(raw: LassoSelectionRaw): LassoSelection {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) return new LassoSelection(raw);
    if (wrapper instanceof LassoSelection) return wrapper;
    throw new TypeError('Cannot create LassoSelection: the entity already has a different wrapper');
  }

  get path(): Readonly<Path> {
    return Path.from(getLassoSelectionPath(this.raw));
  }

  addPoint(x: number, y: number): void {
    addLassoSelectionPoint(this.raw, x, y);
  }

  begin(startX: number, startY: number): void {
    beginLassoSelection(this.raw, startX, startY);
  }

  end(): Path {
    return Path.from(endLassoSelection(this.raw));
  }
}
