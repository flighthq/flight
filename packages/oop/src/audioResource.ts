import type { AudioBuffer as AudioBufferRaw, AudioResource as AudioResourceRaw } from '@flighthq/audio/contract';
import {
  cloneAudioResource,
  createAudioResource,
  createAudioResourceFromSamples,
  disposeAudioResource,
  getAudioResourceByteSize,
  getAudioResourceChannelCount,
  getAudioResourceChannelData,
  getAudioResourceDuration,
  getAudioResourceSampleRate,
  hasAudioResourceBuffer,
  isAudioResourceEmpty,
} from '@flighthq/audio/contract';

import { AudioBuffer } from './audioBuffer.ts';
import { Entity, getEntityWrapperAs } from './entity.ts';

export class AudioResource extends Entity {
  declare readonly raw: AudioResourceRaw;

  constructor(raw: AudioResourceRaw = createAudioResource()) {
    super(raw);
  }

  static create(buffer?: AudioBuffer | AudioBufferRaw): AudioResource {
    return new AudioResource(createAudioResource(buffer instanceof Entity ? buffer.raw : buffer));
  }

  static createFromSamples(channels: readonly Float32Array[], sampleRate: number): AudioResource {
    return AudioResource.from(createAudioResourceFromSamples(channels, sampleRate));
  }

  static override from(raw: AudioResourceRaw): AudioResource {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) return new AudioResource(raw);
    if (wrapper instanceof AudioResource) return wrapper;
    throw new TypeError('Cannot create AudioResource: the entity already has a different wrapper');
  }

  get buffer(): AudioBuffer | null {
    const raw = this.raw.buffer;
    return raw === null || raw === undefined ? raw : AudioBuffer.from(raw);
  }

  set buffer(value: AudioBuffer | AudioBufferRaw | null) {
    this.raw.buffer = value instanceof Entity ? value.raw : value;
  }

  get byteSize(): number {
    return getAudioResourceByteSize(this.raw);
  }

  get channelCount(): number {
    return getAudioResourceChannelCount(this.raw);
  }

  get duration(): number {
    return getAudioResourceDuration(this.raw);
  }

  get sampleRate(): number {
    return getAudioResourceSampleRate(this.raw);
  }

  clone(): AudioResource {
    return AudioResource.from(cloneAudioResource(this.raw));
  }

  dispose(): void {
    disposeAudioResource(this.raw);
  }

  getChannelData(channel: number): Float32Array | null {
    return getAudioResourceChannelData(this.raw, channel);
  }

  hasBuffer(): boolean {
    return hasAudioResourceBuffer(this.raw);
  }

  isEmpty(): boolean {
    return isAudioResourceEmpty(this.raw);
  }
}
