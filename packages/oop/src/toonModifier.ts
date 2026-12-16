import type { ToonModifier as ToonModifierRaw, ToonModifierOptions } from '@flighthq/shading/contract';
import { ToonModifierKind, createToonModifier } from '@flighthq/shading/contract';

import type { Entity } from './entity.ts';
import { getEntityWrapperAs } from './entity.ts';
import { getEntityClass, registerEntityClass } from './entityClasses.ts';
import { Modifier } from './modifier.ts';

export class ToonModifier extends Modifier {
  static {
    registerEntityClass(ToonModifierKind, ToonModifier);
  }

  declare readonly raw: ToonModifierRaw;

  constructor(raw: ToonModifierRaw) {
    super(raw);
  }

  static create(options: Readonly<ToonModifierOptions>): ToonModifier {
    return new ToonModifier(createToonModifier(options));
  }

  static override from(raw: ToonModifierRaw): ToonModifier {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) {
      const Class = getEntityClass(raw.kind);
      return Class !== null && Class.prototype instanceof ToonModifier
        ? (new Class(raw) as ToonModifier)
        : new ToonModifier(raw);
    }
    if (wrapper instanceof ToonModifier) return wrapper;
    throw new TypeError('Cannot create ToonModifier: the entity already has a different wrapper');
  }

  override get kind(): 'ToonModifier' {
    return this.raw.kind;
  }

  override set kind(value: 'ToonModifier') {
    this.raw.kind = value;
  }

  override get slot(): 'Effect' {
    return this.raw.slot;
  }

  override set slot(value: 'Effect') {
    this.raw.slot = value;
  }

  get smoothness(): number | undefined {
    return this.raw.smoothness;
  }

  set smoothness(value: number | undefined) {
    this.raw.smoothness = value;
  }

  get steps(): number {
    return this.raw.steps;
  }

  set steps(value: number) {
    this.raw.steps = value;
  }
}
