import { acquireWgpuTextureRenderTarget, releaseWgpuTextureRenderTarget } from '@flighthq/render-wgpu/contract';
import type { WgpuRenderState, WgpuTextureRenderTarget, WgpuRenderTargetPool } from '@flighthq/render-wgpu/contract';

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
    // Write named intermediates directly to a lease that ping-pong passes cannot reuse.
    acquire(target: Readonly<WgpuTextureRenderTarget>) {
      const { width, height, format, colorSpace } = target;
      const output = acquireWgpuTextureRenderTarget(state, pool, { width, height, format, colorSpace });
      retained.push(output);
      clearWgpuEffectTarget(state, output);
      return output;
    },
    save(name: string | undefined, target: WgpuTextureRenderTarget) {
      if (name) inputs.set(name, target);
    },
    release() {
      for (const target of retained) releaseWgpuTextureRenderTarget(pool, target);
      inputs.clear();
    },
  };
};
