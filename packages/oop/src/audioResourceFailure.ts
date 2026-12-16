import type {
  AudioResourceFailure as AudioResourceFailureRaw,
  AudioResourceFailureKind,
} from '@flighthq/audio/contract';
import { createAudioResourceFailure } from '@flighthq/audio/contract';

import { Entity, getEntityWrapperAs } from './entity.ts';
import { getEntityClass } from './entityClasses.ts';

export class AudioResourceFailure extends Entity {
  declare readonly raw: AudioResourceFailureRaw;

  constructor(raw: AudioResourceFailureRaw) {
    super(raw);
  }

  static create(cause: unknown): AudioResourceFailure {
    return new AudioResourceFailure(createAudioResourceFailure(cause));
  }

  static override from(raw: AudioResourceFailureRaw): AudioResourceFailure {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) {
      const Class = getEntityClass(raw.kind);
      return Class !== null && Class.prototype instanceof AudioResourceFailure
        ? (new Class(raw) as AudioResourceFailure)
        : new AudioResourceFailure(raw);
    }
    if (wrapper instanceof AudioResourceFailure) return wrapper;
    throw new TypeError('Cannot create AudioResourceFailure: the entity already has a different wrapper');
  }

  get kind(): AudioResourceFailureKind {
    return this.raw.kind;
  }

  set kind(value: AudioResourceFailureKind) {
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
