import type { AudioReverbEffect as AudioReverbEffectRaw } from '@flighthq/audio-effects/contract';
import { createAudioReverbEffect } from '@flighthq/audio-effects/contract';

import { Entity, getEntityWrapperAs } from './entity.ts';
import { getEntityClass } from './entityClasses.ts';

export class AudioReverbEffect extends Entity {
  declare readonly raw: AudioReverbEffectRaw;

  constructor(raw: AudioReverbEffectRaw = createAudioReverbEffect()) {
    super(raw);
  }

  static create(): AudioReverbEffect {
    return new AudioReverbEffect(createAudioReverbEffect());
  }

  static override from(raw: AudioReverbEffectRaw): AudioReverbEffect {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) {
      const Class = getEntityClass(raw.kind);
      return Class !== null && Class.prototype instanceof AudioReverbEffect
        ? (new Class(raw) as AudioReverbEffect)
        : new AudioReverbEffect(raw);
    }
    if (wrapper instanceof AudioReverbEffect) return wrapper;
    throw new TypeError('Cannot create AudioReverbEffect: the entity already has a different wrapper');
  }

  get damping(): number {
    return this.raw.damping;
  }

  set damping(value: number) {
    this.raw.damping = value;
  }

  get decayTime(): number {
    return this.raw.decayTime;
  }

  set decayTime(value: number) {
    this.raw.decayTime = value;
  }

  get kind(): string {
    return this.raw.kind;
  }

  set kind(value: string) {
    this.raw.kind = value;
  }

  get mix(): number {
    return this.raw.mix;
  }

  set mix(value: number) {
    this.raw.mix = value;
  }

  get preDelay(): number {
    return this.raw.preDelay;
  }

  set preDelay(value: number) {
    this.raw.preDelay = value;
  }
}
