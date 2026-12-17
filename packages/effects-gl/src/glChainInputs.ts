import {
  acquireGlTextureRenderTarget,
  releaseGlTextureRenderTarget,
  clearGlRenderTarget,
} from '@flighthq/render-gl/contract';
import type { GlRenderState, GlTextureRenderTarget, GlTextureRenderTargetPool } from '@flighthq/render-gl/contract';

import { applyGlEffectBlitPass } from './glEffectBlitShader.ts';

// The source is already stable. Only named outputs need to survive ping-pong reuse.
export const _createGlChainInputs = (
  state: GlRenderState,
  pool: GlTextureRenderTargetPool,
  original: Readonly<GlTextureRenderTarget>,
) => {
  const inputs = new Map<string, Readonly<GlTextureRenderTarget>>([['', original]]);
  const retained: GlTextureRenderTarget[] = [];
  return {
    inputs,
    save(name: string | undefined, target: GlTextureRenderTarget) {
      if (!name) return;
      const { width, height, format, colorSpace } = target;
      const copy = acquireGlTextureRenderTarget(state, pool, { width, height, format, colorSpace });
      retained.push(copy);
      clearGlRenderTarget(copy, { color: [0, 0, 0, 0] });
      applyGlEffectBlitPass(state, target, copy);
      inputs.set(name, copy);
    },
    release() {
      for (const target of retained) releaseGlTextureRenderTarget(pool, target);
      inputs.clear();
    },
  };
};
