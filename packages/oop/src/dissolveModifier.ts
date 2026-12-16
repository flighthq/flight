import type { DissolveModifier as DissolveModifierRaw, DissolveModifierOptions } from '@flighthq/shading/contract';
import { DissolveModifierKind, createDissolveModifier } from '@flighthq/shading/contract';
import type { Texture } from '@flighthq/texture/contract';

import type { Entity } from './entity.ts';
import { getEntityWrapperAs } from './entity.ts';
import { getEntityClass, registerEntityClass } from './entityClasses.ts';
import { Modifier } from './modifier.ts';

export class DissolveModifier extends Modifier {
  static {
    registerEntityClass(DissolveModifierKind, DissolveModifier);
  }

  declare readonly raw: DissolveModifierRaw;

  constructor(raw: DissolveModifierRaw) {
    super(raw);
  }

  static create(options: Readonly<DissolveModifierOptions>): DissolveModifier {
    return new DissolveModifier(createDissolveModifier(options));
  }

  static override from(raw: DissolveModifierRaw): DissolveModifier {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) {
      const Class = getEntityClass(raw.kind);
      return Class !== null && Class.prototype instanceof DissolveModifier
        ? (new Class(raw) as DissolveModifier)
        : new DissolveModifier(raw);
    }
    if (wrapper instanceof DissolveModifier) return wrapper;
    throw new TypeError('Cannot create DissolveModifier: the entity already has a different wrapper');
  }

  get edgeColor(): number {
    return this.raw.edgeColor;
  }

  set edgeColor(value: number) {
    this.raw.edgeColor = value;
  }

  get edgeWidth(): number | undefined {
    return this.raw.edgeWidth;
  }

  set edgeWidth(value: number | undefined) {
    this.raw.edgeWidth = value;
  }

  override get kind(): 'DissolveModifier' {
    return this.raw.kind;
  }

  override set kind(value: 'DissolveModifier') {
    this.raw.kind = value;
  }

  get map(): Texture | undefined {
    return this.raw.map;
  }

  set map(value: Texture | undefined) {
    this.raw.map = value;
  }

  get scale(): number | undefined {
    return this.raw.scale;
  }

  set scale(value: number | undefined) {
    this.raw.scale = value;
  }

  override get slot(): 'Effect' {
    return this.raw.slot;
  }

  override set slot(value: 'Effect') {
    this.raw.slot = value;
  }

  get threshold(): number {
    return this.raw.threshold;
  }

  set threshold(value: number) {
    this.raw.threshold = value;
  }
}
