import {
  AUDIO_COMPRESSOR_EFFECT_KIND,
  AUDIO_DELAY_EFFECT_KIND,
  AUDIO_FILTER_EFFECT_KIND,
  AUDIO_REVERB_EFFECT_KIND,
  createAudioCompressorEffect,
  createAudioDelayEffect,
  createAudioFilterEffect,
  createAudioReverbEffect,
  initializeAudioCompressorEffect,
  initializeAudioDelayEffect,
  initializeAudioEffect,
  initializeAudioFilterEffect,
  initializeAudioReverbEffect,
} from './audioEffect.ts';
import { AudioFilterType } from './types.ts';

describe('createAudioCompressorEffect', () => {
  it('describes a four to one compressor from minus 24 dB', () => {
    const effect = createAudioCompressorEffect();
    expect(effect.kind).toBe(AUDIO_COMPRESSOR_EFFECT_KIND);
    expect([effect.threshold, effect.ratio, effect.knee, effect.attack, effect.release]).toEqual([
      -24, 4, 6, 0.003, 0.25,
    ]);
  });
});

describe('createAudioDelayEffect', () => {
  it('describes a quarter second echo at half mix', () => {
    const effect = createAudioDelayEffect();
    expect(effect.kind).toBe(AUDIO_DELAY_EFFECT_KIND);
    expect([effect.damping, effect.leftDelayTime, effect.rightDelayTime]).toEqual([0, 0, 0]);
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

describe('createAudioReverbEffect', () => {
  it('describes a room with a second and a half tail', () => {
    const effect = createAudioReverbEffect();
    expect(effect.kind).toBe(AUDIO_REVERB_EFFECT_KIND);
    expect([effect.decayTime, effect.preDelay, effect.damping, effect.mix]).toEqual([1.5, 0.02, 0.5, 0.3]);
  });
});

describe('initializeAudioCompressorEffect', () => {
  it('restores the defaults', () => {
    const effect = createAudioCompressorEffect();
    effect.ratio = 1;
    initializeAudioCompressorEffect(effect);
    expect(effect.ratio).toBe(4);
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

describe('initializeAudioReverbEffect', () => {
  it('restores the defaults', () => {
    const effect = createAudioReverbEffect();
    effect.decayTime = 9;
    initializeAudioReverbEffect(effect);
    expect(effect.decayTime).toBe(1.5);
  });
});
