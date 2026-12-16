import type {
  OrthographicProjection as OrthographicProjectionRaw,
  OrthographicProjectionOptions,
} from '@flighthq/camera/contract';
import { createOrthographicProjection, getOrthographicProjectionTexelSize } from '@flighthq/camera/contract';

import { Entity, getEntityWrapperAs } from './entity.ts';
import { getEntityClass } from './entityClasses.ts';

export class OrthographicProjection extends Entity {
  declare readonly raw: OrthographicProjectionRaw;

  constructor(raw: OrthographicProjectionRaw) {
    super(raw);
  }

  static create(opts: Readonly<OrthographicProjectionOptions>): OrthographicProjection {
    return new OrthographicProjection(createOrthographicProjection(opts));
  }

  static override from(raw: OrthographicProjectionRaw): OrthographicProjection {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) {
      const Class = getEntityClass(raw.kind);
      return Class !== null && Class.prototype instanceof OrthographicProjection
        ? (new Class(raw) as OrthographicProjection)
        : new OrthographicProjection(raw);
    }
    if (wrapper instanceof OrthographicProjection) return wrapper;
    throw new TypeError('Cannot create OrthographicProjection: the entity already has a different wrapper');
  }

  get halfHeight(): number {
    return this.raw.halfHeight;
  }

  set halfHeight(value: number) {
    this.raw.halfHeight = value;
  }

  get halfWidth(): number {
    return this.raw.halfWidth;
  }

  set halfWidth(value: number) {
    this.raw.halfWidth = value;
  }

  get kind(): 'orthographic' {
    return this.raw.kind;
  }

  set kind(value: 'orthographic') {
    this.raw.kind = value;
  }

  getTexelSize(pixelWidth: number, pixelHeight: number): number {
    return getOrthographicProjectionTexelSize(this.raw, pixelWidth, pixelHeight);
  }
}
