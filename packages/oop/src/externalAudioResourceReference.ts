import type {
  AudioResource as AudioResourceRaw,
  AudioResourceFailure as AudioResourceFailureRaw,
  ExternalAudioResourceReference as ExternalAudioResourceReferenceRaw,
} from '@flighthq/audio/contract';
import { createExternalAudioResourceReference } from '@flighthq/audio/contract';
import type { ResourceResolutionState } from '@flighthq/resource/contract';

import { AudioResource } from './audioResource.ts';
import { AudioResourceFailure } from './audioResourceFailure.ts';
import { Entity, getEntityWrapperAs } from './entity.ts';
import { getEntityClass } from './entityClasses.ts';

export class ExternalAudioResourceReference extends Entity {
  declare readonly raw: ExternalAudioResourceReferenceRaw;

  constructor(raw: ExternalAudioResourceReferenceRaw) {
    super(raw);
  }

  static create(
    uri: string,
    basePath?: string | null,
    mimeType?: string | null,
    name?: string | null,
  ): ExternalAudioResourceReference {
    return new ExternalAudioResourceReference(createExternalAudioResourceReference(uri, basePath, mimeType, name));
  }

  static override from(raw: ExternalAudioResourceReferenceRaw): ExternalAudioResourceReference {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) {
      const Class = getEntityClass(raw.kind);
      return Class !== null && Class.prototype instanceof ExternalAudioResourceReference
        ? (new Class(raw) as ExternalAudioResourceReference)
        : new ExternalAudioResourceReference(raw);
    }
    if (wrapper instanceof ExternalAudioResourceReference) return wrapper;
    throw new TypeError('Cannot create ExternalAudioResourceReference: the entity already has a different wrapper');
  }

  get basePath(): string | null {
    return this.raw.basePath;
  }

  set basePath(value: string | null) {
    this.raw.basePath = value;
  }

  get failure(): AudioResourceFailure | null {
    const raw = this.raw.failure;
    return raw === null || raw === undefined ? raw : AudioResourceFailure.from(raw);
  }

  set failure(value: AudioResourceFailure | AudioResourceFailureRaw | null) {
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

  get uri(): string {
    return this.raw.uri;
  }

  set uri(value: string) {
    this.raw.uri = value;
  }
}
