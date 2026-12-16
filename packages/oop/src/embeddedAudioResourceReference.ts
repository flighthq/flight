import type {
  AudioResource as AudioResourceRaw,
  AudioResourceFailure as AudioResourceFailureRaw,
  EmbeddedAudioResourceReference as EmbeddedAudioResourceReferenceRaw,
} from '@flighthq/audio/contract';
import { createEmbeddedAudioResourceReference } from '@flighthq/audio/contract';
import type { ResourceResolutionState } from '@flighthq/resource/contract';

import { AudioResource } from './audioResource.ts';
import { AudioResourceFailure } from './audioResourceFailure.ts';
import { Entity, getEntityWrapperAs } from './entity.ts';
import { getEntityClass } from './entityClasses.ts';

export class EmbeddedAudioResourceReference extends Entity {
  declare readonly raw: EmbeddedAudioResourceReferenceRaw;

  constructor(raw: EmbeddedAudioResourceReferenceRaw) {
    super(raw);
  }

  static create(bytes: Uint8Array, mimeType?: string | null, name?: string | null): EmbeddedAudioResourceReference {
    return new EmbeddedAudioResourceReference(createEmbeddedAudioResourceReference(bytes, mimeType, name));
  }

  static override from(raw: EmbeddedAudioResourceReferenceRaw): EmbeddedAudioResourceReference {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) {
      const Class = getEntityClass(raw.kind);
      return Class !== null && Class.prototype instanceof EmbeddedAudioResourceReference
        ? (new Class(raw) as EmbeddedAudioResourceReference)
        : new EmbeddedAudioResourceReference(raw);
    }
    if (wrapper instanceof EmbeddedAudioResourceReference) return wrapper;
    throw new TypeError('Cannot create EmbeddedAudioResourceReference: the entity already has a different wrapper');
  }

  get bytes(): Uint8Array {
    return this.raw.bytes;
  }

  set bytes(value: Uint8Array) {
    this.raw.bytes = value;
  }

  get failure(): AudioResourceFailure | null {
    const raw = this.raw.failure;
    return raw === null || raw === undefined ? raw : AudioResourceFailure.from(raw);
  }

  set failure(value: AudioResourceFailure | AudioResourceFailureRaw | null) {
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

  get name(): string | null {
    return this.raw.name;
  }

  set name(value: string | null) {
    this.raw.name = value;
  }

  get resource(): AudioResource {
    const raw = this.raw.resource;
    return AudioResource.from(raw);
  }

  set resource(value: AudioResource | AudioResourceRaw) {
    this.raw.resource = value instanceof Entity ? value.raw : value;
  }

  get state(): ResourceResolutionState {
    return this.raw.state;
  }

  set state(value: ResourceResolutionState) {
    this.raw.state = value;
  }
}
