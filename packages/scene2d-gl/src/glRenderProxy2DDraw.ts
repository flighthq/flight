import { getGlRenderStateRuntime } from '@flighthq/render-gl/contract';
import type { GlRenderState } from '@flighthq/render-gl/contract';
import type { RenderProxy2D } from '@flighthq/render/contract';

/**
 * The node's color adjustment as the 4x5 row-major matrix the triangle draws take: the full matrix when
 * the node carries one, else its scale/bias as a diagonal, else null. A scale/bias result is written to
 * shared scratch, valid until the next call.
 */
export function getGlRenderProxy2DColorMatrix(renderProxy: Readonly<RenderProxy2D>): Readonly<Float32Array> | null {
  if (renderProxy.colorMatrix != null) return renderProxy.colorMatrix;
  const scaleBias = renderProxy.colorScaleBias;
  if (scaleBias === null) return null;
  const out = _colorMatrix;
  out.fill(0);
  out[0] = scaleBias.redScale;
  out[4] = scaleBias.redBias;
  out[6] = scaleBias.greenScale;
  out[9] = scaleBias.greenBias;
  out[12] = scaleBias.blueScale;
  out[14] = scaleBias.blueBias;
  out[18] = scaleBias.alphaScale;
  out[19] = scaleBias.alphaBias;
  return out;
}

/**
 * The column-major mat3 = projection · world transform mapping node-local points to clip space, exactly
 * as the shape mesh and quad-batch paths build it. Written to shared scratch, valid until the next call.
 */
export function writeGlRenderProxy2DClipMatrix(
  state: GlRenderState,
  renderProxy: Readonly<RenderProxy2D>,
): Float32Array {
  const viewport = getGlRenderStateRuntime(state).renderTargetViewport;
  const iw = 2 / ((viewport?.width ?? state.gl.drawingBufferWidth) || 1);
  const ih = 2 / ((viewport?.height ?? state.gl.drawingBufferHeight) || 1);
  const t = renderProxy.transform2D;
  const out = _matrix;
  out[0] = t.a * iw;
  out[1] = -t.b * ih;
  out[2] = 0;
  out[3] = t.c * iw;
  out[4] = -t.d * ih;
  out[5] = 0;
  out[6] = t.tx * iw - 1;
  out[7] = -t.ty * ih + 1;
  out[8] = 1;
  return out;
}

// Per-draw staging on the single-threaded render loop.
const _colorMatrix = new Float32Array(20);
const _matrix = new Float32Array(9);
