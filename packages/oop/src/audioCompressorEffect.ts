import type { AudioCompressorEffect as AudioCompressorEffectRaw } from '@flighthq/audio-effects/contract';
import { createAudioCompressorEffect } from '@flighthq/audio-effects/contract';

import { Entity, getEntityWrapperAs } from './entity.ts';
import { getEntityClass } from './entityClasses.ts';

export class AudioCompressorEffect extends Entity {
  declare readonly raw: AudioCompressorEffectRaw;

  constructor(raw: AudioCompressorEffectRaw = createAudioCompressorEffect()) {
    super(raw);
  }

  static create(): AudioCompressorEffect {
    return new AudioCompressorEffect(createAudioCompressorEffect());
  }

  static override from(raw: AudioCompressorEffectRaw): AudioCompressorEffect {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) {
      const Class = getEntityClass(raw.kind);
      return Class !== null && Class.prototype instanceof AudioCompressorEffect
        ? (new Class(raw) as AudioCompressorEffect)
        : new AudioCompressorEffect(raw);
    }
    if (wrapper instanceof AudioCompressorEffect) return wrapper;
    throw new TypeError('Cannot create AudioCompressorEffect: the entity already has a different wrapper');
  }

  get attack(): number {
    return this.raw.attack;
  }

  set attack(value: number) {
    this.raw.attack = value;
  }

  get kind(): string {
    return this.raw.kind;
  }

  set kind(value: string) {
    this.raw.kind = value;
  }

  get knee(): number {
    return this.raw.knee;
  }

  set knee(value: number) {
    this.raw.knee = value;
  }

  get ratio(): number {
    return this.raw.ratio;
  }

  set ratio(value: number) {
    this.raw.ratio = value;
  }

  get release(): number {
    return this.raw.release;
  }

  set release(value: number) {
    this.raw.release = value;
  }

  get threshold(): number {
    return this.raw.threshold;
  }

  set threshold(value: number) {
    this.raw.threshold = value;
  }
}
