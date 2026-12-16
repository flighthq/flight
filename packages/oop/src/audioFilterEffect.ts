import type { AudioFilterEffect as AudioFilterEffectRaw, AudioFilterType } from '@flighthq/audio-effects/contract';
import { createAudioFilterEffect } from '@flighthq/audio-effects/contract';

import { Entity, getEntityWrapperAs } from './entity.ts';
import { getEntityClass } from './entityClasses.ts';

export class AudioFilterEffect extends Entity {
  declare readonly raw: AudioFilterEffectRaw;

  constructor(raw: AudioFilterEffectRaw = createAudioFilterEffect()) {
    super(raw);
  }

  static create(): AudioFilterEffect {
    return new AudioFilterEffect(createAudioFilterEffect());
  }

  static override from(raw: AudioFilterEffectRaw): AudioFilterEffect {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) {
      const Class = getEntityClass(raw.kind);
      return Class !== null && Class.prototype instanceof AudioFilterEffect
        ? (new Class(raw) as AudioFilterEffect)
        : new AudioFilterEffect(raw);
    }
    if (wrapper instanceof AudioFilterEffect) return wrapper;
    throw new TypeError('Cannot create AudioFilterEffect: the entity already has a different wrapper');
  }

  get filterType(): AudioFilterType {
    return this.raw.filterType;
  }

  set filterType(value: AudioFilterType) {
    this.raw.filterType = value;
  }

  get frequency(): number {
    return this.raw.frequency;
  }

  set frequency(value: number) {
    this.raw.frequency = value;
  }

  get gain(): number {
    return this.raw.gain;
  }

  set gain(value: number) {
    this.raw.gain = value;
  }

  get kind(): string {
    return this.raw.kind;
  }

  set kind(value: string) {
    this.raw.kind = value;
  }

  get q(): number {
    return this.raw.q;
  }

  set q(value: number) {
    this.raw.q = value;
  }
}
