import type { FogModifier as FogModifierRaw, FogModifierMode, FogModifierOptions } from '@flighthq/shading/contract';
import { FogModifierKind, createFogModifier } from '@flighthq/shading/contract';

import type { Entity } from './entity.ts';
import { getEntityWrapperAs } from './entity.ts';
import { getEntityClass, registerEntityClass } from './entityClasses.ts';
import { Modifier } from './modifier.ts';

export class FogModifier extends Modifier {
  static {
    registerEntityClass(FogModifierKind, FogModifier);
  }

  declare readonly raw: FogModifierRaw;

  constructor(raw: FogModifierRaw) {
    super(raw);
  }

  static create(options: Readonly<FogModifierOptions>): FogModifier {
    return new FogModifier(createFogModifier(options));
  }

  static override from(raw: FogModifierRaw): FogModifier {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) {
      const Class = getEntityClass(raw.kind);
      return Class !== null && Class.prototype instanceof FogModifier
        ? (new Class(raw) as FogModifier)
        : new FogModifier(raw);
    }
    if (wrapper instanceof FogModifier) return wrapper;
    throw new TypeError('Cannot create FogModifier: the entity already has a different wrapper');
  }

  get color(): number {
    return this.raw.color;
  }

  set color(value: number) {
    this.raw.color = value;
  }

  get density(): number | undefined {
    return this.raw.density;
  }

  set density(value: number | undefined) {
    this.raw.density = value;
  }

  get far(): number | undefined {
    return this.raw.far;
  }

  set far(value: number | undefined) {
    this.raw.far = value;
  }

  override get kind(): 'FogModifier' {
    return this.raw.kind;
  }

  override set kind(value: 'FogModifier') {
    this.raw.kind = value;
  }

  get mode(): FogModifierMode | undefined {
    return this.raw.mode;
  }

  set mode(value: FogModifierMode | undefined) {
    this.raw.mode = value;
  }

  get near(): number | undefined {
    return this.raw.near;
  }

  set near(value: number | undefined) {
    this.raw.near = value;
  }

  override get slot(): 'Effect' {
    return this.raw.slot;
  }

  override set slot(value: 'Effect') {
    this.raw.slot = value;
  }
}
