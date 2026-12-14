// The media-owned contracts: host audio capabilities (crates/flight-media), audio channels, buses
// and the mixer, and per-channel media signals.

import type { AudioChannelState, AudioResource, HostAudioCodecCapability } from '@flighthq/audio/contract';
import type { EntityRaw, EntityRuntime } from '@flighthq/entity/contract';
import type { EntityRuntimeKey } from '@flighthq/entity/contract';
import type {
  AudioBufferHandle,
  AudioBusNodeHandle,
  AudioDeviceHandle,
  AudioMixerGraphHandle,
  AudioSourceHandle,
} from '@flighthq/host/contract';
import type { Signal } from '@flighthq/signals/contract';

interface MediaEntity extends EntityRaw {
  [EntityRuntimeKey]: EntityRuntime | undefined;
}

export interface HostAudioDeviceCapability {
  createBuffer(
    device: AudioDeviceHandle,
    channels: number,
    length: number,
    sampleRate: number,
    data: readonly Float32Array[],
  ): AudioBufferHandle;
  createDevice(sampleRate: number): AudioDeviceHandle;
  createSource(device: AudioDeviceHandle, buffer: AudioBufferHandle): AudioSourceHandle;
  destroyBuffer(buffer: AudioBufferHandle): void;
  destroyDevice(device: AudioDeviceHandle): void;
  destroySource(source: AudioSourceHandle): void;
  /**
   * Ramps a source's gain to `targetGain` over `durationMs`, cancelling any ramp already scheduled on
   * it and starting from the value in effect now.
   *
   * Optional, because scheduling is a capability a host either has or does not: one that cannot
   * schedule omits this, and the caller falls back to `setSourceGain`, so a fade still lands — it just
   * lands instantly rather than over time. Duration is milliseconds to match the authoring verbs;
   * converting to whatever clock the host schedules on is the host's job, not the caller's.
   */
  fadeSourceGain?(source: AudioSourceHandle, targetGain: number, durationMs: number): void;
  getDeviceTime(device: AudioDeviceHandle): number;
  onSourceEnded(source: AudioSourceHandle, callback: (() => void) | null): void;
  resumeDevice(device: AudioDeviceHandle): void;
  setSourceGain(source: AudioSourceHandle, gain: number): void;
  // Stereo placement in -1..1. A backend with no stereo stage implements it as a no-op rather than
  // refusing, so a caller never has to ask whether panning is available before setting it.
  setSourcePan(source: AudioSourceHandle, pan: number): void;
  setSourcePlaybackRate(source: AudioSourceHandle, rate: number): void;
  // `duration` bounds one playback pass in seconds; 0 or less plays to the end of the buffer. A loop
  // region is expressed this way rather than through the node's own loop flag, because the node's loop
  // never ends and the channel counts its loops by restarting on end.
  startSource(source: AudioSourceHandle, offset: number, duration: number): void;
  stopSource(source: AudioSourceHandle): void;
  // Pauses the device's output and its clock, keeping every source, buffer and stream queue;
  // `resumeDevice` continues from where it stopped. Optional: a host that cannot suspend a device omits it.
  suspendDevice?(device: AudioDeviceHandle): void;
  /**
   * Replaces the ordered effect chain `source` applies before its gain and pan, and returns whether it did.
   * Effects whose kind the host has no handler for are left out; `isSourceEffectKindSupported` says which.
   * Absent when the host's sources apply no effects.
   */
  setSourceEffects?(source: AudioSourceHandle, effects: readonly Readonly<AudioEffect>[]): boolean;
  /** Whether the host's sources apply effects of `kind`. Absent when they apply none. */
  isSourceEffectKindSupported?(kind: string): boolean;
}

// The operation names only. HostAudioDeviceCapability is an Entity, so a bare `keyof` would also yield the
// runtime slot's symbol — which names no operation, and widening this union to include it makes every
// explain*/has* consumer accept a key it can never resolve.
export type AudioDeviceOperation = Exclude<keyof HostAudioDeviceCapability, keyof MediaEntity>;

