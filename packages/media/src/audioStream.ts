import type { AudioEffect } from '@flighthq/audio-effects/contract';
import type { AudioDeviceHandle, AudioSourceHandle } from '@flighthq/host/contract';
import { clamp } from '@flighthq/math/contract';
import { createSignal, emitSignal } from '@flighthq/signals/contract';

import type { AudioStream, HostAudioDeviceCapability, HostAudioStreamCapability } from './types.ts';

// Allocates a stopped stream for interleaved PCM with the given channel count and sample rate, at unit
// gain and centre pan. It owns no host source until playAudioStream.
export function createAudioStream(channels: number, sampleRate: number): AudioStream {
  return {
    channels,
    gain: 1,
    lowWaterLength: 0,
    muted: false,
    onNeedsSamples: createSignal(),
    pan: 0,
    sampleRate,
    state: 'stopped',
  };
}

// Releases the stream's host source and its queued frames and leaves the stream stopped. Later reads
// return 0 and later writes change only the stream's fields until it is played again. Repeated teardown
// is inert.
export function destroyAudioStream(stream: AudioStream): void {
  stream.state = 'stopped';
  const runtime = streamRuntime.get(stream);
  if (runtime === undefined) return;
  streamRuntime.delete(stream);
  runtime.backend.destroySource(runtime.sourceHandle);
}

// Frames queued on the stream and not yet rendered; 0 once the stream is destroyed.
/** The stream's ordered effect chain, as last set by `setAudioStreamEffects`. */
export function getAudioStreamEffects(stream: Readonly<AudioStream>): Readonly<AudioEffect>[] {
  return [...(streamEffects.get(stream) ?? [])];
}

export function getAudioStreamPendingLength(stream: Readonly<AudioStream>): number {
  const runtime = streamRuntime.get(stream);
  return runtime === undefined ? 0 : runtime.streamBackend.getStreamPendingLength(runtime.sourceHandle);
}

// Queued frames the stream has played; 0 once the stream is destroyed. The position does not advance
// while the stream is paused or while its queue is empty, so it measures delivered audio.
export function getAudioStreamPosition(stream: Readonly<AudioStream>): number {
  const runtime = streamRuntime.get(stream);
  return runtime === undefined ? 0 : runtime.streamBackend.getStreamPosition(runtime.sourceHandle);
}

// The stream's host source handle, or the zero handle once the stream is destroyed.
export function getAudioStreamSourceHandle(stream: Readonly<AudioStream>): AudioSourceHandle {
  return streamRuntime.get(stream)?.sourceHandle ?? INVALID_SOURCE;
}

export function isAudioStreamPlaying(stream: Readonly<AudioStream>): boolean {
  return stream.state === 'playing';
}

// Stops rendering while keeping the queued frames and the position, so resumeAudioStream continues from
// the next queued frame.
export function pauseAudioStream(stream: AudioStream): void {
  if (stream.state !== 'playing') return;
  stream.state = 'paused';
  const runtime = streamRuntime.get(stream);
  if (runtime !== undefined) runtime.backend.stopSource(runtime.sourceHandle);
}

// Starts a stream on `device`: creates its host stream source, applies the stream's gain, mute, pan and
// mixer-bus route, starts the source and resumes the device, as starting a clip channel does. Returns false, changing
// nothing, when the stream already owns a source, its channel count is not a positive integer or its
// sample rate is not positive, or the host refuses the device or format. A destroyed stream may be
// played again.
export function playAudioStream(
  hostAudioDevice: Readonly<HostAudioDeviceCapability>,
  hostAudioStream: Readonly<HostAudioStreamCapability>,
  device: AudioDeviceHandle,
  stream: AudioStream,
): boolean {
  if (streamRuntime.has(stream)) return false;
  if (!Number.isInteger(stream.channels) || stream.channels <= 0 || !(stream.sampleRate > 0)) return false;
  const sourceHandle = hostAudioStream.createStreamSource(device, stream.channels, stream.sampleRate);
  if (sourceHandle === INVALID_SOURCE) return false;
  hostAudioDevice.setSourceGain(sourceHandle, stream.muted ? 0 : stream.gain);
  hostAudioDevice.setSourcePan(sourceHandle, stream.pan);
  // A new source starts with no effects, so only a non-empty chain needs applying.
  const effects = streamEffects.get(stream);
  if (effects !== undefined && effects.length > 0) hostAudioDevice.setSourceEffects?.(sourceHandle, effects);
  streamRoutes.get(stream)?.(sourceHandle);
  hostAudioStream.onStreamNeedsSamples?.(sourceHandle, stream.lowWaterLength, () =>
    emitSignal(stream.onNeedsSamples, undefined),
  );
  stream.state = 'playing';
  streamRuntime.set(stream, { backend: hostAudioDevice, device, sourceHandle, streamBackend: hostAudioStream });
  hostAudioDevice.startSource(sourceHandle, 0, 0);
  hostAudioDevice.resumeDevice(device);
  return true;
}

