import type { Kind } from '@flighthq/entity/contract';
import type { PbrExtension as PbrExtensionRaw } from '@flighthq/materials/contract';

import { Entity, getEntityWrapperAs } from './entity.ts';
import { getEntityClass } from './entityClasses.ts';

export class PbrExtension extends Entity {
  declare readonly raw: PbrExtensionRaw;

  constructor(raw: PbrExtensionRaw) {
    super(raw);
  }

  static override from(raw: PbrExtensionRaw): PbrExtension {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) {
      const Class = getEntityClass(raw.kind);
      return Class !== null && Class.prototype instanceof PbrExtension
        ? (new Class(raw) as PbrExtension)
        : new PbrExtension(raw);
    }
    if (wrapper instanceof PbrExtension) return wrapper;
    throw new TypeError('Cannot create PbrExtension: the entity already has a different wrapper');
  }

  get kind(): Kind {
    return this.raw.kind;
  }
}
