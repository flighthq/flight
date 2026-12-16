import type { Vector2Like } from '@flighthq/geometry/contract';
import type {
  AnimatedNormalModifier as AnimatedNormalModifierRaw,
  AnimatedNormalModifierOptions,
} from '@flighthq/shading/contract';
import { AnimatedNormalModifierKind, createAnimatedNormalModifier } from '@flighthq/shading/contract';
import type { Texture } from '@flighthq/texture/contract';

import type { Entity } from './entity.ts';
import { getEntityWrapperAs } from './entity.ts';
import { getEntityClass, registerEntityClass } from './entityClasses.ts';
import { Modifier } from './modifier.ts';

export class AnimatedNormalModifier extends Modifier {
  static {
    registerEntityClass(AnimatedNormalModifierKind, AnimatedNormalModifier);
  }

  declare readonly raw: AnimatedNormalModifierRaw;

  constructor(raw: AnimatedNormalModifierRaw) {
    super(raw);
  }

  static create(options: Readonly<AnimatedNormalModifierOptions>): AnimatedNormalModifier {
    return new AnimatedNormalModifier(createAnimatedNormalModifier(options));
  }

  static override from(raw: AnimatedNormalModifierRaw): AnimatedNormalModifier {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) {
      const Class = getEntityClass(raw.kind);
      return Class !== null && Class.prototype instanceof AnimatedNormalModifier
        ? (new Class(raw) as AnimatedNormalModifier)
        : new AnimatedNormalModifier(raw);
    }
    if (wrapper instanceof AnimatedNormalModifier) return wrapper;
    throw new TypeError('Cannot create AnimatedNormalModifier: the entity already has a different wrapper');
  }

  override get kind(): 'AnimatedNormalModifier' {
    return this.raw.kind;
  }

  override set kind(value: 'AnimatedNormalModifier') {
    this.raw.kind = value;
  }

  get map(): Texture | null {
    return this.raw.map;
  }

  set map(value: Texture | null) {
    this.raw.map = value;
  }

  get scroll(): Vector2Like {
    return this.raw.scroll;
  }

  set scroll(value: Vector2Like) {
    this.raw.scroll = value;
  }

  get secondaryMap(): Texture | undefined {
    return this.raw.secondaryMap;
  }

  set secondaryMap(value: Texture | undefined) {
    this.raw.secondaryMap = value;
  }

  get secondaryScroll(): Vector2Like | undefined {
    return this.raw.secondaryScroll;
  }

  set secondaryScroll(value: Vector2Like | undefined) {
    this.raw.secondaryScroll = value;
  }

  override get slot(): 'Normal' {
    return this.raw.slot;
  }

  override set slot(value: 'Normal') {
    this.raw.slot = value;
  }

  get strength(): number | undefined {
    return this.raw.strength;
  }

  set strength(value: number | undefined) {
    this.raw.strength = value;
  }
}
