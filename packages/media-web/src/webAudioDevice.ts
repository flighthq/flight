import type { AudioEffect } from '@flighthq/audio-effects/contract';
import type { AudioBufferHandle, AudioDeviceHandle, AudioSourceHandle } from '@flighthq/host/contract';
import type { HostAudioDeviceCapability, HostAudioStreamCapability } from '@flighthq/media/contract';

import type { WebAudioEffectStage } from './webAudioEffect.ts';
import { connectWebAudioEffectChain, isWebAudioEffectKindSupported } from './webAudioEffect.ts';
import { createPcmStreamProcessorSource, PCM_STREAM_PROCESSOR_NAME } from './webAudioStreamProcessor.ts';

/**
 * The Web Audio implementation of the audio device seam.
 *
 * It lives here rather than in `@flighthq/media` because every value it touches — AudioContext,
 * GainNode, AudioBufferSourceNode, StereoPannerNode — is a browser type, and portable media may hold
 * only handles. The handles it hands back are opaque integers; the node graph behind them crosses the
 * seam only through the resolvers below, which exist for callers that are already web-bound and need
 * to wire these sources into a graph of their own.
 */
function createWebAudioDeviceBackend(): WebAudioBackendPair {
  let nextHandle = 1;
  const devices = new Map<number, AudioContext>();
  const buffers = new Map<number, AudioBuffer>();
  const sources = new Map<number, AudioSourceEntry>();

  function handle(): number {
    return nextHandle++;
  }

  const out = {} as HostAudioDeviceCapability & AudioDeviceBackendWebExtension;
  initializeWebAudioDeviceBackend(out, devices, buffers, sources, handle);
  const stream = {} as HostAudioStreamCapability;
  initializeWebAudioStreamBackend(stream, devices, sources, handle);
  return { device: out, stream };
}

/**
 * The AudioContext behind a device handle, or null when this backend did not create it.
 *
 * The sibling of the two source-node resolvers, and the seam a web-bound caller needs to build its own
 * node graph on the same context — a mixer, an analyser, a worklet. Portable code never calls it: it
 * holds a handle and has no type to receive the result into.
 *
 * Note the near-twin below it: this exported helper is `getAudioDeviceContext` and takes the provider
 * first, while the runtime extension property it narrows to is `getDeviceAudioContext` and takes only
 * the handle. Use this one unless you are already narrowing the singleton structurally.
 */
export function getAudioDeviceContext(
  backend: Readonly<HostAudioDeviceCapability>,
  device: AudioDeviceHandle,
): AudioContext | null {
  if (isContextExtendedBackend(backend)) return backend.getDeviceAudioContext(device);
  return null;
}

export function getAudioSourceBufferSourceNode(
  backend: Readonly<HostAudioDeviceCapability>,
  source: AudioSourceHandle,
): AudioBufferSourceNode | null {
  if (isSourceNodeExtendedBackend(backend)) return backend.getSourceBufferSourceNode(source);
  return null;
}

export function getAudioSourceGainNode(
  backend: Readonly<HostAudioDeviceCapability>,
  source: AudioSourceHandle,
): GainNode | null {
  if (isSourceNodeExtendedBackend(backend)) return backend.getSourceGainNode(source);
  return null;
}

export function hasAudioDeviceWebNodeAccess(backend: Readonly<HostAudioDeviceCapability>): boolean {
  return isSourceNodeExtendedBackend(backend);
}

