import type { AudioEffect } from '@flighthq/audio-effects/contract';
import { allocateEntity } from '@flighthq/entity/contract';
import type { EntityConstruction } from '@flighthq/entity/contract';
import type {
  AudioBusNodeHandle,
  AudioDeviceHandle,
  AudioMixerGraphHandle,
  AudioSourceHandle,
} from '@flighthq/host/contract';
import { clamp } from '@flighthq/math/contract';

import {
  getAudioChannelSourceHandle,
  pauseAudioChannel,
  resumeAudioChannel,
  setAudioChannelSourceRoute,
  stopAudioChannel,
} from './audioChannel.ts';
import { getAudioStreamSourceHandle, setAudioStreamSourceRoute } from './audioStream.ts';
import type {
  AudioBus,
  AudioBusMixerGuard,
  AudioBusMixerOperation,
  AudioBusOptions,
  AudioChannel,
  AudioEmitter,
  AudioListener,
  AudioMixer,
  AudioMixerOptions,
  AudioStream,
} from './types.ts';
import type { HostAudioMixerCapability } from './types.ts';
import { AudioEffectExplanationReason, AudioMixerSpatialExplanationReason } from './types.ts';

export function addAudioBusToMixer(
  hostAudioMixer: Readonly<HostAudioMixerCapability>,
  mixer: Readonly<AudioMixer>,
  bus: AudioBus,
): void {
  const runtime = mixerRuntimes.get(mixer);
  if (runtime === undefined) return;
  if (runtime.busNodes.has(bus)) return;
  const busNode = hostAudioMixer.createBusNode(runtime.graph, bus.muted ? 0 : bus.gain, bus.pan);
  runtime.busNodes.set(bus, busNode);
  runtime.buses.set(bus.name, bus);
  registerBusInReverseMap(bus, runtime);
  const effects = busEffects.get(bus);
  if (effects !== undefined && effects.length > 0) hostAudioMixer.setBusNodeEffects?.(runtime.graph, busNode, effects);
}

export function createAudioBus(options?: Readonly<AudioBusOptions>): AudioBus {
  const out = allocateEntity<AudioBus>();
  initializeAudioBus(out, options);
  return out;
}

export function createAudioMixer(
  hostAudioMixer: Readonly<HostAudioMixerCapability>,
  device: AudioDeviceHandle,
  options?: Readonly<AudioMixerOptions>,
): AudioMixer {
  const masterGain = options?.masterGain ?? 1;
  const masterMuted = options?.masterMuted ?? false;
  const graph = hostAudioMixer.createMixerGraph(device, masterMuted ? 0 : masterGain);
  const mixer = allocateEntity<AudioMixer>();
  mixer.masterGain = masterGain;
  mixer.masterMuted = masterMuted;
  mixerRuntimes.set(mixer, {
    activeChannels: new Set(),
    channelsPausedByMixer: new Set(),
    buses: new Map(),
    busNodes: new Map(),
    channelToBus: new WeakMap(),
    emitters: new Map(),
    graph,
    routedStreams: new Set(),
  });
  return mixer;
}

export function destroyAudioMixer(
  hostAudioMixer: Readonly<HostAudioMixerCapability>,
  mixer: Readonly<AudioMixer>,
): void {
  const runtime = mixerRuntimes.get(mixer);
  if (runtime === undefined) return;
  // Stop every routed channel and reset its transport state.
  for (const channel of runtime.activeChannels) {
    stopAudioChannel(channel);
    setAudioChannelSourceRoute(channel, null);
  }
  runtime.activeChannels.clear();
  // A routed stream keeps playing; destroying the graph releases its route, and the stream forgets the
  // bus so a later play does not reach for a node that no longer exists.
  for (const stream of runtime.routedStreams) setAudioStreamSourceRoute(stream, null);
  runtime.routedStreams.clear();
  for (const [bus, busNode] of runtime.busNodes) {
    unregisterBusFromReverseMap(bus, runtime);
    hostAudioMixer.destroyBusNode(runtime.graph, busNode);
  }
  hostAudioMixer.destroyMixerGraph(runtime.graph);
  runtime.busNodes.clear();
  runtime.buses.clear();
  mixerRuntimes.delete(mixer);
}

