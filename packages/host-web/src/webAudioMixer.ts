import type {
  AudioBusNodeHandle,
  AudioDeviceHandle,
  AudioMixerGraphHandle,
  AudioSourceHandle,
} from '@flighthq/host/contract';
import {
  AUDIO_COMPRESSOR_EFFECT_KIND,
  AUDIO_DELAY_EFFECT_KIND,
  AUDIO_FILTER_EFFECT_KIND,
  AUDIO_REVERB_EFFECT_KIND,
  AudioDistanceModel,
  AudioFilterType,
} from '@flighthq/media/contract';
import type {
  AudioCompressorEffect,
  AudioDelayEffect,
  AudioEffect,
  AudioEmitter,
  AudioFilterEffect,
  AudioListener,
  AudioReverbEffect,
  HostAudioDeviceCapability,
  HostAudioMixerCapability,
} from '@flighthq/media/contract';

import { webHostAudioDevice } from './webAudioDevice.ts';

function createWebAudioMixerBackend(): HostAudioMixerCapability {
  const out = {} as HostAudioMixerCapability;
  initializeWebAudioMixerBackend(out);
  return out;
}

function initializeWebAudioMixerBackend(out: HostAudioMixerCapability): void {
  let nextHandle = 1;
  const graphs = new Map<number, WebAudioMixerGraph>();
  const buses = new Map<number, WebAudioBusNode>();
  // Where the mixer last sent each source: a bus input, the device destination, or null when unrouted. A
  // source the mixer never routed still plays to the device destination, where the device connected it.
  const destinations = new Map<AudioSourceHandle, AudioNode | null>();
  const positioned = new Map<AudioSourceHandle, WebAudioPositionedSource>();
  // The node a source leaves the device chain through: its spatial panner when positioned, else its gain.
  const getSourceOutput = (source: AudioSourceHandle, gainNode: GainNode): AudioNode =>
    positioned.get(source)?.pannerNode ?? gainNode;

  out.createMixerGraph = (device: AudioDeviceHandle, masterGain: number): AudioMixerGraphHandle => {
    const context = getDeviceAudioContext(webHostAudioDevice, device);
    if (context === null) return INVALID_GRAPH;
    const masterGainNode = context.createGain();
    masterGainNode.gain.value = masterGain;
    masterGainNode.connect(context.destination);
    const graph = nextHandle++ as AudioMixerGraphHandle;
    graphs.set(graph as number, { buses: new Set(), context, masterGainNode });
    return graph;
  };

  out.destroyMixerGraph = (graph: AudioMixerGraphHandle): void => {
    const entry = graphs.get(graph as number);
    if (entry === undefined) return;
    for (const bus of entry.buses) destroyBus(graph, bus, graphs, buses);
    for (const [source, spatial] of positioned) {
      if (spatial.graph === graph) removeSourcePanner(source, spatial, positioned, destinations);
    }
    entry.masterGainNode.disconnect();
    graphs.delete(graph as number);
  };

  out.createBusNode = (graph: AudioMixerGraphHandle, gain: number, pan: number): AudioBusNodeHandle => {
    const entry = graphs.get(graph as number);
    if (entry === undefined) return INVALID_BUS;
    const gainNode = entry.context.createGain();
    gainNode.gain.value = gain;
    const createStereoPanner = entry.context.createStereoPanner;
    const outputNode = typeof createStereoPanner === 'function' ? createStereoPanner.call(entry.context) : null;
    if (outputNode === null) {
      gainNode.connect(entry.masterGainNode);
    } else {
      outputNode.pan.value = pan;
      gainNode.connect(outputNode);
      outputNode.connect(entry.masterGainNode);
    }
    // Sources and child buses enter here, so an effect chain can sit between the input and the gain.
    const inputNode = entry.context.createGain();
    inputNode.connect(gainNode);
    const bus = nextHandle++ as AudioBusNodeHandle;
    buses.set(bus as number, { effects: [], gainNode, graph, inputNode, outputNode, parent: null, sends: new Map() });
    entry.buses.add(bus);
    return bus;
  };

  out.destroyBusNode = (graph: AudioMixerGraphHandle, bus: AudioBusNodeHandle): void => {
    destroyBus(graph, bus, graphs, buses);
  };

  out.setBusNodeGain = (graph: AudioMixerGraphHandle, bus: AudioBusNodeHandle, gain: number): void => {
    const entry = getBus(graph, bus, graphs, buses);
    if (entry !== null) entry.gainNode.gain.value = gain;
  };

  out.setBusNodePan = (graph: AudioMixerGraphHandle, bus: AudioBusNodeHandle, pan: number): void => {
    const entry = getBus(graph, bus, graphs, buses);
    if (entry?.outputNode !== null && entry?.outputNode !== undefined) entry.outputNode.pan.value = pan;
  };

  out.fadeBusNodeGain = (
    graph: AudioMixerGraphHandle,
    bus: AudioBusNodeHandle,
    target: number,
    durationMs: number,
  ): void => {
    const graphEntry = graphs.get(graph as number);
    const busEntry = getBus(graph, bus, graphs, buses);
    if (graphEntry === undefined || busEntry === null) return;
    const now = graphEntry.context.currentTime;
    busEntry.gainNode.gain.cancelScheduledValues(now);
    busEntry.gainNode.gain.setValueAtTime(busEntry.gainNode.gain.value, now);
    busEntry.gainNode.gain.linearRampToValueAtTime(target, now + durationMs / 1000);
  };

  out.setMasterGain = (graph: AudioMixerGraphHandle, gain: number): void => {
    const entry = graphs.get(graph as number);
    if (entry !== undefined) entry.masterGainNode.gain.value = gain;
  };

  out.routeSourceToBus = (graph: AudioMixerGraphHandle, source: AudioSourceHandle, bus: AudioBusNodeHandle): void => {
    const graphEntry = graphs.get(graph as number);
    const busEntry = getBus(graph, bus, graphs, buses);
    const sourceNode = getSourceGainNode(webHostAudioDevice, source);
    if (graphEntry === undefined || busEntry === null || !belongsToContext(sourceNode, graphEntry.context)) return;
    const output = getSourceOutput(source, sourceNode);
    output.disconnect();
    output.connect(busEntry.inputNode);
    destinations.set(source, busEntry.inputNode);
  };

  out.unrouteSource = (graph: AudioMixerGraphHandle, source: AudioSourceHandle): void => {
    const entry = graphs.get(graph as number);
    const sourceNode = getSourceGainNode(webHostAudioDevice, source);
    if (entry === undefined || !belongsToContext(sourceNode, entry.context)) return;
    getSourceOutput(source, sourceNode).disconnect();
    destinations.set(source, null);
  };

  out.isEffectKindSupported = (kind: string): boolean => webAudioEffectBuilders.has(kind);
  out.setBusNodeEffects = (
    graph: AudioMixerGraphHandle,
    bus: AudioBusNodeHandle,
    effects: readonly Readonly<AudioEffect>[],
  ): boolean => {
    const graphEntry = graphs.get(graph as number);
    const busEntry = getBus(graph, bus, graphs, buses);
    if (graphEntry === undefined || busEntry === null) return false;
    busEntry.inputNode.disconnect();
    for (const effect of busEntry.effects) for (const node of effect.nodes) node.disconnect();
    busEntry.effects = [];
    let tail: AudioNode = busEntry.inputNode;
    for (const effect of effects) {
      const build = webAudioEffectBuilders.get(effect.kind);
      if (build === undefined) continue;
      const stage = build(graphEntry.context, effect);
      tail.connect(stage.input);
      tail = stage.output;
      busEntry.effects.push(stage);
    }
    tail.connect(busEntry.gainNode);
    return true;
  };
  out.setBusNodeParent = (
    graph: AudioMixerGraphHandle,
    bus: AudioBusNodeHandle,
    parent: AudioBusNodeHandle | null,
  ): boolean => {
    const graphEntry = graphs.get(graph as number);
    const busEntry = getBus(graph, bus, graphs, buses);
    const parentEntry = parent === null ? null : getBus(graph, parent, graphs, buses);
    if (graphEntry === undefined || busEntry === null || (parent !== null && parentEntry === null)) return false;
    // Nothing downstream of the new parent may feed `bus`, or the buses would feed each other.
    if (parent !== null && isBusFeeding(parent, bus, buses)) return false;
    // Only the old parent's link is cut, so the bus's sends keep their taps on the same output.
    const output = busEntry.outputNode ?? busEntry.gainNode;
    output.disconnect(getBusDestination(graphEntry, busEntry, buses));
    output.connect(parentEntry === null ? graphEntry.masterGainNode : parentEntry.inputNode);
    busEntry.parent = parent;
    return true;
  };
  out.setBusNodeSend = (
    graph: AudioMixerGraphHandle,
    bus: AudioBusNodeHandle,
    target: AudioBusNodeHandle,
    gain: number,
  ): boolean => {
    const graphEntry = graphs.get(graph as number);
    const busEntry = getBus(graph, bus, graphs, buses);
    const targetEntry = getBus(graph, target, graphs, buses);
    if (graphEntry === undefined || busEntry === null || targetEntry === null) return false;
    const existing = busEntry.sends.get(target);
    if (!Number.isFinite(gain) || gain <= 0) {
      if (existing !== undefined) removeBusSend(busEntry, target, existing);
      return true;
    }
    if (isBusFeeding(target, bus, buses)) return false;
    if (existing !== undefined) {
      existing.gain.value = gain;
      return true;
    }
    // A tap after the bus's pan, so the send carries what the bus itself outputs.
    const sendNode = graphEntry.context.createGain();
    sendNode.gain.value = gain;
    (busEntry.outputNode ?? busEntry.gainNode).connect(sendNode);
    sendNode.connect(targetEntry.inputNode);
    busEntry.sends.set(target, sendNode);
    return true;
  };
  out.routeSourceToDefault = (graph: AudioMixerGraphHandle, source: AudioSourceHandle): void => {
    const entry = graphs.get(graph as number);
    const sourceNode = getSourceGainNode(webHostAudioDevice, source);
    if (entry === undefined || !belongsToContext(sourceNode, entry.context)) return;
    getSourceOutput(source, sourceNode).connect(entry.context.destination);
    destinations.set(source, entry.context.destination);
  };
  // The browser has one listener per audio context, so graphs on one device share it.
  out.setGraphListener = (graph: AudioMixerGraphHandle, listener: Readonly<AudioListener>): boolean => {
    const entry = graphs.get(graph as number);
    if (entry === undefined) return false;
    const target = entry.context.listener;
    setAudioParamValue(target.positionX, listener.x);
    setAudioParamValue(target.positionY, listener.y);
    setAudioParamValue(target.positionZ, listener.z);
    setAudioParamValue(target.forwardX, listener.forwardX);
    setAudioParamValue(target.forwardY, listener.forwardY);
    setAudioParamValue(target.forwardZ, listener.forwardZ);
    setAudioParamValue(target.upX, listener.upX);
    setAudioParamValue(target.upY, listener.upY);
    setAudioParamValue(target.upZ, listener.upZ);
    return true;
  };
  out.setSourceEmitter = (
    graph: AudioMixerGraphHandle,
    source: AudioSourceHandle,
    emitter: Readonly<AudioEmitter> | null,
  ): boolean => {
    const entry = graphs.get(graph as number);
    const sourceNode = getSourceGainNode(webHostAudioDevice, source);
    if (entry === undefined || !belongsToContext(sourceNode, entry.context)) return false;
    let spatial = positioned.get(source);
    if (emitter === null) {
      if (spatial !== undefined) removeSourcePanner(source, spatial, positioned, destinations);
      return true;
    }
    if (spatial === undefined) {
      // The panner joins after the source's own gain and takes over its route.
      const pannerNode = entry.context.createPanner();
      pannerNode.panningModel = 'equalpower';
      const destination = destinations.has(source) ? destinations.get(source)! : entry.context.destination;
      sourceNode.disconnect();
      sourceNode.connect(pannerNode);
      if (destination !== null) pannerNode.connect(destination);
      spatial = { gainNode: sourceNode, graph, pannerNode };
      positioned.set(source, spatial);
    }
    applyWebAudioEmitter(spatial.pannerNode, emitter);
    return true;
  };
}

