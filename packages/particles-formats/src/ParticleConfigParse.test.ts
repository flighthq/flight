import { createParticleEmitterConfig } from '@flighthq/particles/contract';

import { getParticleConfigParseResultFormat } from './ParticleConfigParse.ts';

describe('getParticleConfigParseResultFormat', () => {
  it('returns the recorded format kind', () => {
    const result = { config: createParticleEmitterConfig(), diagnostics: [], format: 'test.MyFormat' };
    expect(getParticleConfigParseResultFormat(result)).toBe('test.MyFormat');
  });

  it('returns null when no format matched', () => {
    const result = { config: createParticleEmitterConfig(), diagnostics: [], format: null };
    expect(getParticleConfigParseResultFormat(result)).toBeNull();
  });
});
