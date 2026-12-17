import { createBlurEffect } from './blurEffect.ts';
import { initializeEffect, setEffectStepName } from './effect.ts';

describe('initializeEffect', () => {
  it('is the construction initializer used by effect factories', () => {
    expect(typeof initializeEffect).toBe('function');
  });
});

describe('setEffectStepName', () => {
  it('names and unsets an arbitrary step', () => {
    const effect = createBlurEffect();
    setEffectStepName(effect, 'first');
    expect(effect.stepName).toBe('first');
    setEffectStepName(effect, '');
    expect(effect.stepName).toBeUndefined();
  });
});