export const webHostAudioMixer: HostAudioMixerCapability = createWebAudioMixerBackend();

interface WebAudioBusNode {
  /** The built stages of the bus's effect chain, between its input and its gain. */
  effects: WebAudioEffectStage[];
  gainNode: GainNode;
  /** Where sources and child buses enter the bus. */
  inputNode: GainNode;
  graph: AudioMixerGraphHandle;
  outputNode: StereoPannerNode | null;
  /** The bus this one feeds, or null for the graph's master. */
  parent: AudioBusNodeHandle | null;
  /** The gain tap from this bus's output into each bus it sends to. */
  sends: Map<AudioBusNodeHandle, GainNode>;
}

interface WebAudioPositionedSource {
  gainNode: GainNode;
  graph: AudioMixerGraphHandle;
  pannerNode: PannerNode;
}

interface WebAudioDeviceMixerAccess extends HostAudioDeviceCapability {
  getDeviceAudioContext(device: AudioDeviceHandle): AudioContext | null;
  getSourceGainNode(source: AudioSourceHandle): GainNode | null;
}

interface WebAudioMixerGraph {
  buses: Set<AudioBusNodeHandle>;
  context: AudioContext;
  masterGainNode: GainNode;
}

// The browser throws on a negative reference distance or rolloff, a maximum distance that is not positive,
// or an outer cone gain outside [0, 1], so each is held to what it accepts.
function applyWebAudioEmitter(pannerNode: PannerNode, emitter: Readonly<AudioEmitter>): void {
  setAudioParamValue(pannerNode.positionX, emitter.x);
  setAudioParamValue(pannerNode.positionY, emitter.y);
  setAudioParamValue(pannerNode.positionZ, emitter.z);
  const directional = emitter.directionX !== 0 || emitter.directionY !== 0 || emitter.directionZ !== 0;
  setAudioParamValue(pannerNode.orientationX, directional ? emitter.directionX : 1);
  setAudioParamValue(pannerNode.orientationY, directional ? emitter.directionY : 0);
  setAudioParamValue(pannerNode.orientationZ, directional ? emitter.directionZ : 0);
  // With no axis the cones would point along +x, so an emitter without one is made omnidirectional.
  pannerNode.coneInnerAngle = directional ? clampFinite(emitter.coneInnerAngle, 0, 360, 360) : 360;
  pannerNode.coneOuterAngle = directional ? clampFinite(emitter.coneOuterAngle, 0, 360, 360) : 360;
  pannerNode.coneOuterGain = clampFinite(emitter.coneOuterGain, 0, 1, 0);
  pannerNode.distanceModel = WEB_AUDIO_DISTANCE_MODELS[emitter.distanceModel];
  pannerNode.refDistance = clampFinite(emitter.referenceDistance, 0, Number.MAX_VALUE, 1);
  pannerNode.maxDistance = clampFinite(emitter.maxDistance, Number.MIN_VALUE, Number.MAX_VALUE, 10_000);
  pannerNode.rolloffFactor = clampFinite(emitter.rolloff, 0, Number.MAX_VALUE, 1);
}

