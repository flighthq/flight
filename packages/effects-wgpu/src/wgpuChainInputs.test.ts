import * as renderer from '@flighthq/render-wgpu/contract';
import type { WgpuRenderState, WgpuTextureRenderTarget, WgpuRenderTargetPool } from '@flighthq/render-wgpu/contract';

import { _createWgpuChainInputs } from './wgpuChainInputs.ts';
import * as blit from './wgpuEffectBlitShader.ts';
import * as pass from './wgpuEffectPass.ts';
afterEach(() => vi.restoreAllMocks());

describe('_createWgpuChainInputs', () => {
  it('keeps the original separate and returns every named copy to the pool', () => {
    const source = {} as WgpuTextureRenderTarget;
    const target = {} as WgpuTextureRenderTarget;
    const copy = {} as WgpuTextureRenderTarget;
    const pool = {} as WgpuRenderTargetPool;
    const acquire = vi.spyOn(renderer, 'acquireWgpuTextureRenderTarget').mockReturnValue(copy);
    const release = vi.spyOn(renderer, 'releaseWgpuTextureRenderTarget').mockImplementation(() => {});
    vi.spyOn(blit, 'applyWgpuEffectBlitPass').mockImplementation(() => {});
    vi.spyOn(pass, 'clearWgpuEffectTarget').mockImplementation(() => {});
    const chain = _createWgpuChainInputs({} as WgpuRenderState, pool, source);
    chain.save(undefined, target);
    expect(acquire).not.toHaveBeenCalled();
    chain.save('first', target);
    expect(chain.inputs.get('')).toBe(source);
    expect(chain.inputs.get('first')).toBe(copy);
    chain.release();
    expect(release).toHaveBeenCalledWith(pool, copy);
    expect(chain.inputs.size).toBe(0);
  });
});
