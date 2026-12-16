import type { Modifier as ModifierRaw, ModifierKind, ModifierSlot } from '@flighthq/shading/contract';

import { Entity, getEntityWrapperAs } from './entity.ts';
import { getEntityClass } from './entityClasses.ts';

export class Modifier extends Entity {
  declare readonly raw: ModifierRaw;

  constructor(raw: ModifierRaw) {
    super(raw);
  }

  static override from(raw: ModifierRaw): Modifier {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) {
      const Class = getEntityClass(raw.kind);
      return Class !== null && Class.prototype instanceof Modifier ? (new Class(raw) as Modifier) : new Modifier(raw);
    }
    if (wrapper instanceof Modifier) return wrapper;
    throw new TypeError('Cannot create Modifier: the entity already has a different wrapper');
  }

  get kind(): ModifierKind {
    return this.raw.kind;
  }

  set kind(value: ModifierKind) {
    this.raw.kind = value;
  }

  get slot(): ModifierSlot {
    return this.raw.slot;
  }

  set slot(value: ModifierSlot) {
    this.raw.slot = value;
  }
}
