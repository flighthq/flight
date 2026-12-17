import { acquireWgpuTextureRenderTarget, releaseWgpuTextureRenderTarget } from '@flighthq/render-wgpu/contract';
import type { WgpuRenderState, WgpuTextureRenderTarget, WgpuRenderTargetPool } from '@flighthq/render-wgpu/contract';

import { applyWgpuEffectBlitPass } from './wgpuEffectBlitShader.ts';
import { clearWgpuEffectTarget } from './wgpuEffectPass.ts';

// The source is already stable. Only named outputs need to survive ping-pong reuse.
export const _createWgpuChainInputs = (
  state: WgpuRenderState,
  pool: WgpuRenderTargetPool,
  original: Readonly<WgpuTextureRenderTarget>,
) => {
  const inputs = new Map<string, Readonly<WgpuTextureRenderTarget>>([['', original]]);
  const retained: WgpuTextureRenderTarget[] = [];
  return {
    inputs,
    save(name: string | undefined, target: WgpuTextureRenderTarget) {
      if (!name) return;
      const { width, height, format, colorSpace } = target;
      const copy = acquireWgpuTextureRenderTarget(state, pool, { width, height, format, colorSpace });
      retained.push(copy);
      clearWgpuEffectTarget(state, copy);
      applyWgpuEffectBlitPass(state, target, copy);
      inputs.set(name, copy);
    },
    release() {
      for (const target of retained) releaseWgpuTextureRenderTarget(pool, target);
      inputs.clear();
    },
  };
};
