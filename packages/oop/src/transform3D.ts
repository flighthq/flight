import type {
  Quaternion as QuaternionRaw,
  Transform3D as Transform3DRaw,
  Vector3 as Vector3Raw,
} from '@flighthq/geometry/contract';
import { createTransform3D } from '@flighthq/geometry/contract';

import { Entity, getEntityWrapperAs } from './entity.ts';
import { Quaternion } from './quaternion.ts';
import { Vector3 } from './vector3.ts';

export class Transform3D extends Entity {
  declare readonly raw: Transform3DRaw;

  constructor(raw: Transform3DRaw = createTransform3D()) {
    super(raw);
  }

  static create(): Transform3D {
    return new Transform3D(createTransform3D());
  }

  static override from(raw: Transform3DRaw): Transform3D {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) return new Transform3D(raw);
    if (wrapper instanceof Transform3D) return wrapper;
    throw new TypeError('Cannot create Transform3D: the entity already has a different wrapper');
  }

  get position(): Vector3 {
    const raw = this.raw.position;
    return Vector3.from(raw);
  }

  set position(value: Vector3 | Vector3Raw) {
    this.raw.position = value instanceof Entity ? value.raw : value;
  }

  get rotation(): Quaternion {
    const raw = this.raw.rotation;
    return Quaternion.from(raw);
  }

  set rotation(value: Quaternion | QuaternionRaw) {
    this.raw.rotation = value instanceof Entity ? value.raw : value;
  }

  get scale(): Vector3 {
    const raw = this.raw.scale;
    return Vector3.from(raw);
  }

  set scale(value: Vector3 | Vector3Raw) {
    this.raw.scale = value instanceof Entity ? value.raw : value;
  }
}