export interface HostAudioMixerCapability {
  createMixerGraph(device: AudioDeviceHandle, masterGain: number): AudioMixerGraphHandle;
  destroyMixerGraph(graph: AudioMixerGraphHandle): void;
  createBusNode(graph: AudioMixerGraphHandle, gain: number, pan: number): AudioBusNodeHandle;
  destroyBusNode(graph: AudioMixerGraphHandle, bus: AudioBusNodeHandle): void;
  setBusNodeGain(graph: AudioMixerGraphHandle, bus: AudioBusNodeHandle, gain: number): void;
  setBusNodePan(graph: AudioMixerGraphHandle, bus: AudioBusNodeHandle, pan: number): void;
  fadeBusNodeGain(graph: AudioMixerGraphHandle, bus: AudioBusNodeHandle, target: number, durationMs: number): void;
  setMasterGain(graph: AudioMixerGraphHandle, gain: number): void;
  routeSourceToBus(graph: AudioMixerGraphHandle, source: AudioSourceHandle, bus: AudioBusNodeHandle): void;
  unrouteSource(graph: AudioMixerGraphHandle, source: AudioSourceHandle): void;
  routeSourceToDefault(graph: AudioMixerGraphHandle, source: AudioSourceHandle): void;
  /**
   * Feeds `bus` into `parent` instead of the master, or back into the master for `null`, and returns
   * whether it did. A host refuses a parent that would make a cycle or that belongs to another graph, and
   * leaves the routing as it was. Absent when the host's buses only feed the master.
   */
  setBusNodeParent?(graph: AudioMixerGraphHandle, bus: AudioBusNodeHandle, parent: AudioBusNodeHandle | null): boolean;
  /**
   * Replaces the ordered effect chain `bus` applies before its gain and pan, and returns whether it did.
   * Effects whose kind the host has no handler for are left out; `isEffectKindSupported` says which.
   * Absent when the host's buses apply no effects.
   */
  setBusNodeEffects?(
    graph: AudioMixerGraphHandle,
    bus: AudioBusNodeHandle,
    effects: readonly Readonly<AudioEffect>[],
  ): boolean;
  /** Whether the host applies effects of `kind`. Absent when the host's buses apply no effects. */
  isEffectKindSupported?(kind: string): boolean;
  /**
   * Copies `bus`'s output, after its gain and pan, into `target` at `gain` beside wherever the bus feeds,
   * replacing any earlier send from `bus` to `target`; a gain of 0 removes the send. Returns whether it
   * did. A host refuses a send to `bus` itself, to a bus of another graph, or to a bus that already feeds
   * `bus`, and leaves the routing as it was. Absent when the host has no sends.
   */
  setBusNodeSend?(
    graph: AudioMixerGraphHandle,
    bus: AudioBusNodeHandle,
    target: AudioBusNodeHandle,
    gain: number,
  ): boolean;
  /**
   * Places the graph's listener, reading the fields of `listener` now; later changes to it reach the host
   * only through another call. Returns whether it did. Absent when the host does not position sound.
   */
  setGraphListener?(graph: AudioMixerGraphHandle, listener: Readonly<AudioListener>): boolean;
  /**
   * Positions `source` as `emitter`, reading its fields now, or makes it unpositioned again for `null`; a
   * positioned source is heard relative to the graph's listener, after its own gain and pan. Returns
   * whether it did. Absent when the host does not position sound.
   */
  setSourceEmitter?(
    graph: AudioMixerGraphHandle,
    source: AudioSourceHandle,
    emitter: Readonly<AudioEmitter> | null,
  ): boolean;
  /**
   * The engine's per-frame step, run once by `updateAudioMixer` after it has pushed the listener and
   * emitters. Absent when the host needs none.
   */
  updateMixerGraph?(graph: AudioMixerGraphHandle): void;
}