/**
 * Whether `hostAudioMixer` applies `effect` on a bus, and if not, why: the host applies no bus effects at
 * all, or has no handler for the effect's kind. A bus given an effect the host cannot apply leaves it out
 * of the chain; this is how a caller learns that instead of hearing it.
 */
export function explainAudioMixerEffect(
  hostAudioMixer: Readonly<HostAudioMixerCapability>,
  effect: Readonly<AudioEffect>,
): AudioEffectExplanationReason {
  if (hostAudioMixer.setBusNodeEffects === undefined || hostAudioMixer.isEffectKindSupported === undefined) {
    return AudioEffectExplanationReason.EffectsUnsupported;
  }
  if (!hostAudioMixer.isEffectKindSupported(effect.kind)) return AudioEffectExplanationReason.KindUnsupported;
  return AudioEffectExplanationReason.Ready;
}

/** Whether `updateAudioMixer` can position sound on this host. */
export function explainAudioMixerSpatial(
  hostAudioMixer: Readonly<HostAudioMixerCapability>,
): AudioMixerSpatialExplanationReason {
  if (hostAudioMixer.setGraphListener === undefined || hostAudioMixer.setSourceEmitter === undefined) {
    return AudioMixerSpatialExplanationReason.SpatialUnsupported;
  }
  return AudioMixerSpatialExplanationReason.Ready;
}

export function fadeAudioBusGain(
  hostAudioMixer: Readonly<HostAudioMixerCapability>,
  mixer: Readonly<AudioMixer>,
  bus: AudioBus,
  targetGain: number,
  durationMs: number,
): void {
  const runtime = mixerRuntimes.get(mixer);
  const busNode = runtime?.busNodes.get(bus);
  if (runtime === undefined || busNode === undefined) {
    bus.gain = targetGain;
    return;
  }
  hostAudioMixer.fadeBusNodeGain(runtime.graph, busNode, bus.muted ? 0 : targetGain, durationMs);
  bus.gain = targetGain;
}

/** The bus's ordered effect chain, as last set by `setAudioBusEffects`. */
export function getAudioBusEffects(bus: Readonly<AudioBus>): AudioEffect[] {
  return [...(busEffects.get(bus as AudioBus) ?? [])];
}

export function getAudioMixerActiveChannels(mixer: Readonly<AudioMixer>): readonly AudioChannel[] {
  const runtime = mixerRuntimes.get(mixer);
  if (runtime === undefined) return [];
  return Array.from(runtime.activeChannels);
}

export function initializeAudioBus(out: EntityConstruction<AudioBus>, options?: Readonly<AudioBusOptions>): void {
  out.gain = options?.gain ?? 1;
  out.muted = options?.muted ?? false;
  out.name = options?.name ?? '';
  out.pan = options?.pan ?? 0;
}

export function pauseAllAudioMixerChannels(mixer: Readonly<AudioMixer>): void {
  const runtime = mixerRuntimes.get(mixer);
  if (runtime === undefined) return;
  // Actually release each active source (not just flip the flag) so audio halts on pause. Only channels
  // that were playing are recorded: one already paused by the caller is not this mixer's to resume.
  for (const channel of runtime.activeChannels) {
    if (channel.state !== 'playing') continue;
    pauseAudioChannel(channel);
    runtime.channelsPausedByMixer.add(channel);
  }
}

export function resumeAllAudioMixerChannels(mixer: Readonly<AudioMixer>): void {
  const runtime = mixerRuntimes.get(mixer);
  if (runtime === undefined) return;
  // Restart the source for channels this mixer paused; the channel reapplies its opaque bus route after
  // every replacement source handle is created. Resuming every paused channel
  // instead would resurrect one the caller had deliberately paused on its own — a mixer-wide pause and
  // resume around a menu would silently un-pause it. The state re-check covers a channel resumed or
  // stopped individually while the mixer was paused.
  for (const channel of runtime.channelsPausedByMixer) {
    if (channel.state === 'paused') resumeAudioChannel(channel);
  }
  runtime.channelsPausedByMixer.clear();
}

