import { getParticleSerializeResultText } from './ParticleSerializeResult.ts';

describe('getParticleSerializeResultText', () => {
  it('returns the serialized text', () => {
    expect(getParticleSerializeResultText({ text: 'MY_FORMAT:50', warnings: [] })).toBe('MY_FORMAT:50');
  });

  it('preserves empty serialized text', () => {
    expect(getParticleSerializeResultText({ text: '', warnings: [] })).toBe('');
  });

  it('returns null when there is no result', () => {
    expect(getParticleSerializeResultText(null)).toBeNull();
  });
});