function belongsToContext(node: GainNode | null, context: AudioContext): node is GainNode {
  return node !== null && node.context === context;
}

function destroyBus(
  graph: AudioMixerGraphHandle,
  bus: AudioBusNodeHandle,
  graphs: Map<number, WebAudioMixerGraph>,
  buses: Map<number, WebAudioBusNode>,
): void {
  const graphEntry = graphs.get(graph as number);
  const busEntry = getBus(graph, bus, graphs, buses);
  if (graphEntry === undefined || busEntry === null) return;
  busEntry.outputNode?.disconnect();
  busEntry.gainNode.disconnect();
  busEntry.inputNode.disconnect();
  for (const effect of busEntry.effects) for (const node of effect.nodes) node.disconnect();
  for (const sendNode of busEntry.sends.values()) sendNode.disconnect();
  graphEntry.buses.delete(bus);
  buses.delete(bus as number);
  // Its children feed the master instead of going silent, and sends into it are dropped.
  for (const other of buses.values()) {
    if (other.graph !== graph) continue;
    const sendNode = other.sends.get(bus);
    if (sendNode !== undefined) removeBusSend(other, bus, sendNode);
    if (other.parent !== bus) continue;
    const output = other.outputNode ?? other.gainNode;
    output.disconnect(busEntry.inputNode);
    output.connect(graphEntry.masterGainNode);
    other.parent = null;
  }
}