export interface HostAudioCapabilities {
  readonly codec?: HostAudioCodecCapability;
  readonly device?: HostAudioDeviceCapability;
  readonly mixer?: HostAudioMixerCapability;
  readonly stream?: HostAudioStreamCapability;
}

// Streamed-PCM operations a host supplies beside its clip operations. A stream source is an ordinary
// source on its device: the device capability starts, stops, gains, pans and destroys it, and a mixer
// routes it, exactly as it does a clip's source. While started, the source renders queued frames in
// order and renders silence when the queue runs dry; it never ends on its own. Stopping it keeps its
// queue and position.
export interface HostAudioStreamCapability {
  // A stopped stream source on `device` for interleaved PCM with the given channel count and sample
  // rate, or the zero handle for an unknown device or a refused format.
  createStreamSource(device: AudioDeviceHandle, channels: number, sampleRate: number): AudioSourceHandle;
  // Frames queued and not yet rendered. An unknown source reads 0.
  getStreamPendingLength(source: AudioSourceHandle): number;
  // Queued frames the source has played since it was created; it does not advance while the source is
  // stopped or its queue is empty. An unknown source reads 0.
  getStreamPosition(source: AudioSourceHandle): number;
  // Sets, or clears with null, the listener that runs when the playing source's pending frames fall to
  // `lowWaterLength` or below. It runs once per fall, on the thread that pumps the host and never on the
  // audio thread, and re-arms once queued frames rise above the mark. Optional: a host that cannot
  // signal omits it, and the caller polls `getStreamPendingLength` instead.
  onStreamNeedsSamples?(source: AudioSourceHandle, lowWaterLength: number, listener: (() => void) | null): void;
  // Appends interleaved samples after the frames already queued. Returns false, queueing nothing, for
  // an unknown or non-stream source or a slice that is not whole frames.
  queueStreamSamples(source: AudioSourceHandle, samples: ArrayLike<number>): boolean;
}

export interface AudioChannel {
  currentTime: number;
  gain: number;
  length: number;
  // Sub-region of the buffer each pass plays, in milliseconds. `loopEnd` of 0 means no region: the
  // pass runs to the end of the buffer. The region bounds each pass; `loops` still counts them.
  loopEnd: number;
  loops: number;
  loopStart: number;
  // Silences output without disturbing `gain`, so unmuting restores the level the caller set. A muted
  // channel keeps playing and keeps advancing its time — this is not a pause.
  muted: boolean;
  // Stereo placement: -1 hard left, 0 centre, 1 hard right. Clamped to that range by
  // setAudioChannelPan, the way currentTime is clamped to its own bounded domain.
  pan: number;
  playbackRate: number;
  source: AudioResource;
  state: AudioChannelState;
  onComplete: Signal<void>;
}

// One stream of caller-generated interleaved PCM playing on a device. The stream's source mixes with
// clip sources on the same device through the same per-source gain and pan. `state` is 'stopped' until
// the stream is played, then 'playing' or 'paused'; a stream never completes.
export interface AudioStream {
  readonly channels: number;
  gain: number;
  // Pending frames at or below which `onNeedsSamples` fires while the stream plays.
  lowWaterLength: number;
  muted: boolean;
  // Fires on the host pump each time the stream's pending frames fall to `lowWaterLength` or below
  // while it plays, when its host can signal.
  readonly onNeedsSamples: Signal<void>;
  pan: number;
  readonly sampleRate: number;
  state: AudioChannelState;
}

/**
 * The open audio-effect family: plain descriptors an engine applies in order on a bus. An engine with no
 * handler for a kind leaves it out and says so through `explainAudioMixerEffect`.
 */
export interface AudioEffect extends MediaEntity {
  kind: string;
}

