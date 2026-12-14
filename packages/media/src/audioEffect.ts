import { allocateEntity } from '@flighthq/entity/contract';

import type { AudioDelayEffect, AudioEffect, AudioFilterEffect } from './types.ts';
import { AudioFilterType } from './types.ts';

export const AUDIO_DELAY_EFFECT_KIND = 'AudioDelayEffect';
export const AUDIO_FILTER_EFFECT_KIND = 'AudioFilterEffect';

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

export function initializeAudioDelayEffect(out: AudioDelayEffect): void {
  initializeAudioEffect(out, AUDIO_DELAY_EFFECT_KIND);
  out.delayTime = 0.25;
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
