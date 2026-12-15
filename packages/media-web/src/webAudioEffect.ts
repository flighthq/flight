import {
  AUDIO_COMPRESSOR_EFFECT_KIND,
  AUDIO_DELAY_EFFECT_KIND,
  AUDIO_FILTER_EFFECT_KIND,
  AUDIO_REVERB_EFFECT_KIND,
  AudioFilterType,
} from '@flighthq/audio-effects/contract';
import type {
  AudioCompressorEffect,
  AudioDelayEffect,
  AudioEffect,
  AudioFilterEffect,
  AudioReverbEffect,
} from '@flighthq/audio-effects/contract';

/**
 * The nodes of `effect` on `context`, or null for a kind the browser engine has no handler for. Bus and
 * voice chains both build their stages here.
 */
export function buildWebAudioEffectStage(
  context: AudioContext,
  effect: Readonly<AudioEffect>,
): WebAudioEffectStage | null {
  const build = webAudioEffectBuilders.get(effect.kind);
  return build === undefined ? null : build(context, effect);
}

/** `value` held to [`min`, `max`], or `fallback` when it is not finite: the browser throws on many out-of-range values. */
export function clampWebAudioValue(value: number, min: number, max: number, fallback: number): number {
  return Number.isFinite(value) ? Math.min(Math.max(value, min), max) : fallback;
}

/**
 * Builds `effects` in order between `input` and `output`, leaving out kinds the browser engine has no handler
 * for, and returns the stages so the caller can disconnect them when the chain is replaced. The caller has
 * already cut `input`'s old connections.
 */
export function connectWebAudioEffectChain(
  context: AudioContext,
  input: AudioNode,
  effects: readonly Readonly<AudioEffect>[],
  output: AudioNode,
): WebAudioEffectStage[] {
  const stages: WebAudioEffectStage[] = [];
  let tail = input;
  for (const effect of effects) {
    const stage = buildWebAudioEffectStage(context, effect);
    if (stage === null) continue;
    tail.connect(stage.input);
    tail = stage.output;
    stages.push(stage);
  }
  tail.connect(output);
  return stages;
}

/** One effect built as nodes: where the chain enters and leaves it, and every node to disconnect. */
export interface WebAudioEffectStage {
  input: AudioNode;
  nodes: AudioNode[];
  output: AudioNode;
}

function buildWebAudioCompressor(context: AudioContext, effect: Readonly<AudioEffect>): WebAudioEffectStage {
  const compressor = effect as Readonly<AudioCompressorEffect>;
  const node = context.createDynamicsCompressor();
  // The browser bounds each parameter; values past a bound are held at it.
  node.threshold.value = clampWebAudioValue(compressor.threshold, -100, 0, -24);
  node.knee.value = clampWebAudioValue(compressor.knee, 0, 40, 6);
  node.ratio.value = clampWebAudioValue(compressor.ratio, 1, 20, 4);
  node.attack.value = clampWebAudioValue(compressor.attack, 0, 1, 0.003);
  node.release.value = clampWebAudioValue(compressor.release, 0, 1, 0.25);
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
  const nodes: AudioNode[] = [input, dry, wet, output];
  const damping = clampWebAudioValue(delay.damping, 0, 0.99, 0);
  const tap = (seconds: number) => (seconds > 0 ? clampWebAudioValue(seconds, 0, 10, time) : time);
  const left = tap(delay.leftDelayTime);
  const right = tap(delay.rightDelayTime);
  dry.gain.value = 1 - mix;
  wet.gain.value = mix;
  input.connect(dry);
  dry.connect(output);
  wet.connect(output);

  function buildLine(seconds: number): DelayNode {
    const line = context.createDelay(Math.max(seconds, 1));
    line.delayTime.value = seconds;
    const feedback = context.createGain();
    feedback.gain.value = clampWebAudioValue(delay.feedback, 0, 0.99, 0);
    nodes.push(line, feedback);
    if (damping > 0) {
      const low = context.createIIRFilter([1 - damping], [1, -damping]);
      nodes.push(low);
      line.connect(low);
      low.connect(feedback);
    } else line.connect(feedback);
    feedback.connect(line);
    return line;
  }

  if (left === right) {
    const line = buildLine(left);
    input.connect(line);
    line.connect(wet);
  } else {
    input.channelCount = 2;
    input.channelCountMode = 'explicit';
    const split = context.createChannelSplitter(2);
    const merge = context.createChannelMerger(2);
    nodes.push(split, merge);
    input.connect(split);
    for (const [channel, seconds] of [left, right].entries()) {
      const line = buildLine(seconds);
      split.connect(line, channel);
      line.connect(merge, 0, channel);
    }
    merge.connect(wet);
  }
  return { input, nodes, output };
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
  const mix = clampWebAudioValue(reverb.mix, 0, 1, 0.3);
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

/** Whether the browser engine applies effects of `kind`, on buses and voices alike. */
export function isWebAudioEffectKindSupported(kind: string): boolean {
  return webAudioEffectBuilders.has(kind);
}

function createWebAudioReverbImpulse(context: AudioContext, reverb: Readonly<AudioReverbEffect>): AudioBuffer {
  const rate = context.sampleRate;
  const decay = clampWebAudioValue(reverb.decayTime, 0.01, 30, 1.5);
  const preDelay = clampWebAudioValue(reverb.preDelay, 0, 1, 0.02);
  const damping = clampWebAudioValue(reverb.damping, 0, 1, 0.5);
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
