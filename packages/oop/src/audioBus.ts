import type { AudioEffect } from '@flighthq/audio-effects/contract';
import type {
  AudioBus as AudioBusRaw,
  AudioBusOptions,
  AudioMixer as AudioMixerRaw,
  HostAudioMixerCapability,
} from '@flighthq/media/contract';
import {
  addAudioBusToMixer,
  createAudioBus,
  fadeAudioBusGain,
  getAudioBusEffects,
  routeAudioBusToMixerBus,
  setAudioBusEffects,
  setAudioBusGain,
  setAudioBusMuted,
  setAudioBusPan,
  setAudioBusSend,
  unrouteAudioBusFromMixerBus,
} from '@flighthq/media/contract';

import type { AudioMixer } from './audioMixer.ts';
import { Entity, getEntityWrapperAs } from './entity.ts';

export class AudioBus extends Entity {
  declare readonly raw: AudioBusRaw;

  constructor(raw: AudioBusRaw = createAudioBus()) {
    super(raw);
  }

  static create(options?: Readonly<AudioBusOptions>): AudioBus {
    return new AudioBus(createAudioBus(options));
  }

  static override from(raw: AudioBusRaw): AudioBus {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) return new AudioBus(raw);
    if (wrapper instanceof AudioBus) return wrapper;
    throw new TypeError('Cannot create AudioBus: the entity already has a different wrapper');
  }

  /** The bus's ordered effect chain, as last set by `setAudioBusEffects`. */
  get effects(): AudioEffect[] {
    return getAudioBusEffects(this.raw);
  }

  get gain(): number {
    return this.raw.gain;
  }

  set gain(value: number) {
    this.raw.gain = value;
  }

  get muted(): boolean {
    return this.raw.muted;
  }

  set muted(value: boolean) {
    this.raw.muted = value;
  }

  get name(): string {
    return this.raw.name;
  }

  set name(value: string) {
    this.raw.name = value;
  }

  get pan(): number {
    return this.raw.pan;
  }

  set pan(value: number) {
    this.raw.pan = value;
  }

  addToMixer(hostAudioMixer: Readonly<HostAudioMixerCapability>, mixer: AudioMixer | Readonly<AudioMixerRaw>): void {
    addAudioBusToMixer(hostAudioMixer, mixer instanceof Entity ? mixer.raw : mixer, this.raw);
  }

  fadeGain(
    hostAudioMixer: Readonly<HostAudioMixerCapability>,
    mixer: AudioMixer | Readonly<AudioMixerRaw>,
    targetGain: number,
    durationMs: number,
  ): void {
    fadeAudioBusGain(hostAudioMixer, mixer instanceof Entity ? mixer.raw : mixer, this.raw, targetGain, durationMs);
  }

  /**
   * Feeds `bus` into `parent` instead of the mixer's master, adding both buses to the mixer first when
   * needed, so buses form a tree that ends at the master. Returns false, changing no routing, when the
   * host's buses only feed the master, when `parent` is `bus` or already fed by it (a cycle), or when the
   * mixer is destroyed.
   */
  routeToMixerBus(
    hostAudioMixer: Readonly<HostAudioMixerCapability>,
    mixer: AudioMixer | Readonly<AudioMixerRaw>,
    parent: AudioBus | AudioBusRaw,
  ): boolean {
    return routeAudioBusToMixerBus(
      hostAudioMixer,
      mixer instanceof Entity ? mixer.raw : mixer,
      this.raw,
      parent instanceof Entity ? parent.raw : parent,
    );
  }

  /**
   * Replaces the ordered effect chain `bus` applies before its gain and pan, in every mixer it is in and in
   * any it joins later. An effect is a plain descriptor read when this is called: after changing an effect's
   * fields, call this again to apply them. Returns false, storing the chain for a later host, when the host's
   * buses apply no effects; kinds the host cannot apply are left out, and `explainAudioMixerEffect` says which.
   */
  setEffects(hostAudioMixer: Readonly<HostAudioMixerCapability>, effects: readonly AudioEffect[]): boolean {
    return setAudioBusEffects(hostAudioMixer, this.raw, effects);
  }

  setGain(hostAudioMixer: Readonly<HostAudioMixerCapability>, value: number): number {
    return setAudioBusGain(hostAudioMixer, this.raw, value);
  }

  setMuted(hostAudioMixer: Readonly<HostAudioMixerCapability>, muted: boolean): boolean {
    return setAudioBusMuted(hostAudioMixer, this.raw, muted);
  }

  setPan(hostAudioMixer: Readonly<HostAudioMixerCapability>, value: number): number {
    return setAudioBusPan(hostAudioMixer, this.raw, value);
  }

  /**
   * Copies `bus`'s output, after its gain and pan, into `target` at `gain` beside wherever `bus` feeds,
   * adding both buses to the mixer first when needed; a later call for the same pair replaces the gain, and
   * a gain of 0 removes the send. Returns false, changing no routing, when the host has no sends, when
   * `target` is `bus` or already feeds it (a cycle), or when the mixer is destroyed.
   */
  setSend(
    hostAudioMixer: Readonly<HostAudioMixerCapability>,
    mixer: AudioMixer | Readonly<AudioMixerRaw>,
    target: AudioBus | AudioBusRaw,
    gain: number,
  ): boolean {
    return setAudioBusSend(
      hostAudioMixer,
      mixer instanceof Entity ? mixer.raw : mixer,
      this.raw,
      target instanceof Entity ? target.raw : target,
      gain,
    );
  }

  /**
   * Feeds `bus` back into the mixer's master. Returns false when the host's buses only feed the master, when
   * `bus` is not in the mixer, or when the mixer is destroyed.
   */
  unrouteFromMixerBus(
    hostAudioMixer: Readonly<HostAudioMixerCapability>,
    mixer: AudioMixer | Readonly<AudioMixerRaw>,
  ): boolean {
    return unrouteAudioBusFromMixerBus(hostAudioMixer, mixer instanceof Entity ? mixer.raw : mixer, this.raw);
  }
}
