import type {
  EmbeddedImageResourceReference as EmbeddedImageResourceReferenceRaw,
  ImageBitmapComposition,
  ImageResourceFailure as ImageResourceFailureRaw,
} from '@flighthq/image/contract';
import { createEmbeddedImageResourceReference } from '@flighthq/image/contract';
import type { ResourceResolutionState } from '@flighthq/resource/contract';
import type { AlphaType, Texture } from '@flighthq/texture/contract';

import { Entity, getEntityWrapperAs } from './entity.ts';
import { getEntityClass } from './entityClasses.ts';
import { ImageResourceFailure } from './imageResourceFailure.ts';

export class EmbeddedImageResourceReference extends Entity {
  declare readonly raw: EmbeddedImageResourceReferenceRaw;

  constructor(raw: EmbeddedImageResourceReferenceRaw) {
    super(raw);
  }

  static create(bytes: Uint8Array, mimeType?: string | null, alphaType?: AlphaType): EmbeddedImageResourceReference {
    return new EmbeddedImageResourceReference(createEmbeddedImageResourceReference(bytes, mimeType, alphaType));
  }

  static override from(raw: EmbeddedImageResourceReferenceRaw): EmbeddedImageResourceReference {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) {
      const Class = getEntityClass(raw.kind);
      return Class !== null && Class.prototype instanceof EmbeddedImageResourceReference
        ? (new Class(raw) as EmbeddedImageResourceReference)
        : new EmbeddedImageResourceReference(raw);
    }
    if (wrapper instanceof EmbeddedImageResourceReference) return wrapper;
    throw new TypeError('Cannot create EmbeddedImageResourceReference: the entity already has a different wrapper');
  }

  get alphaType(): AlphaType {
    return this.raw.alphaType;
  }

  set alphaType(value: AlphaType) {
    this.raw.alphaType = value;
  }

  get bitmapComposition(): ImageBitmapComposition | undefined {
    return this.raw.bitmapComposition;
  }

  set bitmapComposition(value: ImageBitmapComposition | undefined) {
    this.raw.bitmapComposition = value;
  }

  get bytes(): Uint8Array {
    return this.raw.bytes;
  }

  set bytes(value: Uint8Array) {
    this.raw.bytes = value;
  }

  get failure(): ImageResourceFailure | null {
    const raw = this.raw.failure;
    return raw === null || raw === undefined ? raw : ImageResourceFailure.from(raw);
  }

  set failure(value: ImageResourceFailure | ImageResourceFailureRaw | null) {
    this.raw.failure = value instanceof Entity ? value.raw : value;
  }

  get kind(): 'Embedded' {
    return this.raw.kind;
  }

  set kind(value: 'Embedded') {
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
}