// Where the bus's output feeds: its parent's input, or the graph's master.
// Takes the panner out of a source's chain and returns the source to where the panner was sending it.
function removeSourcePanner(
  source: AudioSourceHandle,
  spatial: Readonly<WebAudioPositionedSource>,
  positioned: Map<AudioSourceHandle, WebAudioPositionedSource>,
  destinations: ReadonlyMap<AudioSourceHandle, AudioNode | null>,
): void {
  spatial.pannerNode.disconnect();
  spatial.gainNode.disconnect(spatial.pannerNode);
  const destination = destinations.has(source) ? destinations.get(source)! : spatial.pannerNode.context.destination;
  if (destination !== null) spatial.gainNode.connect(destination);
  positioned.delete(source);
}

function setAudioParamValue(param: AudioParam, value: number): void {
  if (Number.isFinite(value)) param.value = value;
}

function getBusDestination(
  graph: Readonly<WebAudioMixerGraph>,
  bus: Readonly<WebAudioBusNode>,
  buses: ReadonlyMap<number, WebAudioBusNode>,
): AudioNode {
  const parent = bus.parent === null ? undefined : buses.get(bus.parent as number);
  return parent === undefined ? graph.masterGainNode : parent.inputNode;
}

function getBus(
  graph: AudioMixerGraphHandle,
  bus: AudioBusNodeHandle,
  graphs: ReadonlyMap<number, WebAudioMixerGraph>,
  buses: ReadonlyMap<number, WebAudioBusNode>,
): WebAudioBusNode | null {
  if (!graphs.has(graph as number)) return null;
  const entry = buses.get(bus as number);
  return entry?.graph === graph ? entry : null;
}