/**
 * Feeds `bus` into `parent` instead of the mixer's master, adding both buses to the mixer first when
 * needed, so buses form a tree that ends at the master. Returns false, changing no routing, when the
 * host's buses only feed the master, when `parent` is `bus` or already fed by it (a cycle), or when the
 * mixer is destroyed.
 */
export function routeAudioBusToMixerBus(
  hostAudioMixer: Readonly<HostAudioMixerCapability>,
  mixer: Readonly<AudioMixer>,
  bus: AudioBus,
  parent: AudioBus,
): boolean {
  const runtime = mixerRuntimes.get(mixer);
  if (runtime === undefined || hostAudioMixer.setBusNodeParent === undefined) return false;
  addAudioBusToMixer(hostAudioMixer, mixer, bus);
  addAudioBusToMixer(hostAudioMixer, mixer, parent);
  const busNode = runtime.busNodes.get(bus);
  const parentNode = runtime.busNodes.get(parent);
  if (busNode === undefined || parentNode === undefined) return false;
  return hostAudioMixer.setBusNodeParent(runtime.graph, busNode, parentNode);
}

export function routeAudioChannelToMixerBus(
  hostAudioMixer: Readonly<HostAudioMixerCapability>,
  mixer: Readonly<AudioMixer>,
  channel: AudioChannel,
  bus: AudioBus,
): void {
  const runtime = mixerRuntimes.get(mixer);
  if (runtime === undefined) return;
  addAudioBusToMixer(hostAudioMixer, mixer, bus);
  runtime.activeChannels.add(channel);
  runtime.channelToBus.set(channel, bus);
  const busNode = runtime.busNodes.get(bus);
  if (busNode !== undefined) {
    setAudioChannelSourceRoute(channel, (source) => {
      hostAudioMixer.routeSourceToBus(runtime.graph, source, busNode);
    });
  }
}

// Routes the stream through `bus`, adding the bus to the mixer first when needed. A live stream source
// moves to the bus immediately; a stopped or destroyed stream takes the route on its next play. A stream
// routes to one bus per mixer, so routing it again moves it.
export function routeAudioStreamToMixerBus(
  hostAudioMixer: Readonly<HostAudioMixerCapability>,
  mixer: Readonly<AudioMixer>,
  stream: Readonly<AudioStream>,
  bus: AudioBus,
): void {
  const runtime = mixerRuntimes.get(mixer);
  if (runtime === undefined) return;
  addAudioBusToMixer(hostAudioMixer, mixer, bus);
  const busNode = runtime.busNodes.get(bus);
  if (busNode === undefined) return;
  runtime.routedStreams.add(stream);
  setAudioStreamSourceRoute(stream, (source) => {
    hostAudioMixer.routeSourceToBus(runtime.graph, source, busNode);
  });
}

/**
 * Replaces the ordered effect chain `bus` applies before its gain and pan, in every mixer it is in and in
 * any it joins later. An effect is a plain descriptor read when this is called: after changing an effect's
 * fields, call this again to apply them. Returns false, storing the chain for a later host, when the host's
 * buses apply no effects; kinds the host cannot apply are left out, and `explainAudioMixerEffect` says which.
 */
export function setAudioBusEffects(
  hostAudioMixer: Readonly<HostAudioMixerCapability>,
  bus: AudioBus,
  effects: readonly AudioEffect[],
): boolean {
  const chain = [...effects];
  busEffects.set(bus, chain);
  if (hostAudioMixer.setBusNodeEffects === undefined) return false;
  for (const runtime of busToMixerRuntimes.get(bus) ?? []) {
    const busNode = runtime.busNodes.get(bus);
    if (busNode !== undefined) hostAudioMixer.setBusNodeEffects(runtime.graph, busNode, chain);
  }
  return true;
}

