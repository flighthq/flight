import type { AudioEffect } from '@flighthq/audio-effects/contract';
import type { AudioChannelState, AudioResource as AudioResourceRaw } from '@flighthq/audio/contract';
import type { AudioSourceHandle } from '@flighthq/host/contract';
import type {
  AudioBus as AudioBusRaw,
  AudioChannel as AudioChannelRaw,
  AudioEmitter as AudioEmitterRaw,
  AudioMixer as AudioMixerRaw,
  HostAudioDeviceCapability,
  HostAudioMixerCapability,
  MediaChannelSignals,
} from '@flighthq/media/contract';
import {
  clearAudioChannelLoopRegion,
  destroyAudioChannel,
  enableAudioChannelSignals,
  fadeAudioChannelGain,
  getAudioChannelCurrentTime,
  getAudioChannelDuration,
  getAudioChannelEffects,
  getAudioChannelSignals,
  getAudioChannelSourceHandle,
  isAudioChannelMuted,
  isAudioChannelPlaying,
  pauseAudioChannel,
  resumeAudioChannel,
  routeAudioChannelToMixerBus,
  setAudioChannelCurrentTime,
  setAudioChannelEffects,
  setAudioChannelEmitter,
  setAudioChannelGain,
  setAudioChannelLoopRegion,
  setAudioChannelMuted,
  setAudioChannelPan,
  setAudioChannelPlaybackRate,
  setAudioChannelSend,
  stopAudioChannel,
  unrouteAudioChannelFromMixerBus,
} from '@flighthq/media/contract';
import type { Signal } from '@flighthq/signals/contract';

import type { AudioBus } from './audioBus.ts';
import type { AudioEmitter } from './audioEmitter.ts';
import type { AudioMixer } from './audioMixer.ts';
import { AudioResource } from './audioResource.ts';
import { Entity, getEntityWrapperAs } from './entity.ts';

export class AudioChannel extends Entity {
  declare readonly raw: AudioChannelRaw;

  constructor(raw: AudioChannelRaw) {
    super(raw);
  }

