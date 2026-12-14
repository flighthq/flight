import {
  AUDIO_DELAY_EFFECT_KIND,
  AUDIO_FILTER_EFFECT_KIND,
  createAudioDelayEffect,
  createAudioFilterEffect,
  initializeAudioDelayEffect,
  initializeAudioEffect,
  initializeAudioFilterEffect,
} from './audioEffect.ts';
import { AudioFilterType } from './types.ts';

describe('createAudioDelayEffect', () => {
  it('describes a quarter second echo at half mix', () => {
    const effect = createAudioDelayEffect();
    expect(effect.kind).toBe(AUDIO_DELAY_EFFECT_KIND);
    expect([effect.delayTime, effect.feedback, effect.mix]).toEqual([0.25, 0.3, 0.5]);
  });
});

describe('createAudioFilterEffect', () => {
  it('describes a flat low pass at one kilohertz', () => {
    const effect = createAudioFilterEffect();
    expect(effect.kind).toBe(AUDIO_FILTER_EFFECT_KIND);
    expect(effect.filterType).toBe(AudioFilterType.LowPass);
    expect([effect.frequency, effect.gain, effect.q]).toEqual([1000, 0, Math.SQRT1_2]);
  });
});

describe('initializeAudioDelayEffect', () => {
  it('restores the defaults', () => {
    const effect = createAudioDelayEffect();
    effect.mix = 1;
    initializeAudioDelayEffect(effect);
    expect(effect.mix).toBe(0.5);
  });
});

describe('initializeAudioEffect', () => {
  it('sets the kind', () => {
    const effect = createAudioDelayEffect();
    initializeAudioEffect(effect, 'acme:chorus');
    expect(effect.kind).toBe('acme:chorus');
  });
});

describe('initializeAudioFilterEffect', () => {
  it('restores the defaults', () => {
    const effect = createAudioFilterEffect();
    effect.filterType = AudioFilterType.Notch;
    initializeAudioFilterEffect(effect);
    expect(effect.filterType).toBe(AudioFilterType.LowPass);
  });
});
