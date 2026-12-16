import type {
  ExternalImageResourceReference as ExternalImageResourceReferenceRaw,
  ImageResourceFailure as ImageResourceFailureRaw,
} from '@flighthq/image/contract';
import { createExternalImageResourceReference } from '@flighthq/image/contract';
import type { ResourceResolutionState } from '@flighthq/resource/contract';
import type { Texture } from '@flighthq/texture/contract';

import { Entity, getEntityWrapperAs } from './entity.ts';
import { getEntityClass } from './entityClasses.ts';
import { ImageResourceFailure } from './imageResourceFailure.ts';

export class ExternalImageResourceReference extends Entity {
  declare readonly raw: ExternalImageResourceReferenceRaw;

  constructor(raw: ExternalImageResourceReferenceRaw) {
    super(raw);
  }

  static create(uri: string, basePath?: string | null): ExternalImageResourceReference {
    return new ExternalImageResourceReference(createExternalImageResourceReference(uri, basePath));
  }

  static override from(raw: ExternalImageResourceReferenceRaw): ExternalImageResourceReference {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) {
      const Class = getEntityClass(raw.kind);
      return Class !== null && Class.prototype instanceof ExternalImageResourceReference
        ? (new Class(raw) as ExternalImageResourceReference)
        : new ExternalImageResourceReference(raw);
    }
    if (wrapper instanceof ExternalImageResourceReference) return wrapper;
    throw new TypeError('Cannot create ExternalImageResourceReference: the entity already has a different wrapper');
  }

  get basePath(): string | null {
    return this.raw.basePath;
  }

  set basePath(value: string | null) {
    this.raw.basePath = value;
  }

  get failure(): ImageResourceFailure | null {
    const raw = this.raw.failure;
    return raw === null || raw === undefined ? raw : ImageResourceFailure.from(raw);
  }

  set failure(value: ImageResourceFailure | ImageResourceFailureRaw | null) {
    this.raw.failure = value instanceof Entity ? value.raw : value;
  }

  get kind(): 'External' {
    return this.raw.kind;
  }

  set kind(value: 'External') {
    this.raw.kind = value;
  }

  get mimeType(): string | null {
    return this.raw.mimeType;
  }

  set mimeType(value: string | null) {
    this.raw.mimeType = value;
  }

  get state(): ResourceResolutionState {
    return this.raw.state;
  }

  set state(value: ResourceResolutionState) {
    this.raw.state = value;
  }

  get textures(): Texture[] | undefined {
    return this.raw.textures;
  }

  set textures(value: Texture[] | undefined) {
    this.raw.textures = value;
  }

  get uri(): string {
    return this.raw.uri;
  }

  set uri(value: string) {
    this.raw.uri = value;
  }
}