// Sets the bus gain and pushes it to the bus node of every mixer holding this bus, found by reverse
// lookup through busToMixerRuntimes.
//
// A bus that belongs to NO mixer has no node to push to, so the new value is stored and returned while
// nothing becomes audible. That is a silent no-op the return value cannot express — it reports the value
// that was set, not whether anything is listening — so it routes through the guard seam instead of relying
// on a comment telling callers to add the bus first.
export function setAudioBusGain(
  hostAudioMixer: Readonly<HostAudioMixerCapability>,
  bus: AudioBus,
  value: number,
): number {
  bus.gain = value;
  reportUnmixedBus(bus, 'gain');
  updateBusGainNode(hostAudioMixer, bus);
  return bus.gain;
}

// The diagnostics seam for a bus-property write that cannot reach any audio node, not the caller-facing
// entry point — use enableAudioMixerGuards, which installs the @flighthq/log reporter through here. Null
// uninstalls it, and a null slot is the production default: the reverse-map lookup that detects the case
// runs only while a guard is installed.
export function setAudioBusMixerGuard(guard: AudioBusMixerGuard | null): void {
  _unmixedBusGuard = guard;
}

// Same unmixed-bus caveat as setAudioBusGain: muting a bus no mixer holds changes nothing audible.
export function setAudioBusMuted(
  hostAudioMixer: Readonly<HostAudioMixerCapability>,
  bus: AudioBus,
  muted: boolean,
): boolean {
  bus.muted = muted;
  reportUnmixedBus(bus, 'mute');
  updateBusGainNode(hostAudioMixer, bus);
  return bus.muted;
}

// Same unmixed-bus caveat as setAudioBusGain: panning a bus no mixer holds changes nothing audible.
export function setAudioBusPan(
  hostAudioMixer: Readonly<HostAudioMixerCapability>,
  bus: AudioBus,
  value: number,
): number {
  bus.pan = clamp(value, -1, 1);
  reportUnmixedBus(bus, 'pan');
  updateBusPannerNode(hostAudioMixer, bus);
  return bus.pan;
}

/**
 * Copies `bus`'s output, after its gain and pan, into `target` at `gain` beside wherever `bus` feeds,
 * adding both buses to the mixer first when needed; a later call for the same pair replaces the gain, and
 * a gain of 0 removes the send. Returns false, changing no routing, when the host has no sends, when
 * `target` is `bus` or already feeds it (a cycle), or when the mixer is destroyed.
 */
export function setAudioBusSend(
  hostAudioMixer: Readonly<HostAudioMixerCapability>,
  mixer: Readonly<AudioMixer>,
  bus: AudioBus,
  target: AudioBus,
  gain: number,
): boolean {
  const runtime = mixerRuntimes.get(mixer);
  if (runtime === undefined || hostAudioMixer.setBusNodeSend === undefined) return false;
  addAudioBusToMixer(hostAudioMixer, mixer, bus);
  addAudioBusToMixer(hostAudioMixer, mixer, target);
  const busNode = runtime.busNodes.get(bus);
  const targetNode = runtime.busNodes.get(target);
  if (busNode === undefined || targetNode === undefined) return false;
  return hostAudioMixer.setBusNodeSend(
    runtime.graph,
    busNode,
    targetNode,
    Number.isFinite(gain) ? Math.max(gain, 0) : 0,
  );
}

/**
 * Gives `channel` an emitter, or takes it away with `null`, from the next `updateAudioMixer` on. The
 * emitter is shared, not copied, so moving it moves the channel on every later update; the channel need
 * not be routed. Does nothing when the mixer is destroyed.
 */
export function setAudioChannelEmitter(
  mixer: Readonly<AudioMixer>,
  channel: Readonly<AudioChannel>,
  emitter: Readonly<AudioEmitter> | null,
): void {
  setAudioMixerVoiceEmitter(mixer, channel, false, emitter);
}

/** Sends the channel's current source to a bus. Zero removes the tap. New sources start without sends. */
export function setAudioChannelSend(
  hostAudioMixer: Readonly<HostAudioMixerCapability>,
  mixer: Readonly<AudioMixer>,
  channel: Readonly<AudioChannel>,
  target: AudioBus,
  gain: number,
): boolean {
  return setAudioVoiceSend(hostAudioMixer, mixer, getAudioChannelSourceHandle(channel), target, gain);
}

