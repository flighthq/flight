import type {
  ImageResourceFailure as ImageResourceFailureRaw,
  ImageResourceFailureKind,
} from '@flighthq/image/contract';
import { createImageResourceFailure } from '@flighthq/image/contract';

import { Entity, getEntityWrapperAs } from './entity.ts';
import { getEntityClass } from './entityClasses.ts';

export class ImageResourceFailure extends Entity {
  declare readonly raw: ImageResourceFailureRaw;

  constructor(raw: ImageResourceFailureRaw) {
    super(raw);
  }

  static create(cause: unknown): ImageResourceFailure {
    return new ImageResourceFailure(createImageResourceFailure(cause));
  }

  static override from(raw: ImageResourceFailureRaw): ImageResourceFailure {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) {
      const Class = getEntityClass(raw.kind);
      return Class !== null && Class.prototype instanceof ImageResourceFailure
        ? (new Class(raw) as ImageResourceFailure)
        : new ImageResourceFailure(raw);
    }
    if (wrapper instanceof ImageResourceFailure) return wrapper;
    throw new TypeError('Cannot create ImageResourceFailure: the entity already has a different wrapper');
  }

  get kind(): ImageResourceFailureKind {
    return this.raw.kind;
  }

  set kind(value: ImageResourceFailureKind) {
    this.raw.kind = value;
  }

  get message(): string {
    return this.raw.message;
  }

  set message(value: string) {
    this.raw.message = value;
  }

  get name(): string | null {
    return this.raw.name;
  }

  set name(value: string | null) {
    this.raw.name = value;
  }
}
