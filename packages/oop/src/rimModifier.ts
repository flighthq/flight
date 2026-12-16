import type { RimModifier as RimModifierRaw, RimModifierOptions } from '@flighthq/shading/contract';
import { RimModifierKind, createRimModifier } from '@flighthq/shading/contract';

import type { Entity } from './entity.ts';
import { getEntityWrapperAs } from './entity.ts';
import { getEntityClass, registerEntityClass } from './entityClasses.ts';
import { Modifier } from './modifier.ts';

export class RimModifier extends Modifier {
  static {
    registerEntityClass(RimModifierKind, RimModifier);
  }

  declare readonly raw: RimModifierRaw;

  constructor(raw: RimModifierRaw) {
    super(raw);
  }

  static create(options: Readonly<RimModifierOptions>): RimModifier {
    return new RimModifier(createRimModifier(options));
  }

  static override from(raw: RimModifierRaw): RimModifier {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) {
      const Class = getEntityClass(raw.kind);
      return Class !== null && Class.prototype instanceof RimModifier
        ? (new Class(raw) as RimModifier)
        : new RimModifier(raw);
    }
    if (wrapper instanceof RimModifier) return wrapper;
    throw new TypeError('Cannot create RimModifier: the entity already has a different wrapper');
  }

  get bias(): number | undefined {
    return this.raw.bias;
  }

  set bias(value: number | undefined) {
    this.raw.bias = value;
  }

  get color(): number {
    return this.raw.color;
  }

  set color(value: number) {
    this.raw.color = value;
  }

  get intensity(): number | undefined {
    return this.raw.intensity;
  }

  set intensity(value: number | undefined) {
    this.raw.intensity = value;
  }

  override get kind(): 'RimModifier' {
    return this.raw.kind;
  }

  override set kind(value: 'RimModifier') {
    this.raw.kind = value;
  }

  get power(): number | undefined {
    return this.raw.power;
  }

  set power(value: number | undefined) {
    this.raw.power = value;
  }

  override get slot(): 'Effect' {
    return this.raw.slot;
  }

  override set slot(value: 'Effect') {
    this.raw.slot = value;
  }
}