export function setAudioMixerMasterGain(
  hostAudioMixer: Readonly<HostAudioMixerCapability>,
  mixer: AudioMixer,
  value: number,
): number {
  mixer.masterGain = value;
  const runtime = mixerRuntimes.get(mixer);
  if (runtime !== undefined) {
    hostAudioMixer.setMasterGain(runtime.graph, mixer.masterMuted ? 0 : value);
  }
  return mixer.masterGain;
}

export function setAudioMixerMasterMuted(
  hostAudioMixer: Readonly<HostAudioMixerCapability>,
  mixer: AudioMixer,
  muted: boolean,
): boolean {
  mixer.masterMuted = muted;
  const runtime = mixerRuntimes.get(mixer);
  if (runtime !== undefined) {
    hostAudioMixer.setMasterGain(runtime.graph, muted ? 0 : mixer.masterGain);
  }
  return mixer.masterMuted;
}

/**
 * Gives `stream` an emitter, or takes it away with `null`, from the next `updateAudioMixer` on, as
 * `setAudioChannelEmitter` does for a channel.
 */
export function setAudioStreamEmitter(
  mixer: Readonly<AudioMixer>,
  stream: Readonly<AudioStream>,
  emitter: Readonly<AudioEmitter> | null,
): void {
  setAudioMixerVoiceEmitter(mixer, stream, true, emitter);
}

/** Sends the stream's current source to a bus. Zero removes the tap. New sources start without sends. */
export function setAudioStreamSend(
  hostAudioMixer: Readonly<HostAudioMixerCapability>,
  mixer: Readonly<AudioMixer>,
  stream: Readonly<AudioStream>,
  target: AudioBus,
  gain: number,
): boolean {
  return setAudioVoiceSend(hostAudioMixer, mixer, getAudioStreamSourceHandle(stream), target, gain);
}

function setAudioVoiceSend(
  host: Readonly<HostAudioMixerCapability>,
  mixer: Readonly<AudioMixer>,
  source: AudioSourceHandle,
  target: AudioBus,
  gain: number,
): boolean {
  const runtime = mixerRuntimes.get(mixer);
  if (source === INVALID_SOURCE || runtime === undefined || host.setSourceSend === undefined) return false;
  addAudioBusToMixer(host, mixer, target);
  const node = runtime.busNodes.get(target);
  if (node === undefined) return false;
  return host.setSourceSend(runtime.graph, source, node, Number.isFinite(gain) ? Math.max(gain, 0) : 0);
}

export function stopAllAudioMixerChannels(mixer: Readonly<AudioMixer>): void {
  const runtime = mixerRuntimes.get(mixer);
  if (runtime === undefined) return;
  // Delegating rather than flipping the fields by hand is the fix: the previous version set state and
  // currentTime directly and never stopped the source, so every channel reported 'stopped' while its
  // host source kept emitting. The snapshot is defensive rather than load-bearing —
  // stopAudioChannel does not currently reach into activeChannels, and destroyAudioMixer iterates the
  // live set for the same walk — but it makes this loop safe if that stops being true.
  const stopping = [...runtime.activeChannels];
  runtime.activeChannels.clear();
  for (const channel of stopping) {
    stopAudioChannel(channel);
  }
  // Bookkeeping, not a behavioural guard: resume already re-checks that a channel is still paused, so
  // a stopped channel would be skipped anyway. Clearing keeps the record from retaining channels the
  // mixer no longer owns for the rest of its life.
  runtime.channelsPausedByMixer.clear();
}

function setAudioMixerVoiceEmitter(
  mixer: Readonly<AudioMixer>,
  voice: Readonly<AudioChannel> | Readonly<AudioStream>,
  isStream: boolean,
  emitter: Readonly<AudioEmitter> | null,
): void {
  const runtime = mixerRuntimes.get(mixer);
  if (runtime === undefined) return;
  const binding = runtime.emitters.get(voice);
  if (binding !== undefined) binding.emitter = emitter;
  else if (emitter !== null) runtime.emitters.set(voice, { appliedSource: INVALID_SOURCE, emitter, isStream });
}