function initializeWebAudioDeviceBackend(
  out: HostAudioDeviceCapability & AudioDeviceBackendWebExtension,
  devices: Map<number, AudioContext>,
  buffers: Map<number, AudioBuffer>,
  sources: Map<number, AudioSourceEntry>,
  handle: () => number,
): void {
  out.createBuffer = (
    device: AudioDeviceHandle,
    channels: number,
    length: number,
    sampleRate: number,
    data: readonly Float32Array[],
  ): AudioBufferHandle => {
    const context = devices.get(device as number);
    if (context === undefined) return 0 as AudioBufferHandle;
    const audioBuffer = new AudioBuffer({ length, numberOfChannels: channels, sampleRate });
    for (let i = 0; i < channels; i++) {
      if (i < data.length) audioBuffer.copyToChannel(new Float32Array(data[i]), i);
    }
    const h = handle() as unknown as AudioBufferHandle;
    buffers.set(h as number, audioBuffer);
    return h;
  };

  out.createDevice = (sampleRate: number): AudioDeviceHandle => {
    const context = new AudioContext({ sampleRate });
    const h = handle() as unknown as AudioDeviceHandle;
    devices.set(h as number, context);
    return h;
  };

  out.createSource = (device: AudioDeviceHandle, buffer: AudioBufferHandle): AudioSourceHandle => {
    const context = devices.get(device as number);
    const audioBuffer = buffers.get(buffer as number);
    if (context === undefined || audioBuffer === undefined) return 0 as AudioSourceHandle;
    const gainNode = context.createGain();
    gainNode.connect(context.destination);
    const pannerNode = context.createStereoPanner();
    pannerNode.connect(gainNode);
    const h = handle() as unknown as AudioSourceHandle;
    sources.set(h as number, {
      buffer: audioBuffer,
      context,
      effectInput: null,
      effects: [],
      gainNode,
      pannerNode,
      onEnded: null,
      sourceNode: null,
      state: 'stopped',
      stream: null,
    });
    return h;
  };

  out.destroyBuffer = (buffer: AudioBufferHandle): void => {
    buffers.delete(buffer as number);
  };

  out.destroyDevice = (device: AudioDeviceHandle): void => {
    const context = devices.get(device as number);
    if (context === undefined) return;
    context.close().catch(() => {});
    devices.delete(device as number);
  };

  out.destroySource = (source: AudioSourceHandle): void => {
    const s = sources.get(source as number);
    if (s === undefined) return;
    s.onEnded = null;
    if (s.stream !== null) closeStream(s.stream);
    if (s.sourceNode !== null) {
      s.sourceNode.onended = null;
      if (s.state === 'playing') {
        try {
          assertSyncVoid(s.sourceNode.stop());
        } catch {
          // already stopped
        }
      }
      s.sourceNode.disconnect();
    }
    s.effectInput?.disconnect();
    for (const stage of s.effects) for (const node of stage.nodes) node.disconnect();
    s.pannerNode.disconnect();
    s.releaseMixer?.();
    s.gainNode.disconnect();
    sources.delete(source as number);
  };

  out.fadeSourceGain = (source: AudioSourceHandle, targetGain: number, durationMs: number): void => {
    const s = sources.get(source as number);
    if (s === undefined) return;
    // Read the clock here rather than taking it as a parameter: the context that schedules the ramp is
    // the one that owns the timebase, so a caller can neither supply a useful value nor get it wrong.
    const now = s.context.currentTime;
    const gain = s.gainNode.gain;
    // Cancel then pin: without setValueAtTime the ramp would start from whatever value a previously
    // cancelled automation left behind, which is not necessarily what is audible right now.
    gain.cancelScheduledValues(now);
    gain.setValueAtTime(gain.value, now);
    gain.linearRampToValueAtTime(targetGain, now + durationMs / 1000);
  };

  out.getDeviceTime = (device: AudioDeviceHandle): number => {
    const context = devices.get(device as number);
    return context !== undefined ? context.currentTime : 0;
  };

  out.getDeviceAudioContext = (device: AudioDeviceHandle): AudioContext | null => {
    return devices.get(device as number) ?? null;
  };

  out.getSourceBufferSourceNode = (source: AudioSourceHandle): AudioBufferSourceNode | null => {
    const s = sources.get(source as number);
    return s?.sourceNode ?? null;
  };

  out.getSourceGainNode = (source: AudioSourceHandle, releaseMixer?: () => void): GainNode | null => {
    const s = sources.get(source as number);
    if (s !== undefined && releaseMixer !== undefined) s.releaseMixer = releaseMixer;
    return s?.gainNode ?? null;
  };

  out.onSourceEnded = (source: AudioSourceHandle, callback: (() => void) | null): void => {
    const s = sources.get(source as number);
    if (s === undefined) return;
    s.onEnded = callback;
  };

  out.resumeDevice = (device: AudioDeviceHandle): void => {
    const context = devices.get(device as number);
    if (context !== undefined) context.resume().catch(() => {});
  };

  out.suspendDevice = (device: AudioDeviceHandle): void => {
    const context = devices.get(device as number);
    if (context !== undefined) context.suspend().catch(() => {});
  };

  out.isSourceEffectKindSupported = isWebAudioEffectKindSupported;
  // The chain sits between the source's frames and its pan and gain.
  out.setSourceEffects = (source: AudioSourceHandle, effects: readonly Readonly<AudioEffect>[]): boolean => {
    const s = sources.get(source as number);
    if (s === undefined) return false;
    for (const stage of s.effects) for (const node of stage.nodes) node.disconnect();
    if (s.effectInput === null) {
      s.effectInput = s.context.createGain();
      const producer: AudioNode | null = s.sourceNode ?? s.stream?.node ?? null;
      if (producer !== null) {
        producer.disconnect();
        producer.connect(s.effectInput);
      }
    } else {
      s.effectInput.disconnect();
    }
    s.effects = connectWebAudioEffectChain(s.context, s.effectInput, effects, s.pannerNode);
    return true;
  };

  out.setSourceGain = (source: AudioSourceHandle, gain: number): void => {
    const s = sources.get(source as number);
    if (s === undefined) return;
    s.gainNode.gain.value = gain;
  };

  out.setSourcePan = (source: AudioSourceHandle, pan: number): void => {
    const s = sources.get(source as number);
    if (s === undefined) return;
    s.pannerNode.pan.value = pan;
  };

  out.setSourcePlaybackRate = (source: AudioSourceHandle, rate: number): void => {
    const s = sources.get(source as number);
    if (s === undefined || s.sourceNode === null) return;
    s.sourceNode.playbackRate.value = rate;
  };

  out.startSource = (source: AudioSourceHandle, offset: number, duration: number): void => {
    const s = sources.get(source as number);
    if (s === undefined) return;
    if (s.stream !== null) {
      setStreamPlaying(s.stream, true);
      return;
    }
    if (s.buffer === null) return;
    if (s.sourceNode !== null) {
      s.sourceNode.onended = null;
      try {
        s.sourceNode.stop();
      } catch {
        // already stopped
      }
      s.sourceNode.disconnect();
    }
    const sourceNode = s.context.createBufferSource();
    sourceNode.buffer = s.buffer;
    sourceNode.connect(s.effectInput ?? s.pannerNode);
    sourceNode.onended = () => {
      s.state = 'stopped';
      s.sourceNode = null;
      if (s.onEnded !== null) s.onEnded();
    };
    s.sourceNode = sourceNode;
    s.state = 'playing';
    if (duration > 0) sourceNode.start(0, offset, duration);
    else sourceNode.start(0, offset);
  };

  out.stopSource = (source: AudioSourceHandle): void => {
    const s = sources.get(source as number);
    if (s !== undefined && s.stream !== null) {
      setStreamPlaying(s.stream, false);
      return;
    }
    if (s === undefined || s.sourceNode === null) return;
    s.sourceNode.onended = null;
    try {
      s.sourceNode.stop();
    } catch {
      // already stopped
    }
    s.sourceNode.disconnect();
    s.sourceNode = null;
    s.state = 'stopped';
  };
}

