import type { AudioEffect } from '@flighthq/audio-effects/contract';
import type {
  AudioBusNodeHandle,
  AudioDeviceHandle,
  AudioMixerGraphHandle,
  AudioSourceHandle,
} from '@flighthq/host/contract';
import { AudioDistanceModel } from '@flighthq/media/contract';
import type {
  AudioEmitter,
  AudioListener,
  HostAudioDeviceCapability,
  HostAudioMixerCapability,
} from '@flighthq/media/contract';

import { webHostAudioDevice } from './webAudioDevice.ts';
import type { WebAudioEffectStage } from './webAudioEffect.ts';
import { clampWebAudioValue, connectWebAudioEffectChain, isWebAudioEffectKindSupported } from './webAudioEffect.ts';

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

  const reconnectSends = (source: AudioSourceHandle, output: AudioNode): void => {
    for (const bus of buses.values()) {
      const tap = bus.sourceSends.get(source);
      if (tap !== undefined) output.connect(tap);
    }
  };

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
    for (const bus of entry.buses) destroyBus(graph, bus, graphs, buses, getSourceOutput);
    for (const [source, spatial] of positioned) {
      if (spatial.graph === graph) removeSourcePanner(source, spatial, positioned, destinations, reconnectSends);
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
    buses.set(bus as number, {
      effects: [],
      gainNode,
      graph,
      inputNode,
      outputNode,
      parent: null,
      sends: new Map(),
      sourceSends: new Map(),
    });
    entry.buses.add(bus);
    return bus;
  };

  out.destroyBusNode = (graph: AudioMixerGraphHandle, bus: AudioBusNodeHandle): void => {
    destroyBus(graph, bus, graphs, buses, getSourceOutput);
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
    reconnectSends(source, output);
    output.connect(busEntry.inputNode);
    destinations.set(source, busEntry.inputNode);
  };

  out.unrouteSource = (graph: AudioMixerGraphHandle, source: AudioSourceHandle): void => {
    const entry = graphs.get(graph as number);
    const sourceNode = getSourceGainNode(webHostAudioDevice, source);
    if (entry === undefined || !belongsToContext(sourceNode, entry.context)) return;
    const output = getSourceOutput(source, sourceNode);
    output.disconnect();
    reconnectSends(source, output);
    destinations.set(source, null);
  };

  out.isEffectKindSupported = isWebAudioEffectKindSupported;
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
    busEntry.effects = connectWebAudioEffectChain(graphEntry.context, busEntry.inputNode, effects, busEntry.gainNode);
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
  out.setSourceSend = (graph, source, target, gain): boolean => {
    const bus = getBus(graph, target, graphs, buses);
    if (bus === null || !hasMixerAccess(webHostAudioDevice)) return false;
    const sourceNode = webHostAudioDevice.getSourceGainNode(source, () => {
      for (const entry of buses.values()) {
        entry.sourceSends.get(source)?.disconnect();
        entry.sourceSends.delete(source);
      }
      positioned.get(source)?.pannerNode.disconnect();
      positioned.delete(source);
      destinations.delete(source);
    });
    if (!belongsToContext(sourceNode, bus.inputNode.context as AudioContext)) return false;
    const output = getSourceOutput(source, sourceNode);
    let tap = bus.sourceSends.get(source);
    if (!Number.isFinite(gain) || gain <= 0) {
      if (tap !== undefined) {
        output.disconnect(tap);
        tap.disconnect();
        bus.sourceSends.delete(source);
      }
    } else {
      if (tap === undefined) {
        tap = sourceNode.context.createGain();
        bus.sourceSends.set(source, tap);
        output.connect(tap);
        tap.connect(bus.inputNode);
      }
      tap.gain.value = gain;
    }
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
      if (spatial !== undefined) removeSourcePanner(source, spatial, positioned, destinations, reconnectSends);
      return true;
    }
    if (spatial === undefined) {
      // The panner joins after the source's own gain and takes over its route.
      const pannerNode = entry.context.createPanner();
      pannerNode.panningModel = 'equalpower';
      const destination = destinations.has(source) ? destinations.get(source)! : entry.context.destination;
      sourceNode.disconnect();
      sourceNode.connect(pannerNode);
      reconnectSends(source, pannerNode);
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
  sourceSends: Map<AudioSourceHandle, GainNode>;
}

interface WebAudioPositionedSource {
  gainNode: GainNode;
  graph: AudioMixerGraphHandle;
  pannerNode: PannerNode;
}

interface WebAudioDeviceMixerAccess extends HostAudioDeviceCapability {
  getDeviceAudioContext(device: AudioDeviceHandle): AudioContext | null;
  getSourceGainNode(source: AudioSourceHandle, releaseMixer?: () => void): GainNode | null;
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
  pannerNode.coneInnerAngle = directional ? clampWebAudioValue(emitter.coneInnerAngle, 0, 360, 360) : 360;
  pannerNode.coneOuterAngle = directional ? clampWebAudioValue(emitter.coneOuterAngle, 0, 360, 360) : 360;
  pannerNode.coneOuterGain = clampWebAudioValue(emitter.coneOuterGain, 0, 1, 0);
  pannerNode.distanceModel = WEB_AUDIO_DISTANCE_MODELS[emitter.distanceModel];
  pannerNode.refDistance = clampWebAudioValue(emitter.referenceDistance, 0, Number.MAX_VALUE, 1);
  pannerNode.maxDistance = clampWebAudioValue(emitter.maxDistance, Number.MIN_VALUE, Number.MAX_VALUE, 10_000);
  pannerNode.rolloffFactor = clampWebAudioValue(emitter.rolloff, 0, Number.MAX_VALUE, 1);
}

function belongsToContext(node: GainNode | null, context: AudioContext): node is GainNode {
  return node !== null && node.context === context;
}

function destroyBus(
  graph: AudioMixerGraphHandle,
  bus: AudioBusNodeHandle,
  graphs: Map<number, WebAudioMixerGraph>,
  buses: Map<number, WebAudioBusNode>,
  getSourceOutput: (source: AudioSourceHandle, gainNode: GainNode) => AudioNode,
): void {
  const graphEntry = graphs.get(graph as number);
  const busEntry = getBus(graph, bus, graphs, buses);
  if (graphEntry === undefined || busEntry === null) return;
  busEntry.outputNode?.disconnect();
  busEntry.gainNode.disconnect();
  busEntry.inputNode.disconnect();
  for (const effect of busEntry.effects) for (const node of effect.nodes) node.disconnect();
  for (const sendNode of busEntry.sends.values()) sendNode.disconnect();
  for (const [source, tap] of busEntry.sourceSends) {
    const gain = getSourceGainNode(webHostAudioDevice, source);
    if (gain !== null) getSourceOutput(source, gain).disconnect(tap);
    tap.disconnect();
  }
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
  reconnectSends: (source: AudioSourceHandle, output: AudioNode) => void,
): void {
  spatial.pannerNode.disconnect();
  spatial.gainNode.disconnect(spatial.pannerNode);
  reconnectSends(source, spatial.gainNode);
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

const WEB_AUDIO_DISTANCE_MODELS: Readonly<Record<AudioDistanceModel, DistanceModelType>> = {
  [AudioDistanceModel.Exponential]: 'exponential',
  [AudioDistanceModel.Inverse]: 'inverse',
  [AudioDistanceModel.Linear]: 'linear',
};