// A voice's emitter and the source it was last pushed to. A binding whose emitter was cleared stays until
// the next update has made that source unpositioned.
interface AudioMixerEmitterBinding {
  appliedSource: AudioSourceHandle;
  emitter: Readonly<AudioEmitter> | null;
  isStream: boolean;
}

interface AudioMixerRuntime {
  activeChannels: Set<AudioChannel>;
  // The channels this mixer itself paused, so a mixer-wide resume restores exactly those and leaves a
  // channel the caller paused on its own still paused.
  channelsPausedByMixer: Set<AudioChannel>;
  buses: Map<string, AudioBus>;
  busNodes: Map<AudioBus, AudioBusNodeHandle>;
  channelToBus: WeakMap<AudioChannel, AudioBus>;
  emitters: Map<Readonly<AudioChannel> | Readonly<AudioStream>, AudioMixerEmitterBinding>;
  graph: AudioMixerGraphHandle;
  routedStreams: Set<Readonly<AudioStream>>;
}

const INVALID_SOURCE = 0 as AudioSourceHandle;
const mixerRuntimes = new WeakMap<AudioMixer, AudioMixerRuntime>();

// Reverse map from AudioBus to all mixer runtimes that contain it.
// This allows setAudioBusGain/setAudioBusMuted/setAudioBusPan to update each host graph
// without requiring the caller to pass the mixer.
const busToMixerRuntimes = new Map<AudioBus, Set<AudioMixerRuntime>>();
// Each bus's effect chain, kept apart from the plain bus entity and pushed to every node it has.
const busEffects = new WeakMap<AudioBus, readonly AudioEffect[]>();

function registerBusInReverseMap(bus: AudioBus, runtime: AudioMixerRuntime): void {
  let runtimes = busToMixerRuntimes.get(bus);
  if (runtimes === undefined) {
    runtimes = new Set();
    busToMixerRuntimes.set(bus, runtimes);
  }
  runtimes.add(runtime);
}

// Drop a runtime from a bus's reverse-map entry, deleting the entry entirely once no runtime
// references the bus. This keeps busToMixerRuntimes bounded as mixers are destroyed.
function unregisterBusFromReverseMap(bus: AudioBus, runtime: AudioMixerRuntime): void {
  const runtimes = busToMixerRuntimes.get(bus);
  if (runtimes === undefined) return;
  runtimes.delete(runtime);
  if (runtimes.size === 0) busToMixerRuntimes.delete(bus);
}

/**
 * Feeds `bus` back into the mixer's master. Returns false when the host's buses only feed the master, when
 * `bus` is not in the mixer, or when the mixer is destroyed.
 */
export function unrouteAudioBusFromMixerBus(
  hostAudioMixer: Readonly<HostAudioMixerCapability>,
  mixer: Readonly<AudioMixer>,
  bus: Readonly<AudioBus>,
): boolean {
  const runtime = mixerRuntimes.get(mixer);
  if (runtime === undefined || hostAudioMixer.setBusNodeParent === undefined) return false;
  const busNode = runtime.busNodes.get(bus as AudioBus);
  if (busNode === undefined) return false;
  return hostAudioMixer.setBusNodeParent(runtime.graph, busNode, null);
}

export function unrouteAudioChannelFromMixerBus(
  hostAudioMixer: Readonly<HostAudioMixerCapability>,
  mixer: Readonly<AudioMixer>,
  channel: AudioChannel,
): void {
  const runtime = mixerRuntimes.get(mixer);
  if (runtime === undefined) return;
  runtime.activeChannels.delete(channel);
  runtime.channelsPausedByMixer.delete(channel);
  runtime.channelToBus.delete(channel);
  setAudioChannelSourceRoute(channel, null);
  const source = getAudioChannelSourceHandle(channel);
  hostAudioMixer.unrouteSource(runtime.graph, source);
  hostAudioMixer.routeSourceToDefault(runtime.graph, source);
}

