import * as renderer from '@flighthq/render-wgpu/contract';
import type { WgpuRenderState, WgpuTextureRenderTarget, WgpuRenderTargetPool } from '@flighthq/render-wgpu/contract';

import { _createWgpuChainInputs } from './wgpuChainInputs.ts';
import * as blit from './wgpuEffectBlitShader.ts';
import * as pass from './wgpuEffectPass.ts';
afterEach(() => vi.restoreAllMocks());

describe('_createWgpuChainInputs', () => {
  it('keeps the original separate and reads the actual output without a blit', () => {
    const source = {} as WgpuTextureRenderTarget;
    const target = {} as WgpuTextureRenderTarget;
    const copy = {} as WgpuTextureRenderTarget;
    const pool = {} as WgpuRenderTargetPool;
    const acquire = vi.spyOn(renderer, 'acquireWgpuTextureRenderTarget').mockReturnValue(copy);
    const release = vi.spyOn(renderer, 'releaseWgpuTextureRenderTarget').mockImplementation(() => {});
    const draw = vi.spyOn(blit, 'applyWgpuEffectBlitPass').mockImplementation(() => {});
    vi.spyOn(pass, 'clearWgpuEffectTarget').mockImplementation(() => {});
    const chain = _createWgpuChainInputs({} as WgpuRenderState, pool, source);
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
