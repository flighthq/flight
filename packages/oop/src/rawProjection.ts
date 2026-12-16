import type { RawProjection as RawProjectionRaw, RawProjectionOptions } from '@flighthq/camera/contract';
import { createRawProjection } from '@flighthq/camera/contract';
import type { Matrix4 as Matrix4Raw } from '@flighthq/geometry/contract';

import { Entity, getEntityWrapperAs } from './entity.ts';
import { getEntityClass } from './entityClasses.ts';
import { Matrix4 } from './matrix4.ts';

export class RawProjection extends Entity {
  declare readonly raw: RawProjectionRaw;

  constructor(raw: RawProjectionRaw) {
    super(raw);
  }

  static create(opts: Readonly<RawProjectionOptions>): RawProjection {
    return new RawProjection(createRawProjection(opts));
  }

  static override from(raw: RawProjectionRaw): RawProjection {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) {
      const Class = getEntityClass(raw.kind);
      return Class !== null && Class.prototype instanceof RawProjection
        ? (new Class(raw) as RawProjection)
        : new RawProjection(raw);
    }
    if (wrapper instanceof RawProjection) return wrapper;
    throw new TypeError('Cannot create RawProjection: the entity already has a different wrapper');
  }

  get kind(): 'raw' {
    return this.raw.kind;
  }

  set kind(value: 'raw') {
    this.raw.kind = value;
  }

  get matrix(): Matrix4 {
    const raw = this.raw.matrix;
    return Matrix4.from(raw);
  }

  set matrix(value: Matrix4 | Matrix4Raw) {
    this.raw.matrix = value instanceof Entity ? value.raw : value;
  }
}