// Runs the stream's refill listener once when it plays at or below its low-water length. It runs on the
// main thread, from a worklet report or a microtask, never inside the worklet.
function checkStreamNeedsSamples(stream: AudioStreamEntry): void {
  const needs = stream.needsSamples;
  if (needs === null || !needs.armed || !stream.playing || stream.closed) return;
  if (Math.max(0, stream.queued - stream.played) > needs.lowWaterLength) return;
  needs.armed = false;
  needs.listener();
}

function closeStream(stream: AudioStreamEntry): void {
  stream.closed = true;
  stream.waiting = [];
  if (stream.node === null) return;
  stream.node.port.onmessage = null;
  stream.node.port.postMessage({ type: 'close' });
  stream.node.port.close();
  stream.node.disconnect();
  stream.node = null;
}

function connectStreamNode(
  stream: AudioStreamEntry,
  context: AudioContext,
  entry: Readonly<AudioSourceEntry>,
  sampleRate: number,
): void {
  if (stream.closed) return;
  const node = new AudioWorkletNode(context, PCM_STREAM_PROCESSOR_NAME, {
    numberOfInputs: 0,
    numberOfOutputs: 1,
    outputChannelCount: [2],
    processorOptions: { channels: stream.channels, sampleRate },
  });
  node.port.onmessage = (event: MessageEvent<{ type: string; frames: number }>): void => {
    if (event.data.type !== 'played') return;
    stream.played += event.data.frames;
    checkStreamNeedsSamples(stream);
  };
  node.connect(entry.effectInput ?? entry.pannerNode);
  stream.node = node;
  for (const samples of stream.waiting) node.port.postMessage({ type: 'queue', samples }, [samples.buffer]);
  stream.waiting = [];
  if (stream.playing) node.port.postMessage({ type: 'play' });
}

