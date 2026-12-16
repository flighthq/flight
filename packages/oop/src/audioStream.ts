import type { AudioEffect } from '@flighthq/audio-effects/contract';
import type { AudioChannelState } from '@flighthq/audio/contract';
import type { AudioDeviceHandle, AudioSourceHandle } from '@flighthq/host/contract';
import type {
  AudioBus as AudioBusRaw,
  AudioEmitter as AudioEmitterRaw,
  AudioMixer as AudioMixerRaw,
  AudioStream as AudioStreamRaw,
  HostAudioDeviceCapability,
  HostAudioMixerCapability,
  HostAudioStreamCapability,
} from '@flighthq/media/contract';
import {
  createAudioStream,
  destroyAudioStream,
  getAudioStreamEffects,
  getAudioStreamPendingLength,
  getAudioStreamPosition,
  getAudioStreamSourceHandle,
  isAudioStreamPlaying,
  pauseAudioStream,
  playAudioStream,
  queueAudioStreamSamples,
  resumeAudioStream,
  routeAudioStreamToMixerBus,
  setAudioStreamEffects,
  setAudioStreamEmitter,
  setAudioStreamGain,
  setAudioStreamLowWaterLength,
  setAudioStreamMuted,
  setAudioStreamPan,
  setAudioStreamSend,
  unrouteAudioStreamFromMixerBus,
} from '@flighthq/media/contract';
import type { Signal } from '@flighthq/signals/contract';

import type { AudioBus } from './audioBus.ts';
import type { AudioEmitter } from './audioEmitter.ts';
import type { AudioMixer } from './audioMixer.ts';
import { Entity, getEntityWrapperAs } from './entity.ts';

export class AudioStream extends Entity {
  declare readonly raw: AudioStreamRaw;

  constructor(raw: AudioStreamRaw) {
    super(raw);
  }

  static create(channels: number, sampleRate: number): AudioStream {
    return new AudioStream(createAudioStream(channels, sampleRate));
  }

  static override from(raw: AudioStreamRaw): AudioStream {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) return new AudioStream(raw);
    if (wrapper instanceof AudioStream) return wrapper;
    throw new TypeError('Cannot create AudioStream: the entity already has a different wrapper');
  }

  get channels(): number {
    return this.raw.channels;
  }

  /** The stream's ordered effect chain, as last set by `setAudioStreamEffects`. */
  get effects(): Readonly<AudioEffect>[] {
    return getAudioStreamEffects(this.raw);
  }

  get gain(): number {
    return this.raw.gain;
  }

  set gain(value: number) {
    this.raw.gain = value;
  }

  get lowWaterLength(): number {
    return this.raw.lowWaterLength;
  }

  set lowWaterLength(value: number) {
    this.raw.lowWaterLength = value;
  }

  get muted(): boolean {
    return this.raw.muted;
  }

  set muted(value: boolean) {
    this.raw.muted = value;
  }

  get onNeedsSamples(): Signal<void> {
    return this.raw.onNeedsSamples;
  }

  get pan(): number {
    return this.raw.pan;
  }

  set pan(value: number) {
    this.raw.pan = value;
  }

  get pendingLength(): number {
    return getAudioStreamPendingLength(this.raw);
  }

  get position(): number {
    return getAudioStreamPosition(this.raw);
  }

  get sampleRate(): number {
    return this.raw.sampleRate;
  }

  get sourceHandle(): AudioSourceHandle {
    return getAudioStreamSourceHandle(this.raw);
  }

  get state(): AudioChannelState {
    return this.raw.state;
  }

  set state(value: AudioChannelState) {
    this.raw.state = value;
  }

  destroy(): void {
    destroyAudioStream(this.raw);
  }

  isPlaying(): boolean {
    return isAudioStreamPlaying(this.raw);
  }

  pause(): void {
    pauseAudioStream(this.raw);
  }

  play(
    hostAudioDevice: Readonly<HostAudioDeviceCapability>,
    hostAudioStream: Readonly<HostAudioStreamCapability>,
    device: AudioDeviceHandle,
  ): boolean {
    return playAudioStream(hostAudioDevice, hostAudioStream, device, this.raw);
  }

  queueSamples(samples: ArrayLike<number>): boolean {
    return queueAudioStreamSamples(this.raw, samples);
  }

  resume(): void {
    resumeAudioStream(this.raw);
  }

  routeToMixerBus(
    hostAudioMixer: Readonly<HostAudioMixerCapability>,
    mixer: AudioMixer | Readonly<AudioMixerRaw>,
    bus: AudioBus | AudioBusRaw,
  ): void {
    routeAudioStreamToMixerBus(
      hostAudioMixer,
      mixer instanceof Entity ? mixer.raw : mixer,
      this.raw,
      bus instanceof Entity ? bus.raw : bus,
    );
  }

  /**
   * Replaces the ordered effect chain the stream applies before its gain and pan, on its playing source and on
   * every source it later plays on, as `setAudioChannelEffects` does for a channel. Returns whether the host
   * applies effects on voices; a stopped stream keeps the chain for its next play and returns false.
   */
  setEffects(effects: readonly Readonly<AudioEffect>[]): boolean {
    return setAudioStreamEffects(this.raw, effects);
  }

  /**
   * Gives `stream` an emitter, or takes it away with `null`, from the next `updateAudioMixer` on, as
   * `setAudioChannelEmitter` does for a channel.
   */
  setEmitter(
    mixer: AudioMixer | Readonly<AudioMixerRaw>,
    emitter: AudioEmitter | Readonly<AudioEmitterRaw> | null,
  ): void {
    setAudioStreamEmitter(
      mixer instanceof Entity ? mixer.raw : mixer,
      this.raw,
      emitter instanceof Entity ? emitter.raw : emitter,
    );
  }

  setGain(value: number): number {
    return setAudioStreamGain(this.raw, value);
  }

  setLowWaterLength(value: number): number {
    return setAudioStreamLowWaterLength(this.raw, value);
  }

  setMuted(value: boolean): boolean {
    return setAudioStreamMuted(this.raw, value);
  }

  setPan(value: number): number {
    return setAudioStreamPan(this.raw, value);
  }

  /** Sends the stream's current source to a bus. Zero removes the tap. New sources start without sends. */
  setSend(
    hostAudioMixer: Readonly<HostAudioMixerCapability>,
    mixer: AudioMixer | Readonly<AudioMixerRaw>,
    target: AudioBus | AudioBusRaw,
    gain: number,
  ): boolean {
    return setAudioStreamSend(
      hostAudioMixer,
      mixer instanceof Entity ? mixer.raw : mixer,
      this.raw,
      target instanceof Entity ? target.raw : target,
      gain,
    );
  }

  unrouteFromMixerBus(
    hostAudioMixer: Readonly<HostAudioMixerCapability>,
    mixer: AudioMixer | Readonly<AudioMixerRaw>,
  ): void {
    unrouteAudioStreamFromMixerBus(hostAudioMixer, mixer instanceof Entity ? mixer.raw : mixer, this.raw);
  }
}
