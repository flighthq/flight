import {
  acquireGlTextureRenderTarget,
  releaseGlTextureRenderTarget,
  clearGlRenderTarget,
} from '@flighthq/render-gl/contract';
import type { GlRenderState, GlTextureRenderTarget, GlTextureRenderTargetPool } from '@flighthq/render-gl/contract';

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
    // Write named intermediates directly to a lease that ping-pong passes cannot reuse.
    acquire(target: Readonly<GlTextureRenderTarget>) {
      const { width, height, format, colorSpace } = target;
      const output = acquireGlTextureRenderTarget(state, pool, { width, height, format, colorSpace });
      retained.push(output);
      clearGlRenderTarget(output, { color: [0, 0, 0, 0] });
      return output;
    },
    save(name: string | undefined, target: GlTextureRenderTarget) {
      if (name) inputs.set(name, target);
    },
    release() {
      for (const target of retained) releaseGlTextureRenderTarget(pool, target);
      inputs.clear();
    },
  };
};