// The stream half of the web backend. It shares the device backend's maps, so a stream source is an
// ordinary source to every device and mixer operation: its gain and panner nodes are the ones a clip
// source has. Its samples render in an audio worklet loaded once per context from a generated module.
function initializeWebAudioStreamBackend(
  out: HostAudioStreamCapability,
  devices: Map<number, AudioContext>,
  sources: Map<number, AudioSourceEntry>,
  handle: () => number,
): void {
  const modules = new WeakMap<AudioContext, Promise<void>>();

  function loadModule(context: AudioContext): Promise<void> {
    let loaded = modules.get(context);
    if (loaded === undefined) {
      const url = URL.createObjectURL(new Blob([createPcmStreamProcessorSource()], { type: 'text/javascript' }));
      loaded = context.audioWorklet.addModule(url).finally(() => URL.revokeObjectURL(url));
      modules.set(context, loaded);
    }
    return loaded;
  }

  out.createStreamSource = (device: AudioDeviceHandle, channels: number, sampleRate: number): AudioSourceHandle => {
    const context = devices.get(device as number);
    if (context === undefined || context.audioWorklet === undefined) return 0 as AudioSourceHandle;
    if (!Number.isInteger(channels) || channels <= 0 || !(sampleRate > 0) || !Number.isFinite(sampleRate)) {
      return 0 as AudioSourceHandle;
    }
    const gainNode = context.createGain();
    gainNode.connect(context.destination);
    const pannerNode = context.createStereoPanner();
    pannerNode.connect(gainNode);
    const stream: AudioStreamEntry = {
      channels,
      closed: false,
      needsSamples: null,
      node: null,
      playing: false,
      played: 0,
      queued: 0,
      waiting: [],
    };
    const h = handle() as unknown as AudioSourceHandle;
    const entry: AudioSourceEntry = {
      buffer: null,
      context,
      effectInput: null,
      effects: [],
      gainNode,
      onEnded: null,
      pannerNode,
      sourceNode: null,
      state: 'stopped',
      stream,
    };
    sources.set(h as number, entry);
    loadModule(context).then(
      () => connectStreamNode(stream, context, entry, sampleRate),
      () => closeStream(stream),
    );
    return h;
  };

  out.getStreamPendingLength = (source: AudioSourceHandle): number => {
    const stream = sources.get(source as number)?.stream;
    return stream === undefined || stream === null ? 0 : Math.max(0, stream.queued - stream.played);
  };

  out.getStreamPosition = (source: AudioSourceHandle): number => {
    return sources.get(source as number)?.stream?.played ?? 0;
  };

  out.onStreamNeedsSamples = (
    source: AudioSourceHandle,
    lowWaterLength: number,
    listener: (() => void) | null,
  ): void => {
    const stream = sources.get(source as number)?.stream;
    if (stream === undefined || stream === null) return;
    const needs = listener === null ? null : { armed: true, listener, lowWaterLength };
    stream.needsSamples = needs;
    // A stream already dry gets no worklet report, so the first check runs off the caller's stack.
    if (needs !== null) queueMicrotask(() => stream.needsSamples === needs && checkStreamNeedsSamples(stream));
  };

  out.queueStreamSamples = (source: AudioSourceHandle, samples: ArrayLike<number>): boolean => {
    const stream = sources.get(source as number)?.stream;
    if (stream === undefined || stream === null || stream.closed || samples.length % stream.channels !== 0) {
      return false;
    }
    if (samples.length === 0) return true;
    // Copied, so the caller keeps its array and the copy can be transferred to the worklet.
    const copy = Float32Array.from(samples);
    stream.queued += copy.length / stream.channels;
    const needs = stream.needsSamples;
    if (needs !== null && stream.queued - stream.played > needs.lowWaterLength) needs.armed = true;
    if (stream.node === null) stream.waiting.push(copy);
    else stream.node.port.postMessage({ type: 'queue', samples: copy }, [copy.buffer]);
    return true;
  };
}

