import type { CameraMotionBlurEffect as CameraMotionBlurEffectRaw } from '@flighthq/effects/contract';
import { createCameraMotionBlurEffect } from '@flighthq/effects/contract';
import type { EntityWithoutRuntime } from '@flighthq/entity/contract';

import { Effect } from './effect.ts';
import type { Entity } from './entity.ts';
import { getEntityWrapperAs } from './entity.ts';
import { getEntityClass } from './entityClasses.ts';

export class CameraMotionBlurEffect extends Effect {
  declare readonly raw: CameraMotionBlurEffectRaw;

  constructor(raw: CameraMotionBlurEffectRaw = createCameraMotionBlurEffect()) {
    super(raw);
  }

  static create(
    options?: Readonly<Omit<EntityWithoutRuntime<CameraMotionBlurEffectRaw>, 'kind'>>,
  ): CameraMotionBlurEffect {
    return new CameraMotionBlurEffect(createCameraMotionBlurEffect(options));
  }

  static override from(raw: CameraMotionBlurEffectRaw): CameraMotionBlurEffect {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) {
      const Class = getEntityClass(raw.kind);
      return Class !== null && Class.prototype instanceof CameraMotionBlurEffect
        ? (new Class(raw) as CameraMotionBlurEffect)
        : new CameraMotionBlurEffect(raw);
    }
    if (wrapper instanceof CameraMotionBlurEffect) return wrapper;
    throw new TypeError('Cannot create CameraMotionBlurEffect: the entity already has a different wrapper');
  }

  get intensity(): number | undefined {
    return this.raw.intensity;
  }

  set intensity(value: number | undefined) {
    this.raw.intensity = value;
  }

  override get kind(): 'CameraMotionBlurEffect' {
    return this.raw.kind;
  }

  override set kind(value: 'CameraMotionBlurEffect') {
    this.raw.kind = value;
  }

  get samples(): number | undefined {
    return this.raw.samples;
  }

  set samples(value: number | undefined) {
    this.raw.samples = value;
  }
}
