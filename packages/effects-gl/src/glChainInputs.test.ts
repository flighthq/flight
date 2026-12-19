import * as renderer from '@flighthq/render-gl/contract';
import type { GlRenderState, GlTextureRenderTarget, GlTextureRenderTargetPool } from '@flighthq/render-gl/contract';

import { _createGlChainInputs } from './glChainInputs.ts';
import * as blit from './glEffectBlitShader.ts';

afterEach(() => vi.restoreAllMocks());

describe('_createGlChainInputs', () => {
  it('keeps the original separate and reads the actual output without a blit', () => {
    const source = {} as GlTextureRenderTarget;
    const target = {} as GlTextureRenderTarget;
    const copy = {} as GlTextureRenderTarget;
    const pool = {} as GlTextureRenderTargetPool;
    const acquire = vi.spyOn(renderer, 'acquireGlTextureRenderTarget').mockReturnValue(copy);
    const release = vi.spyOn(renderer, 'releaseGlTextureRenderTarget').mockImplementation(() => {});
    const draw = vi.spyOn(blit, 'applyGlEffectBlitPass').mockImplementation(() => {});
    vi.spyOn(renderer, 'clearGlRenderTarget').mockImplementation(() => {});
    const chain = _createGlChainInputs({} as GlRenderState, pool, source);
    chain.save(undefined, target);
    expect(acquire).not.toHaveBeenCalled();
    chain.save('first', target);
    expect(chain.inputs.get('first')).toBe(target);
    expect(draw).not.toHaveBeenCalled();
    expect(acquire).not.toHaveBeenCalled();
    const leased = chain.acquire(target);
    chain.save('second', leased);
    expect(chain.inputs.get('')).toBe(source);
    expect(chain.inputs.get('second')).toBe(leased);
    chain.release();
    expect(release).toHaveBeenCalledTimes(1);
    expect(release).toHaveBeenCalledWith(pool, copy);
    expect(chain.inputs.size).toBe(0);
  });
});
