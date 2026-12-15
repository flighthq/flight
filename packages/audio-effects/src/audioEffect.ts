import { allocateEntity } from '@flighthq/entity/contract';

import type {
  AudioCompressorEffect,
  AudioDelayEffect,
  AudioEffect,
  AudioFilterEffect,
  AudioReverbEffect,
} from './types.ts';
import { AudioFilterType } from './types.ts';

export const AUDIO_COMPRESSOR_EFFECT_KIND = 'AudioCompressorEffect';
export const AUDIO_DELAY_EFFECT_KIND = 'AudioDelayEffect';
export const AUDIO_FILTER_EFFECT_KIND = 'AudioFilterEffect';
export const AUDIO_REVERB_EFFECT_KIND = 'AudioReverbEffect';

export function createAudioCompressorEffect(): AudioCompressorEffect {
  const out = allocateEntity<AudioCompressorEffect>();
  initializeAudioCompressorEffect(out);
  return out;
}

export function createAudioDelayEffect(): AudioDelayEffect {
  const out = allocateEntity<AudioDelayEffect>();
  initializeAudioDelayEffect(out);
  return out;
}

export function createAudioFilterEffect(): AudioFilterEffect {
  const out = allocateEntity<AudioFilterEffect>();
  initializeAudioFilterEffect(out);
  return out;
}

export function createAudioReverbEffect(): AudioReverbEffect {
  const out = allocateEntity<AudioReverbEffect>();
  initializeAudioReverbEffect(out);
  return out;
}

export function initializeAudioCompressorEffect(out: AudioCompressorEffect): void {
  initializeAudioEffect(out, AUDIO_COMPRESSOR_EFFECT_KIND);
  out.attack = 0.003;
  out.knee = 6;
  out.ratio = 4;
  out.release = 0.25;
  out.threshold = -24;
}

export function initializeAudioDelayEffect(out: AudioDelayEffect): void {
  initializeAudioEffect(out, AUDIO_DELAY_EFFECT_KIND);
  out.damping = 0;
  out.delayTime = 0.25;
  out.leftDelayTime = 0;
  out.rightDelayTime = 0;
  out.feedback = 0.3;
  out.mix = 0.5;
}

export function initializeAudioEffect(out: AudioEffect, kind: string): void {
  out.kind = kind;
}

export function initializeAudioFilterEffect(out: AudioFilterEffect): void {
  initializeAudioEffect(out, AUDIO_FILTER_EFFECT_KIND);
  out.filterType = AudioFilterType.LowPass;
  out.frequency = 1000;
  out.gain = 0;
  out.q = Math.SQRT1_2;
}

export function initializeAudioReverbEffect(out: AudioReverbEffect): void {
  initializeAudioEffect(out, AUDIO_REVERB_EFFECT_KIND);
  out.damping = 0.5;
  out.decayTime = 1.5;
  out.mix = 0.3;
  out.preDelay = 0.02;
}