function getDeviceAudioContext(
  backend: Readonly<HostAudioDeviceCapability>,
  device: AudioDeviceHandle,
): AudioContext | null {
  return hasMixerAccess(backend) ? backend.getDeviceAudioContext(device) : null;
}

function getSourceGainNode(backend: Readonly<HostAudioDeviceCapability>, source: AudioSourceHandle): GainNode | null {
  return hasMixerAccess(backend) ? backend.getSourceGainNode(source) : null;
}

function hasMixerAccess(backend: Readonly<HostAudioDeviceCapability>): backend is WebAudioDeviceMixerAccess {
  return 'getDeviceAudioContext' in backend && 'getSourceGainNode' in backend;
}

// Whether `from` reaches `to` by following parents and sends; a bus reaches itself.
function isBusFeeding(
  from: AudioBusNodeHandle,
  to: AudioBusNodeHandle,
  buses: ReadonlyMap<number, WebAudioBusNode>,
): boolean {
  const pending = [from];
  const seen = new Set<AudioBusNodeHandle>();
  while (pending.length > 0) {
    const id = pending.pop()!;
    if (id === to) return true;
    if (seen.has(id)) continue;
    seen.add(id);
    const entry = buses.get(id as number);
    if (entry === undefined) continue;
    if (entry.parent !== null) pending.push(entry.parent);
    for (const target of entry.sends.keys()) pending.push(target);
  }
  return false;
}

