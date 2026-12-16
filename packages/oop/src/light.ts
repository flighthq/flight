import type { Kind } from '@flighthq/entity/contract';
import type { BoundingSphereLike } from '@flighthq/geometry/contract';
import type { Light as LightRaw } from '@flighthq/lighting/contract';
import {
  getLightInfluenceBounds,
  getLightLuminance,
  hasLightInfluenceOnBounds,
  isLightCastingShadow,
} from '@flighthq/lighting/contract';

import type { BoundingSphere } from './boundingSphere.ts';
import { Entity, getEntityWrapperAs } from './entity.ts';
import { getEntityClass } from './entityClasses.ts';

export class Light extends Entity {
  declare readonly raw: LightRaw;

  constructor(raw: LightRaw) {
    super(raw);
  }

  static override from(raw: LightRaw): Light {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) {
      const Class = getEntityClass(raw.kind);
      return Class !== null && Class.prototype instanceof Light ? (new Class(raw) as Light) : new Light(raw);
    }
    if (wrapper instanceof Light) return wrapper;
    throw new TypeError('Cannot create Light: the entity already has a different wrapper');
  }

  get kind(): Kind {
    return this.raw.kind;
  }

  set kind(value: Kind) {
    this.raw.kind = value;
  }

  get luminance(): number {
    return getLightLuminance(this.raw);
  }

  getInfluenceBounds(out: BoundingSphere | BoundingSphereLike): void {
    getLightInfluenceBounds(out instanceof Entity ? out.raw : out, this.raw);
  }

  hasInfluenceOnBounds(bounds: BoundingSphere | Readonly<BoundingSphereLike>): boolean {
    return hasLightInfluenceOnBounds(this.raw, bounds instanceof Entity ? bounds.raw : bounds);
  }

  isCastingShadow(): boolean {
    return isLightCastingShadow(this.raw);
  }
}