// The web-only surface the backend carries as runtime properties, split by CAPABILITY rather than
// kept as one block. Each resolver narrows to the piece it actually calls, so a partial extension —
// one carrying the source nodes but no context, say — degrades to a null answer for the capability it
// lacks instead of passing a guard that vouched for a member it never had. A single combined
// predicate is how the context resolver once threw: it was vouched for by evidence about two other
// methods.
interface AudioDeviceContextExtension extends HostAudioDeviceCapability {
  getDeviceAudioContext(device: AudioDeviceHandle): AudioContext | null;
}

interface AudioDeviceSourceNodeExtension extends HostAudioDeviceCapability {
  getSourceBufferSourceNode(source: AudioSourceHandle): AudioBufferSourceNode | null;
  getSourceGainNode(source: AudioSourceHandle, releaseMixer?: () => void): GainNode | null;
}

interface AudioDeviceBackendWebExtension extends AudioDeviceContextExtension, AudioDeviceSourceNodeExtension {}

interface AudioSourceEntry {
  releaseMixer?: () => void;
  // The decoded clip a buffer source plays; null for a stream source.
  buffer: AudioBuffer | null;
  context: AudioContext;
  // Where the source's frames enter its effect chain, made the first time it is given one; until then
  // they go straight to the panner.
  effectInput: GainNode | null;
  effects: WebAudioEffectStage[];
  gainNode: GainNode;
  onEnded: (() => void) | null;
  pannerNode: StereoPannerNode;
  sourceNode: AudioBufferSourceNode | null;
  state: 'playing' | 'stopped';
  stream: AudioStreamEntry | null;
}

// Main-thread state of one stream source. Samples queued before the worklet node exists wait in
// `waiting`; `queued` and `played` count frames, `played` as last reported by the worklet.
interface AudioStreamEntry {
  channels: number;
  closed: boolean;
  needsSamples: AudioStreamNeedsSamples | null;
  node: AudioWorkletNode | null;
  playing: boolean;
  played: number;
  queued: number;
  waiting: Float32Array[];
}

// A stream's refill listener; `armed` drops when it runs and rises once queued frames climb above the mark.
interface AudioStreamNeedsSamples {
  armed: boolean;
  listener: () => void;
  lowWaterLength: number;
}

interface WebAudioBackendPair {
  device: HostAudioDeviceCapability;
  stream: HostAudioStreamCapability;
}

// typeof rather than `in`: a property that exists but is not callable passes an `in` check and then
// throws at the call, which is the same failure by a different route.
function isContextExtendedBackend(
  backend: Readonly<HostAudioDeviceCapability>,
): backend is AudioDeviceContextExtension {
  return typeof (backend as Partial<AudioDeviceContextExtension>).getDeviceAudioContext === 'function';
}

function setStreamPlaying(stream: AudioStreamEntry, playing: boolean): void {
  stream.playing = playing;
  if (stream.node !== null) stream.node.port.postMessage({ type: playing ? 'play' : 'pause' });
  if (playing) queueMicrotask(() => checkStreamNeedsSamples(stream));
}

function isSourceNodeExtendedBackend(
  backend: Readonly<HostAudioDeviceCapability>,
): backend is AudioDeviceSourceNodeExtension {
  const candidate = backend as Partial<AudioDeviceSourceNodeExtension>;
  return typeof candidate.getSourceGainNode === 'function' && typeof candidate.getSourceBufferSourceNode === 'function';
}

type IsAny<T> = 0 extends 1 & T ? true : false;
function assertSyncVoid<T>(value: T & (IsAny<T> extends true ? never : T extends void ? unknown : never)): void {
  void value;
}

// Published on the Host rather than installed into the media package, so a caller selects this device
// backend by passing the host that carries it.
const webAudioBackends: WebAudioBackendPair = createWebAudioDeviceBackend();

export const webHostAudioDevice: HostAudioDeviceCapability = webAudioBackends.device;

// The streamed-PCM capability of the same backend: its sources live beside webHostAudioDevice's, so the
// device and mixer operations act on them. Absent worklet support refuses each stream source.
export const webHostAudioStream: HostAudioStreamCapability = webAudioBackends.stream;
