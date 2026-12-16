import type {
  EmissiveModifier as EmissiveModifierRaw,
  EmissiveModifierFacing,
  EmissiveModifierOptions,
} from '@flighthq/shading/contract';
import { EmissiveModifierKind, createEmissiveModifier } from '@flighthq/shading/contract';
import type { Texture } from '@flighthq/texture/contract';

import type { Entity } from './entity.ts';
import { getEntityWrapperAs } from './entity.ts';
import { getEntityClass, registerEntityClass } from './entityClasses.ts';
import { Modifier } from './modifier.ts';

export class EmissiveModifier extends Modifier {
  static {
    registerEntityClass(EmissiveModifierKind, EmissiveModifier);
  }

  declare readonly raw: EmissiveModifierRaw;

  constructor(raw: EmissiveModifierRaw) {
    super(raw);
  }

  static create(options: Readonly<EmissiveModifierOptions>): EmissiveModifier {
    return new EmissiveModifier(createEmissiveModifier(options));
  }

  static override from(raw: EmissiveModifierRaw): EmissiveModifier {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) {
      const Class = getEntityClass(raw.kind);
      return Class !== null && Class.prototype instanceof EmissiveModifier
        ? (new Class(raw) as EmissiveModifier)
        : new EmissiveModifier(raw);
    }
    if (wrapper instanceof EmissiveModifier) return wrapper;
    throw new TypeError('Cannot create EmissiveModifier: the entity already has a different wrapper');
  }

  get color(): number {
    return this.raw.color;
  }

  set color(value: number) {
    this.raw.color = value;
  }

  get facing(): EmissiveModifierFacing | undefined {
    return this.raw.facing;
  }

  set facing(value: EmissiveModifierFacing | undefined) {
    this.raw.facing = value;
  }

  get facingSoftness(): number | undefined {
    return this.raw.facingSoftness;
  }

  set facingSoftness(value: number | undefined) {
    this.raw.facingSoftness = value;
  }

  override get kind(): 'EmissiveModifier' {
    return this.raw.kind;
  }

  override set kind(value: 'EmissiveModifier') {
    this.raw.kind = value;
  }

  get mask(): Texture | undefined {
    return this.raw.mask;
  }

  set mask(value: Texture | undefined) {
    this.raw.mask = value;
  }

  override get slot(): 'Emissive' {
    return this.raw.slot;
  }

  override set slot(value: 'Emissive') {
    this.raw.slot = value;
  }

  get strength(): number {
    return this.raw.strength;
  }

  set strength(value: number) {
    this.raw.strength = value;
  }
}