  static override from(raw: AudioChannelRaw): AudioChannel {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) return new AudioChannel(raw);
    if (wrapper instanceof AudioChannel) return wrapper;
    throw new TypeError('Cannot create AudioChannel: the entity already has a different wrapper');
  }

  get currentTime(): number {
    return this.raw.currentTime;
  }

  set currentTime(value: number) {
    this.raw.currentTime = value;
  }

  get duration(): number {
    return getAudioChannelDuration(this.raw);
  }

  /** The channel's ordered effect chain, as last set by `setAudioChannelEffects`. */
  get effects(): Readonly<AudioEffect>[] {
    return getAudioChannelEffects(this.raw);
  }

  get gain(): number {
    return this.raw.gain;
  }

  set gain(value: number) {
    this.raw.gain = value;
  }

  get length(): number {
    return this.raw.length;
  }

  set length(value: number) {
    this.raw.length = value;
  }

  get loopEnd(): number {
    return this.raw.loopEnd;
  }

  set loopEnd(value: number) {
    this.raw.loopEnd = value;
  }

  get loops(): number {
    return this.raw.loops;
  }

  set loops(value: number) {
    this.raw.loops = value;
  }

  get loopStart(): number {
    return this.raw.loopStart;
  }

  set loopStart(value: number) {
    this.raw.loopStart = value;
  }

  get muted(): boolean {
    return this.raw.muted;
  }

  set muted(value: boolean) {
    this.raw.muted = value;
  }

  get onComplete(): Signal<void> {
    return this.raw.onComplete;
  }

  set onComplete(value: Signal<void>) {
    this.raw.onComplete = value;
  }

  get pan(): number {
    return this.raw.pan;
  }

  set pan(value: number) {
    this.raw.pan = value;
  }

  get playbackRate(): number {
    return this.raw.playbackRate;
  }

  set playbackRate(value: number) {
    this.raw.playbackRate = value;
  }

  get signals(): MediaChannelSignals | null {
    return getAudioChannelSignals(this.raw);
  }

  get source(): AudioResource {
    const raw = this.raw.source;
    return AudioResource.from(raw);
  }

  set source(value: AudioResource | AudioResourceRaw) {
    this.raw.source = value instanceof Entity ? value.raw : value;
  }

  get sourceHandle(): AudioSourceHandle {
    return getAudioChannelSourceHandle(this.raw);
  }

  get state(): AudioChannelState {
    return this.raw.state;
  }

  set state(value: AudioChannelState) {
    this.raw.state = value;
  }

  clearLoopRegion(): void {
    clearAudioChannelLoopRegion(this.raw);
  }

  destroy(): void {
    destroyAudioChannel(this.raw);
  }

  enableSignals(): MediaChannelSignals {
    return enableAudioChannelSignals(this.raw);
  }

  fadeGain(hostAudioDevice: Readonly<HostAudioDeviceCapability>, targetGain: number, durationMs: number): void {
    fadeAudioChannelGain(hostAudioDevice, this.raw, targetGain, durationMs);
  }

  getCurrentTime(): number {
    return getAudioChannelCurrentTime(this.raw);
  }

  isMuted(): boolean {
    return isAudioChannelMuted(this.raw);
  }

  isPlaying(): boolean {
    return isAudioChannelPlaying(this.raw);
  }

  pause(): void {
    pauseAudioChannel(this.raw);
  }

  resume(): void {
    resumeAudioChannel(this.raw);
  }

  routeToMixerBus(
    hostAudioMixer: Readonly<HostAudioMixerCapability>,
    mixer: AudioMixer | Readonly<AudioMixerRaw>,
    bus: AudioBus | AudioBusRaw,
  ): void {
    routeAudioChannelToMixerBus(
      hostAudioMixer,
      mixer instanceof Entity ? mixer.raw : mixer,
      this.raw,
      bus instanceof Entity ? bus.raw : bus,
    );
  }

  setCurrentTime(value: number): number {
    return setAudioChannelCurrentTime(this.raw, value);
  }

  /**
   * Replaces the ordered effect chain the channel applies before its gain and pan, now on its playing source
   * and on every source it later plays on. The descriptors are shared, not copied: a change to one reaches
   * the engine the next time the chain is set. Returns whether the host applies effects on voices; effects of
   * a kind it has no handler for are left out, which `explainAudioDeviceEffect` reports. The chain is kept
   * either way.
   */
  setEffects(effects: readonly Readonly<AudioEffect>[]): boolean {
    return setAudioChannelEffects(this.raw, effects);
  }

  /**
   * Gives `channel` an emitter, or takes it away with `null`, from the next `updateAudioMixer` on. The
   * emitter is shared, not copied, so moving it moves the channel on every later update; the channel need
   * not be routed. Does nothing when the mixer is destroyed.
   */
  setEmitter(
    mixer: AudioMixer | Readonly<AudioMixerRaw>,
    emitter: AudioEmitter | Readonly<AudioEmitterRaw> | null,
  ): void {
    setAudioChannelEmitter(
      mixer instanceof Entity ? mixer.raw : mixer,
      this.raw,
      emitter instanceof Entity ? emitter.raw : emitter,
    );
  }

  setGain(value: number): number {
    return setAudioChannelGain(this.raw, value);
  }

  setLoopRegion(startMs: number, endMs: number): boolean {
    return setAudioChannelLoopRegion(this.raw, startMs, endMs);
  }

  setMuted(value: boolean): boolean {
    return setAudioChannelMuted(this.raw, value);
  }

  setPan(value: number): number {
    return setAudioChannelPan(this.raw, value);
  }

  setPlaybackRate(value: number): number {
    return setAudioChannelPlaybackRate(this.raw, value);
  }

  /** Sends the channel's current source to a bus. Zero removes the tap. New sources start without sends. */
  setSend(
    hostAudioMixer: Readonly<HostAudioMixerCapability>,
    mixer: AudioMixer | Readonly<AudioMixerRaw>,
    target: AudioBus | AudioBusRaw,
    gain: number,
  ): boolean {
    return setAudioChannelSend(
      hostAudioMixer,
      mixer instanceof Entity ? mixer.raw : mixer,
      this.raw,
      target instanceof Entity ? target.raw : target,
      gain,
    );
  }

  stop(): void {
    stopAudioChannel(this.raw);
  }

  unrouteFromMixerBus(
    hostAudioMixer: Readonly<HostAudioMixerCapability>,
    mixer: AudioMixer | Readonly<AudioMixerRaw>,
  ): void {
    unrouteAudioChannelFromMixerBus(hostAudioMixer, mixer instanceof Entity ? mixer.raw : mixer, this.raw);
  }
}
