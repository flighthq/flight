import type { MarqueeSelection as MarqueeSelectionRaw } from '@flighthq/selection/contract';
import {
  beginMarqueeSelection,
  createMarqueeSelection,
  endMarqueeSelection,
  getMarqueeRectangle,
  updateMarqueeSelection,
} from '@flighthq/selection/contract';

import { Entity, getEntityWrapperAs } from './entity.ts';
import { Rectangle } from './rectangle.ts';

export class MarqueeSelection extends Entity {
  declare readonly raw: MarqueeSelectionRaw;

  constructor(raw: MarqueeSelectionRaw = createMarqueeSelection()) {
    super(raw);
  }

  static create(): MarqueeSelection {
    return new MarqueeSelection(createMarqueeSelection());
  }

  static override from(raw: MarqueeSelectionRaw): MarqueeSelection {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) return new MarqueeSelection(raw);
    if (wrapper instanceof MarqueeSelection) return wrapper;
    throw new TypeError('Cannot create MarqueeSelection: the entity already has a different wrapper');
  }

  get rectangle(): Readonly<Rectangle> {
    return Rectangle.from(getMarqueeRectangle(this.raw));
  }

  begin(startX: number, startY: number): void {
    beginMarqueeSelection(this.raw, startX, startY);
  }

  end(): Rectangle {
    return Rectangle.from(endMarqueeSelection(this.raw));
  }

  update(currentX: number, currentY: number): void {
    updateMarqueeSelection(this.raw, currentX, currentY);
  }
}