// Returns the stream to the mixer's default output and forgets its bus, so a later play is not routed. A
// stream this mixer never routed is left alone.
export function unrouteAudioStreamFromMixerBus(
  hostAudioMixer: Readonly<HostAudioMixerCapability>,
  mixer: Readonly<AudioMixer>,
  stream: Readonly<AudioStream>,
): void {
  const runtime = mixerRuntimes.get(mixer);
  if (runtime === undefined || !runtime.routedStreams.delete(stream)) return;
  setAudioStreamSourceRoute(stream, null);
  const source = getAudioStreamSourceHandle(stream);
  if (source === INVALID_SOURCE) return;
  hostAudioMixer.unrouteSource(runtime.graph, source);
  hostAudioMixer.routeSourceToDefault(runtime.graph, source);
}

/**
 * The explicit per-frame step: places the graph's listener as `listener`, positions every voice given an
 * emitter as that emitter now stands, makes voices whose emitter was taken away unpositioned, then runs
 * the host's own per-frame step. Nothing moves between calls. A voice that is not playing is skipped, and
 * a voice that replays on a new source is positioned on the next call. Returns false, positioning
 * nothing, when the host does not position sound (see `explainAudioMixerSpatial`) or the mixer is
 * destroyed.
 */
export function updateAudioMixer(
  hostAudioMixer: Readonly<HostAudioMixerCapability>,
  mixer: Readonly<AudioMixer>,
  listener: Readonly<AudioListener>,
): boolean {
  const runtime = mixerRuntimes.get(mixer);
  const { setGraphListener, setSourceEmitter } = hostAudioMixer;
  if (runtime === undefined || setGraphListener === undefined || setSourceEmitter === undefined) return false;
  setGraphListener(runtime.graph, listener);
  for (const [voice, binding] of runtime.emitters) {
    const source = binding.isStream
      ? getAudioStreamSourceHandle(voice as Readonly<AudioStream>)
      : getAudioChannelSourceHandle(voice as Readonly<AudioChannel>);
    if (binding.emitter !== null) {
      if (source !== INVALID_SOURCE) setSourceEmitter(runtime.graph, source, binding.emitter);
      binding.appliedSource = source;
      continue;
    }
    // Only the source the emitter was last pushed to is made unpositioned; a voice that has since
    // replayed on a new source was never positioned there.
    if (binding.appliedSource !== INVALID_SOURCE && binding.appliedSource === source) {
      setSourceEmitter(runtime.graph, source, null);
    }
    runtime.emitters.delete(voice);
  }
  hostAudioMixer.updateMixerGraph?.(runtime.graph);
  return true;
}

// Reports a write to a bus that belongs to no mixer. Cheap by construction — the Map lookup happens only
// when a guard is installed.
function reportUnmixedBus(bus: Readonly<AudioBus>, operation: AudioBusMixerOperation): void {
  if (_unmixedBusGuard === null) return;
  if (busToMixerRuntimes.get(bus) === undefined) _unmixedBusGuard(operation, bus);
}

let _unmixedBusGuard: AudioBusMixerGuard | null = null;

function updateBusGainNode(hostAudioMixer: Readonly<HostAudioMixerCapability>, bus: AudioBus): void {
  const runtimes = busToMixerRuntimes.get(bus);
  if (runtimes === undefined) return;
  for (const runtime of runtimes) {
    const busNode = runtime.busNodes.get(bus);
    if (busNode !== undefined) {
      hostAudioMixer.setBusNodeGain(runtime.graph, busNode, bus.muted ? 0 : bus.gain);
    }
  }
}

function updateBusPannerNode(hostAudioMixer: Readonly<HostAudioMixerCapability>, bus: AudioBus): void {
  const runtimes = busToMixerRuntimes.get(bus);
  if (runtimes === undefined) return;
  for (const runtime of runtimes) {
    const busNode = runtime.busNodes.get(bus);
    if (busNode !== undefined) {
      hostAudioMixer.setBusNodePan(runtime.graph, busNode, bus.pan);
    }
  }
}
