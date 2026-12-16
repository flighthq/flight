import type { AudioBuffer as AudioBufferRaw } from '@flighthq/audio/contract';
import { copyToAudioBufferChannel, createAudioBuffer } from '@flighthq/audio/contract';

import { Entity, getEntityWrapperAs } from './entity.ts';

export class AudioBuffer extends Entity {
  declare readonly raw: AudioBufferRaw;

  constructor(raw: AudioBufferRaw) {
    super(raw);
  }

  static create(length: number, numberOfChannels: number, sampleRate: number): AudioBuffer {
    return new AudioBuffer(createAudioBuffer(length, numberOfChannels, sampleRate));
  }

  static override from(raw: AudioBufferRaw): AudioBuffer {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) return new AudioBuffer(raw);
    if (wrapper instanceof AudioBuffer) return wrapper;
    throw new TypeError('Cannot create AudioBuffer: the entity already has a different wrapper');
  }

  get channels(): Float32Array[] {
    return this.raw.channels;
  }

  set channels(value: Float32Array[]) {
    this.raw.channels = value;
  }

  get length(): number {
    return this.raw.length;
  }

  set length(value: number) {
    this.raw.length = value;
  }

  get sampleRate(): number {
    return this.raw.sampleRate;
  }

  set sampleRate(value: number) {
    this.raw.sampleRate = value;
  }

  copyToChannel(source: Readonly<Float32Array>, channel: number): void {
    copyToAudioBufferChannel(this.raw, source, channel);
  }
}