function removeBusSend(bus: WebAudioBusNode, target: AudioBusNodeHandle, sendNode: GainNode): void {
  (bus.outputNode ?? bus.gainNode).disconnect(sendNode);
  sendNode.disconnect();
  bus.sends.delete(target);
}

const INVALID_GRAPH = 0 as AudioMixerGraphHandle;
const INVALID_BUS = 0 as AudioBusNodeHandle;

/** One effect built as nodes: where the chain enters and leaves it, and every node to disconnect. */
interface WebAudioEffectStage {
  input: AudioNode;
  nodes: AudioNode[];
  output: AudioNode;
}

function buildWebAudioCompressor(context: AudioContext, effect: Readonly<AudioEffect>): WebAudioEffectStage {
  const compressor = effect as Readonly<AudioCompressorEffect>;
  const node = context.createDynamicsCompressor();
  // The browser bounds each parameter; values past a bound are held at it.
  node.threshold.value = clampFinite(compressor.threshold, -100, 0, -24);
  node.knee.value = clampFinite(compressor.knee, 0, 40, 6);
  node.ratio.value = clampFinite(compressor.ratio, 1, 20, 4);
  node.attack.value = clampFinite(compressor.attack, 0, 1, 0.003);
  node.release.value = clampFinite(compressor.release, 0, 1, 0.25);
  return { input: node, nodes: [node], output: node };
}

function buildWebAudioDelay(context: AudioContext, effect: Readonly<AudioEffect>): WebAudioEffectStage {
  const delay = effect as Readonly<AudioDelayEffect>;
  const time = Number.isFinite(delay.delayTime) ? Math.min(Math.max(delay.delayTime, 0), 10) : 0;
  const mix = Number.isFinite(delay.mix) ? Math.min(Math.max(delay.mix, 0), 1) : 0;
  const input = context.createGain();
  const output = context.createGain();
  const dry = context.createGain();
  const wet = context.createGain();
  const feedback = context.createGain();
  const line = context.createDelay(Math.max(time, 1));
  line.delayTime.value = time;
  dry.gain.value = 1 - mix;
  wet.gain.value = mix;
  feedback.gain.value = Number.isFinite(delay.feedback) ? Math.min(Math.max(delay.feedback, 0), 0.99) : 0;
  input.connect(dry);
  dry.connect(output);
  input.connect(line);
  line.connect(wet);
  wet.connect(output);
  line.connect(feedback);
  feedback.connect(line);
  return { input, nodes: [input, dry, wet, feedback, line, output], output };
}

// The browser's pass filters take Q in dB while the band, peak and notch types take it linear, as the
// descriptor does; its shelves use a slope of 1 and ignore Q, matching the descriptor's shelves.
function buildWebAudioFilter(context: AudioContext, effect: Readonly<AudioEffect>): WebAudioEffectStage {
  const filter = effect as Readonly<AudioFilterEffect>;
  const node = context.createBiquadFilter();
  node.type = WEB_AUDIO_FILTER_TYPES[filter.filterType] ?? 'lowpass';
  node.frequency.value = filter.frequency;
  node.gain.value = filter.gain;
  const passes = filter.filterType === AudioFilterType.LowPass || filter.filterType === AudioFilterType.HighPass;
  node.Q.value = passes ? 20 * Math.log10(Math.max(filter.q, 1e-4)) : filter.q;
  return { input: node, nodes: [node], output: node };
}

