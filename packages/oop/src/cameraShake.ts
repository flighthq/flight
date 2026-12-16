import type {
  CameraShake as CameraShakeRaw,
  CameraShakeOffset as CameraShakeOffsetRaw,
  CameraShakeOptions,
} from '@flighthq/camera-controls/contract';
import {
  addCameraShakeTrauma,
  createCameraShake,
  resetCameraShake,
  updateCameraShake,
} from '@flighthq/camera-controls/contract';

import type { CameraShakeOffset } from './cameraShakeOffset.ts';
import { Entity, getEntityWrapperAs } from './entity.ts';

export class CameraShake extends Entity {
  declare readonly raw: CameraShakeRaw;

  constructor(raw: CameraShakeRaw = createCameraShake()) {
    super(raw);
  }

  static create(options?: Readonly<CameraShakeOptions>): CameraShake {
    return new CameraShake(createCameraShake(options));
  }

  static override from(raw: CameraShakeRaw): CameraShake {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) return new CameraShake(raw);
    if (wrapper instanceof CameraShake) return wrapper;
    throw new TypeError('Cannot create CameraShake: the entity already has a different wrapper');
  }

  get decay(): number {
    return this.raw.decay;
  }

  set decay(value: number) {
    this.raw.decay = value;
  }

  get frequency(): number {
    return this.raw.frequency;
  }

  set frequency(value: number) {
    this.raw.frequency = value;
  }

  get rotationAmplitude(): number {
    return this.raw.rotationAmplitude;
  }

  set rotationAmplitude(value: number) {
    this.raw.rotationAmplitude = value;
  }

  get time(): number {
    return this.raw.time;
  }

  set time(value: number) {
    this.raw.time = value;
  }

  get translationAmplitude(): number {
    return this.raw.translationAmplitude;
  }

  set translationAmplitude(value: number) {
    this.raw.translationAmplitude = value;
  }

  get trauma(): number {
    return this.raw.trauma;
  }

  set trauma(value: number) {
    this.raw.trauma = value;
  }

  addTrauma(amount: number): void {
    addCameraShakeTrauma(this.raw, amount);
  }

  reset(): void {
    resetCameraShake(this.raw);
  }

  update(dt: number, out: CameraShakeOffset | CameraShakeOffsetRaw): void {
    updateCameraShake(this.raw, dt, out instanceof Entity ? out.raw : out);
  }
}