/** A dynamic range compressor: above `threshold` dB, the level rises only 1 dB for every `ratio` dB. */
export interface AudioCompressorEffect extends AudioEffect {
  /** Seconds to reach the reduction once the level crosses the threshold. */
  attack: number;
  /** The width in dB of the soft region around the threshold; 0 is a hard knee. */
  knee: number;
  /** Input dB per output dB above the threshold; 1 is no compression. */
  ratio: number;
  /** Seconds to release the reduction once the level falls back under the threshold. */
  release: number;
  /** The level in dB, relative to full scale, where compression starts. */
  threshold: number;
}

/** A repeating echo: the input mixed with itself `delayTime` seconds later, each repeat scaled by `feedback`. */
export interface AudioDelayEffect extends AudioEffect {
  /** Seconds between the input and its first repeat. */
  delayTime: number;
  /** How much of each repeat feeds the next, from 0 (one repeat) toward 1 (endless). */
  feedback: number;
  /** The share of the output that is repeats, from 0 (dry) to 1 (only repeats). */
  mix: number;
}

/** Why `explainAudioMixerEffect` says a host cannot apply an effect on a bus. */
export const AudioEffectExplanationReason = {
  EffectsUnsupported: 'effectsUnsupported',
  KindUnsupported: 'kindUnsupported',
  Ready: 'ready',
} as const;

export type AudioEffectExplanationReason =
  (typeof AudioEffectExplanationReason)[keyof typeof AudioEffectExplanationReason];

/**
 * How an emitter's level falls with distance `d` beyond `referenceDistance`, the three laws every
 * positional engine shares. `d` below `referenceDistance` counts as `referenceDistance`.
 * - `inverse`: `reference / (reference + rolloff * (d - reference))`.
 * - `linear`: `1 - rolloff * (d - reference) / (max - reference)`, with `d` held at `maxDistance` beyond it
 *   and `rolloff` held to `[0, 1]`, so the level stops falling at `maxDistance`.
 * - `exponential`: `(d / reference) ^ -rolloff`.
 */
export const AudioDistanceModel = {
  Exponential: 'exponential',
  Inverse: 'inverse',
  Linear: 'linear',
} as const;

export type AudioDistanceModel = (typeof AudioDistanceModel)[keyof typeof AudioDistanceModel];

/**
 * A positioned sound in the same world space as the listener. An emitter is plain data: it moves a voice
 * only when `updateAudioMixer` pushes it to the engine.
 */
export interface AudioEmitter extends MediaEntity {
  /** The full angle in degrees of the cone, around `direction`, inside which the emitter is heard at full level. */
  coneInnerAngle: number;
  /**
   * The full angle in degrees of the cone outside which the emitter is heard at `coneOuterGain`; between the
   * cones the level blends. 360 with an inner angle of 360 is omnidirectional.
   */
  coneOuterAngle: number;
  coneOuterGain: number;
  /** The axis of the cones. The cones only apply when it is not zero. */
  directionX: number;
  directionY: number;
  directionZ: number;
  distanceModel: AudioDistanceModel;
  /** The distance past which the `linear` model stops falling; the other models ignore it. */
  maxDistance: number;
  /** The distance at and within which the emitter is heard at full level. */
  referenceDistance: number;
  /** How fast the level falls past `referenceDistance`; 0 never falls. */
  rolloff: number;
  x: number;
  y: number;
  z: number;
}

/**
 * The point the world is heard from, with its facing: `forward` and `up` need not be unit length but must
 * not be parallel. The space is right-handed; the default faces -z with +y up, so +x is to the right.
 */
export interface AudioListener extends MediaEntity {
  forwardX: number;
  forwardY: number;
  forwardZ: number;
  upX: number;
  upY: number;
  upZ: number;
  x: number;
  y: number;
  z: number;
}

/** Why `explainAudioMixerSpatial` says `updateAudioMixer` positions nothing. */
export const AudioMixerSpatialExplanationReason = {
  Ready: 'ready',
  /** The host does not position sound: it has no listener or no emitters. */
  SpatialUnsupported: 'spatialUnsupported',
} as const;