// The browser has no parametric reverb, so the tail is a convolution with an impulse response made from
// the descriptor: silence for the pre-delay, then seeded noise falling 60 dB over the decay, darkened over
// time by the damping. The seed is fixed so a descriptor always sounds the same.
function buildWebAudioReverb(context: AudioContext, effect: Readonly<AudioEffect>): WebAudioEffectStage {
  const reverb = effect as Readonly<AudioReverbEffect>;
  const mix = clampFinite(reverb.mix, 0, 1, 0.3);
  const input = context.createGain();
  const output = context.createGain();
  const dry = context.createGain();
  const wet = context.createGain();
  const convolver = context.createConvolver();
  convolver.buffer = createWebAudioReverbImpulse(context, reverb);
  dry.gain.value = 1 - mix;
  wet.gain.value = mix;
  input.connect(dry);
  dry.connect(output);
  input.connect(convolver);
  convolver.connect(wet);
  wet.connect(output);
  return { input, nodes: [input, dry, wet, convolver, output], output };
}

function clampFinite(value: number, min: number, max: number, fallback: number): number {
  return Number.isFinite(value) ? Math.min(Math.max(value, min), max) : fallback;
}

function createWebAudioReverbImpulse(context: AudioContext, reverb: Readonly<AudioReverbEffect>): AudioBuffer {
  const rate = context.sampleRate;
  const decay = clampFinite(reverb.decayTime, 0.01, 30, 1.5);
  const preDelay = clampFinite(reverb.preDelay, 0, 1, 0.02);
  const damping = clampFinite(reverb.damping, 0, 1, 0.5);
  const start = Math.round(preDelay * rate);
  const length = start + Math.max(1, Math.round(decay * rate));
  const impulse = context.createBuffer(2, length, rate);
  for (let channel = 0; channel < 2; channel++) {
    const samples = impulse.getChannelData(channel);
    let seed = 0x9e3779b9 ^ (channel + 1);
    let smoothed = 0;
    for (let index = start; index < length; index++) {
      seed = (Math.imul(seed, 1664525) + 1013904223) >>> 0;
      const noise = seed / 0x80000000 - 1;
      const elapsed = (index - start) / rate;
      const darkening = damping * Math.min(elapsed / decay, 1);
      smoothed = smoothed * darkening + noise * (1 - darkening);
      samples[index] = smoothed * Math.pow(10, (-3 * elapsed) / decay);
    }
  }
  return impulse;
}

const WEB_AUDIO_DISTANCE_MODELS: Readonly<Record<AudioDistanceModel, DistanceModelType>> = {
  [AudioDistanceModel.Exponential]: 'exponential',
  [AudioDistanceModel.Inverse]: 'inverse',
  [AudioDistanceModel.Linear]: 'linear',
};

const WEB_AUDIO_FILTER_TYPES: Readonly<Record<string, BiquadFilterType>> = {
  [AudioFilterType.BandPass]: 'bandpass',
  [AudioFilterType.HighPass]: 'highpass',
  [AudioFilterType.HighShelf]: 'highshelf',
  [AudioFilterType.LowPass]: 'lowpass',
  [AudioFilterType.LowShelf]: 'lowshelf',
  [AudioFilterType.Notch]: 'notch',
  [AudioFilterType.Peak]: 'peaking',
};

const webAudioEffectBuilders: ReadonlyMap<
  string,
  (context: AudioContext, effect: Readonly<AudioEffect>) => WebAudioEffectStage
> = new Map([
  [AUDIO_COMPRESSOR_EFFECT_KIND, buildWebAudioCompressor],
  [AUDIO_DELAY_EFFECT_KIND, buildWebAudioDelay],
  [AUDIO_FILTER_EFFECT_KIND, buildWebAudioFilter],
  [AUDIO_REVERB_EFFECT_KIND, buildWebAudioReverb],
]);
