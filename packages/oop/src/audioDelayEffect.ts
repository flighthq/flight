import type { AudioDelayEffect as AudioDelayEffectRaw } from '@flighthq/audio-effects/contract';
import { createAudioDelayEffect } from '@flighthq/audio-effects/contract';

import { Entity, getEntityWrapperAs } from './entity.ts';
import { getEntityClass } from './entityClasses.ts';

export class AudioDelayEffect extends Entity {
  declare readonly raw: AudioDelayEffectRaw;

  constructor(raw: AudioDelayEffectRaw = createAudioDelayEffect()) {
    super(raw);
  }

  static create(): AudioDelayEffect {
    return new AudioDelayEffect(createAudioDelayEffect());
  }

  static override from(raw: AudioDelayEffectRaw): AudioDelayEffect {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) {
      const Class = getEntityClass(raw.kind);
      return Class !== null && Class.prototype instanceof AudioDelayEffect
        ? (new Class(raw) as AudioDelayEffect)
        : new AudioDelayEffect(raw);
    }
    if (wrapper instanceof AudioDelayEffect) return wrapper;
    throw new TypeError('Cannot create AudioDelayEffect: the entity already has a different wrapper');
  }

  get damping(): number {
    return this.raw.damping;
  }

  set damping(value: number) {
    this.raw.damping = value;
  }

  get delayTime(): number {
    return this.raw.delayTime;
  }

  set delayTime(value: number) {
    this.raw.delayTime = value;
  }

  get feedback(): number {
    return this.raw.feedback;
  }

  set feedback(value: number) {
    this.raw.feedback = value;
  }

  get kind(): string {
    return this.raw.kind;
  }

  set kind(value: string) {
    this.raw.kind = value;
  }

  get leftDelayTime(): number {
    return this.raw.leftDelayTime;
  }

  set leftDelayTime(value: number) {
    this.raw.leftDelayTime = value;
  }

  get mix(): number {
    return this.raw.mix;
  }

  set mix(value: number) {
    this.raw.mix = value;
  }

  get rightDelayTime(): number {
    return this.raw.rightDelayTime;
  }

  set rightDelayTime(value: number) {
    this.raw.rightDelayTime = value;
  }
}
