import type { ImageChannel } from '@flighthq/bitmap/contract';
import type {
  BitmapDisplacementEffect as BitmapDisplacementEffectRaw,
  BitmapDisplacementEffectEdgeMode,
} from '@flighthq/effects/contract';
import { createBitmapDisplacementEffect, getBitmapDisplacementEffectPadding } from '@flighthq/effects/contract';
import type { EntityWithoutRuntime } from '@flighthq/entity/contract';
import type { EffectPadding } from '@flighthq/render/contract';
import type { Texture2D as Texture2DRaw } from '@flighthq/texture/contract';

import { Effect } from './effect.ts';
import { Entity, getEntityWrapperAs } from './entity.ts';
import { getEntityClass } from './entityClasses.ts';
import { Texture2D } from './texture2D.ts';

export class BitmapDisplacementEffect extends Effect {
  declare readonly raw: BitmapDisplacementEffectRaw;

  constructor(raw: BitmapDisplacementEffectRaw) {
    super(raw);
  }

  static create(
    map: Texture2D | Readonly<Texture2DRaw> | null,
    options?: Readonly<Omit<EntityWithoutRuntime<BitmapDisplacementEffectRaw>, 'kind' | 'map'>>,
  ): BitmapDisplacementEffect {
    return new BitmapDisplacementEffect(createBitmapDisplacementEffect(map instanceof Entity ? map.raw : map, options));
  }

  static override from(raw: BitmapDisplacementEffectRaw): BitmapDisplacementEffect {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) {
      const Class = getEntityClass(raw.kind);
      return Class !== null && Class.prototype instanceof BitmapDisplacementEffect
        ? (new Class(raw) as BitmapDisplacementEffect)
        : new BitmapDisplacementEffect(raw);
    }
    if (wrapper instanceof BitmapDisplacementEffect) return wrapper;
    throw new TypeError('Cannot create BitmapDisplacementEffect: the entity already has a different wrapper');
  }

  get componentX(): ImageChannel | undefined {
    return this.raw.componentX;
  }

  set componentX(value: ImageChannel | undefined) {
    this.raw.componentX = value;
  }

  get componentY(): ImageChannel | undefined {
    return this.raw.componentY;
  }

  set componentY(value: ImageChannel | undefined) {
    this.raw.componentY = value;
  }

  get edgeMode(): BitmapDisplacementEffectEdgeMode | undefined {
    return this.raw.edgeMode;
  }

  set edgeMode(value: BitmapDisplacementEffectEdgeMode | undefined) {
    this.raw.edgeMode = value;
  }

  override get kind(): 'BitmapDisplacementEffect' {
    return this.raw.kind;
  }

  override set kind(value: 'BitmapDisplacementEffect') {
    this.raw.kind = value;
  }

  get map(): Texture2D | null {
    const raw = this.raw.map;
    return raw === null || raw === undefined ? raw : Texture2D.from(raw);
  }

  set map(value: Texture2D | Texture2DRaw | null) {
    this.raw.map = value instanceof Entity ? value.raw : value;
  }

  get padding(): EffectPadding {
    return getBitmapDisplacementEffectPadding(this.raw);
  }

  get scaleX(): number | undefined {
    return this.raw.scaleX;
  }

  set scaleX(value: number | undefined) {
    this.raw.scaleX = value;
  }

  get scaleY(): number | undefined {
    return this.raw.scaleY;
  }

  set scaleY(value: number | undefined) {
    this.raw.scaleY = value;
  }
}
