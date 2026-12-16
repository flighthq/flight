import type { Skin2D as Skin2DRaw } from '@flighthq/skeleton2d/contract';
import { createSkin2D } from '@flighthq/skeleton2d/contract';

import { Entity, getEntityWrapperAs } from './entity.ts';

export class Skin2D extends Entity {
  declare readonly raw: Skin2DRaw;

  constructor(raw: Skin2DRaw) {
    super(raw);
  }

  static create(influenceCounts: Uint16Array, influences: Float32Array): Skin2D {
    return new Skin2D(createSkin2D(influenceCounts, influences));
  }

  static override from(raw: Skin2DRaw): Skin2D {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) return new Skin2D(raw);
    if (wrapper instanceof Skin2D) return wrapper;
    throw new TypeError('Cannot create Skin2D: the entity already has a different wrapper');
  }

  get influenceCounts(): Uint16Array {
    return this.raw.influenceCounts;
  }

  set influenceCounts(value: Uint16Array) {
    this.raw.influenceCounts = value;
  }

  get influences(): Float32Array {
    return this.raw.influences;
  }

  set influences(value: Float32Array) {
    this.raw.influences = value;
  }
}