export type AudioMixerSpatialExplanationReason =
  (typeof AudioMixerSpatialExplanationReason)[keyof typeof AudioMixerSpatialExplanationReason];

/** A second-order filter of `filterType` at `frequency` Hz. */
export interface AudioFilterEffect extends AudioEffect {
  filterType: AudioFilterType;
  /** The cutoff, centre or corner frequency in Hz. */
  frequency: number;
  /** Boost or cut in dB for the shelves and peak; the other types ignore it. */
  gain: number;
  /**
   * The linear quality factor of the pass, peak and notch types; 0.7071 is the flattest pass band. The
   * shelves use a slope of 1 and ignore it.
   */
  q: number;
}

/**
 * The diffuse tail of a room: the input followed, after `preDelay` seconds, by reflections that die away
 * over `decayTime` seconds.
 */
export interface AudioReverbEffect extends AudioEffect {
  /** How much faster the high frequencies die than the low, from 0 (evenly) to 1 (dark). */
  damping: number;
  /** Seconds for the tail to fall by 60 dB. */
  decayTime: number;
  /** The share of the output that is tail, from 0 (dry) to 1 (only tail). */
  mix: number;
  /** Seconds between the input and the start of the tail. */
  preDelay: number;
}

export const AudioFilterType = {
  BandPass: 'bandPass',
  HighPass: 'highPass',
  HighShelf: 'highShelf',
  LowPass: 'lowPass',
  LowShelf: 'lowShelf',
  Notch: 'notch',
  Peak: 'peak',
} as const;

export type AudioFilterType = (typeof AudioFilterType)[keyof typeof AudioFilterType];

export interface AudioBus extends MediaEntity {
  gain: number;
  muted: boolean;
  name: string;
  pan: number;
}
export interface AudioBusOptions {
  gain?: number;
  muted?: boolean;
  name?: string;
  pan?: number;
}
export interface AudioMixer extends MediaEntity {
  masterGain: number;
  masterMuted: boolean;
}
export interface AudioMixerOptions {
  masterGain?: number;
  masterMuted?: boolean;
}

// Which bus property a write targeted when it could not reach any audio node.
export type AudioBusMixerOperation = 'gain' | 'mute' | 'pan';

// Reports a bus-property write that reached no mixer, and therefore changed nothing audible. Installed by
// `enableAudioMixerGuards` in @flighthq/media through that package's `setAudioBusMixerGuard` seam; a null
// slot is the production default.
export type AudioBusMixerGuard = (operation: AudioBusMixerOperation, bus: Readonly<AudioBus>) => void;

export type MediaReadyState = 'buffering' | 'error' | 'idle' | 'ready';
// Opt-in notification for one media channel, enabled per channel through enableAudioChannelSignals /
// enableVideoChannelSignals so a caller that never asks pays nothing.
//
// The playback-lifecycle half — complete, loop, pause, play, stop — is produced by the channel's own
// state machine. The readiness half — buffering, error, ready, seeked — describes transport state that
// only a backend or a DOM element can report; those are declared here and are NOT yet produced for
// audio, which has no such seam.
export interface MediaChannelSignals {
  onBuffering: Signal<void>;
  // Fires when a channel finishes its last pass. The channel's own `onComplete` still fires too; this
  // one exists so a caller that opted into signals reads every lifecycle event from one place.
  onComplete: Signal<void>;
  onError: Signal<string>;
  // Fires once per loop iteration, after the count is spent and before the next pass starts.
  onLoop: Signal<void>;
  onPause: Signal<void>;
  // Fires when a caller starts or resumes playback — not on a loop iteration or a seek restart.
  onPlay: Signal<void>;
  onReady: Signal<void>;
  onSeeked: Signal<void>;
  onStop: Signal<void>;
}
