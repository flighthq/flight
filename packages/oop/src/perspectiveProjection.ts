import type {
  PerspectiveProjection as PerspectiveProjectionRaw,
  PerspectiveProjectionOptions,
} from '@flighthq/camera/contract';
import { createPerspectiveProjection } from '@flighthq/camera/contract';

import { Entity, getEntityWrapperAs } from './entity.ts';
import { getEntityClass } from './entityClasses.ts';

export class PerspectiveProjection extends Entity {
  declare readonly raw: PerspectiveProjectionRaw;

  constructor(raw: PerspectiveProjectionRaw) {
    super(raw);
  }

  static create(opts: Readonly<PerspectiveProjectionOptions>): PerspectiveProjection {
    return new PerspectiveProjection(createPerspectiveProjection(opts));
  }

  static override from(raw: PerspectiveProjectionRaw): PerspectiveProjection {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) {
      const Class = getEntityClass(raw.kind);
      return Class !== null && Class.prototype instanceof PerspectiveProjection
        ? (new Class(raw) as PerspectiveProjection)
        : new PerspectiveProjection(raw);
    }
    if (wrapper instanceof PerspectiveProjection) return wrapper;
    throw new TypeError('Cannot create PerspectiveProjection: the entity already has a different wrapper');
  }

  get aspect(): number {
    return this.raw.aspect;
  }

  set aspect(value: number) {
    this.raw.aspect = value;
  }

  get fovY(): number {
    return this.raw.fovY;
  }

  set fovY(value: number) {
    this.raw.fovY = value;
  }

  get kind(): 'perspective' {
    return this.raw.kind;
  }

  set kind(value: 'perspective') {
    this.raw.kind = value;
  }
}