// Appends interleaved samples after the frames already queued. Returns false, queueing nothing, once the
// stream is destroyed or when `samples` is not a whole number of frames.
export function queueAudioStreamSamples(stream: Readonly<AudioStream>, samples: ArrayLike<number>): boolean {
  if (samples.length % stream.channels !== 0) return false;
  const runtime = streamRuntime.get(stream);
  if (runtime === undefined) return false;
  return runtime.streamBackend.queueStreamSamples(runtime.sourceHandle, samples);
}

// Restarts rendering of a paused stream from its next queued frame and resumes its device.
export function resumeAudioStream(stream: AudioStream): void {
  if (stream.state !== 'paused') return;
  const runtime = streamRuntime.get(stream);
  if (runtime === undefined) return;
  stream.state = 'playing';
  runtime.backend.startSource(runtime.sourceHandle, 0, 0);
  runtime.backend.resumeDevice(runtime.device);
}

// Sets the stream's gain through the same per-source path as a clip. A muted stream keeps the value and
// applies it on unmute.
/**
 * Replaces the ordered effect chain the stream applies before its gain and pan, on its playing source and on
 * every source it later plays on, as `setAudioChannelEffects` does for a channel. Returns whether the host
 * applies effects on voices; a stopped stream keeps the chain for its next play and returns false.
 */
export function setAudioStreamEffects(
  stream: Readonly<AudioStream>,
  effects: readonly Readonly<AudioEffect>[],
): boolean {
  const chain = [...effects];
  streamEffects.set(stream, chain);
  const runtime = streamRuntime.get(stream);
  if (runtime === undefined || runtime.backend.setSourceEffects === undefined) return false;
  return runtime.backend.setSourceEffects(runtime.sourceHandle, chain);
}

export function setAudioStreamGain(stream: AudioStream, value: number): number {
  stream.gain = value;
  const runtime = streamRuntime.get(stream);
  if (!stream.muted && runtime !== undefined) runtime.backend.setSourceGain(runtime.sourceHandle, value);
  return value;
}

// Sets the pending-frame count at or below which `onNeedsSamples` fires, and applies it to the live
// source when the stream owns one. Returns the stored value.
export function setAudioStreamLowWaterLength(stream: AudioStream, value: number): number {
  stream.lowWaterLength = value;
  const runtime = streamRuntime.get(stream);
  runtime?.streamBackend.onStreamNeedsSamples?.(runtime.sourceHandle, value, () =>
    emitSignal(stream.onNeedsSamples, undefined),
  );
  return value;
}

// Silences the stream without changing `gain`. A muted stream keeps rendering and advancing.
export function setAudioStreamMuted(stream: AudioStream, value: boolean): boolean {
  stream.muted = value;
  const runtime = streamRuntime.get(stream);
  if (runtime !== undefined) runtime.backend.setSourceGain(runtime.sourceHandle, value ? 0 : stream.gain);
  return value;
}

// Places the stream from -1 (hard left) to 1 (hard right) through the same per-source path as a clip.
// The value is clamped to that range.
export function setAudioStreamPan(stream: AudioStream, value: number): number {
  const pan = clamp(value, -1, 1);
  stream.pan = pan;
  const runtime = streamRuntime.get(stream);
  if (runtime !== undefined) runtime.backend.setSourcePan(runtime.sourceHandle, pan);
  return pan;
}

// Contract-only mixer seam. The route is kept on the stream, applied immediately when the stream owns a
// live source, and applied to every source a later play creates.
export function setAudioStreamSourceRoute(
  stream: Readonly<AudioStream>,
  route: ((source: AudioSourceHandle) => void) | null,
): void {
  if (route === null) streamRoutes.delete(stream);
  else streamRoutes.set(stream, route);
  const runtime = streamRuntime.get(stream);
  if (route !== null && runtime !== undefined) route(runtime.sourceHandle);
}

interface AudioStreamRuntime {
  backend: Readonly<HostAudioDeviceCapability>;
  device: AudioDeviceHandle;
  sourceHandle: AudioSourceHandle;
  streamBackend: Readonly<HostAudioStreamCapability>;
}

const INVALID_SOURCE = 0 as AudioSourceHandle;
// The bus route outlives the host source: it is kept across pause, destroy and replay.
const streamEffects = new WeakMap<Readonly<AudioStream>, readonly Readonly<AudioEffect>[]>();
const streamRoutes = new WeakMap<Readonly<AudioStream>, (source: AudioSourceHandle) => void>();
const streamRuntime = new WeakMap<Readonly<AudioStream>, AudioStreamRuntime>();
