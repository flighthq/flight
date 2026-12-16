import type { CameraShakeOffset as CameraShakeOffsetRaw } from '@flighthq/camera-controls/contract';
import { createCameraShakeOffset } from '@flighthq/camera-controls/contract';

import { Entity, getEntityWrapperAs } from './entity.ts';

export class CameraShakeOffset extends Entity {
  declare readonly raw: CameraShakeOffsetRaw;

  constructor(raw: CameraShakeOffsetRaw = createCameraShakeOffset()) {
    super(raw);
  }

  static create(): CameraShakeOffset {
    return new CameraShakeOffset(createCameraShakeOffset());
  }

  static override from(raw: CameraShakeOffsetRaw): CameraShakeOffset {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) return new CameraShakeOffset(raw);
    if (wrapper instanceof CameraShakeOffset) return wrapper;
    throw new TypeError('Cannot create CameraShakeOffset: the entity already has a different wrapper');
  }

  get rotationX(): number {
    return this.raw.rotationX;
  }

  set rotationX(value: number) {
    this.raw.rotationX = value;
  }

  get rotationY(): number {
    return this.raw.rotationY;
  }

  set rotationY(value: number) {
    this.raw.rotationY = value;
  }

  get rotationZ(): number {
    return this.raw.rotationZ;
  }

  set rotationZ(value: number) {
    this.raw.rotationZ = value;
  }

  get x(): number {
    return this.raw.x;
  }

  set x(value: number) {
    this.raw.x = value;
  }

  get y(): number {
    return this.raw.y;
  }

  set y(value: number) {
    this.raw.y = value;
  }

  get z(): number {
    return this.raw.z;
  }

  set z(value: number) {
    this.raw.z = value;
  }
}
