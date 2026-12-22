import type { HasAppearance as HasAppearanceRaw } from '@flighthq/node/contract';

import { Entity, getEntityWrapperAs } from './entity.ts';

export class HasAppearance extends Entity {
  declare readonly raw: HasAppearanceRaw;

  constructor(raw: HasAppearanceRaw) {
    super(raw);
  }

  static override from(raw: HasAppearanceRaw): HasAppearance {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) return new HasAppearance(raw);
    if (wrapper instanceof HasAppearance) return wrapper;
    throw new TypeError('Cannot create HasAppearance: the entity already has a different wrapper');
  }

  get alpha(): number {
    return this.raw.alpha;
  }

  set alpha(value: number) {
    this.raw.alpha = value;
  }

  get visible(): boolean {
    return this.raw.visible;
  }

  set visible(value: boolean) {
    this.raw.visible = value;
  }
}
