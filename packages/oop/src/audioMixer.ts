import type { AudioDeviceHandle } from '@flighthq/host/contract';
import type {
  AudioChannel as AudioChannelRaw,
  AudioListener as AudioListenerRaw,
  AudioMixer as AudioMixerRaw,
  AudioMixerOptions,
  HostAudioMixerCapability,
} from '@flighthq/media/contract';
import {
  createAudioMixer,
  destroyAudioMixer,
  getAudioMixerActiveChannels,
  pauseAllAudioMixerChannels,
  resumeAllAudioMixerChannels,
  setAudioMixerMasterGain,
  setAudioMixerMasterMuted,
  stopAllAudioMixerChannels,
  updateAudioMixer,
} from '@flighthq/media/contract';

import type { AudioListener } from './audioListener.ts';
import { Entity, getEntityWrapperAs } from './entity.ts';

export class AudioMixer extends Entity {
  declare readonly raw: AudioMixerRaw;

  constructor(raw: AudioMixerRaw) {
    super(raw);
  }

  static create(
    hostAudioMixer: Readonly<HostAudioMixerCapability>,
    device: AudioDeviceHandle,
    options?: Readonly<AudioMixerOptions>,
  ): AudioMixer {
    return new AudioMixer(createAudioMixer(hostAudioMixer, device, options));
  }

  static override from(raw: AudioMixerRaw): AudioMixer {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) return new AudioMixer(raw);
    if (wrapper instanceof AudioMixer) return wrapper;
    throw new TypeError('Cannot create AudioMixer: the entity already has a different wrapper');
  }

  get activeChannels(): readonly AudioChannelRaw[] {
    return getAudioMixerActiveChannels(this.raw);
  }

  get masterGain(): number {
    return this.raw.masterGain;
  }

  set masterGain(value: number) {
    this.raw.masterGain = value;
  }

  get masterMuted(): boolean {
    return this.raw.masterMuted;
  }

  set masterMuted(value: boolean) {
    this.raw.masterMuted = value;
  }

  destroy(hostAudioMixer: Readonly<HostAudioMixerCapability>): void {
    destroyAudioMixer(hostAudioMixer, this.raw);
  }

  pauseAllChannels(): void {
    pauseAllAudioMixerChannels(this.raw);
  }

  resumeAllChannels(): void {
    resumeAllAudioMixerChannels(this.raw);
  }

  setMasterGain(hostAudioMixer: Readonly<HostAudioMixerCapability>, value: number): number {
    return setAudioMixerMasterGain(hostAudioMixer, this.raw, value);
  }

  setMasterMuted(hostAudioMixer: Readonly<HostAudioMixerCapability>, muted: boolean): boolean {
    return setAudioMixerMasterMuted(hostAudioMixer, this.raw, muted);
  }

  stopAllChannels(): void {
    stopAllAudioMixerChannels(this.raw);
  }

  /**
   * The explicit per-frame step: places the graph's listener as `listener`, positions every voice given an
   * emitter as that emitter now stands, makes voices whose emitter was taken away unpositioned, then runs
   * the host's own per-frame step. Nothing moves between calls. A voice that is not playing is skipped, and
   * a voice that replays on a new source is positioned on the next call. Returns false, positioning
   * nothing, when the host does not position sound (see `explainAudioMixerSpatial`) or the mixer is
   * destroyed.
   */
  update(
    hostAudioMixer: Readonly<HostAudioMixerCapability>,
    listener: AudioListener | Readonly<AudioListenerRaw>,
  ): boolean {
    return updateAudioMixer(hostAudioMixer, this.raw, listener instanceof Entity ? listener.raw : listener);
  }
}
