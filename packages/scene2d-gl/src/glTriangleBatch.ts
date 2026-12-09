import { drawGlTriangles, getGlRenderStateRuntime, resolveGlTexture } from '@flighthq/render-gl/contract';
import type { GlRenderState, GlTextureRealization } from '@flighthq/render-gl/contract';
import { SCENE2D_WORKING_COLOR_SPACE, noopRendererData } from '@flighthq/render/contract';
import type { RenderProxy2D, Scene2DRenderer } from '@flighthq/render/contract';
import { hasTextureSource } from '@flighthq/texture/contract';
import type { TriangleBatch } from '@flighthq/trianglebatch/contract';

/**
 * Draws a TriangleBatch in one indexed GL draw through `drawGlTriangles`: node transform, alpha, blend
 * mode and color adjustment applied, the texture (when set) sampled with its own sampler. A batch whose
 * texture has no source yet draws nothing rather than drawing untextured.
 */
export function drawGlTriangleBatch(state: GlRenderState, renderProxy: RenderProxy2D): void {
  const data = (renderProxy.source as TriangleBatch).data;
  if (data.indexCount < 3 || data.vertexCount === 0) return;
  const runtime = getGlRenderStateRuntime(state);
  // Pending batched quads draw first, under the blend and texture binding they were recorded with.
  runtime.flushPendingDraws?.(state);
  let texture: GlTextureRealization | null = null;
  if (data.texture !== null) {
    if (!hasTextureSource(data.texture)) return;
    if (resolveGlTexture(state, data.texture, true, SCENE2D_WORKING_COLOR_SPACE) === null) return;
    texture = runtime.context.currentTextureRealization;
  }
  state.applyBlendMode?.(state, renderProxy.blendMode);
  drawGlTriangles(
    state,
    data,
    texture,
    writeGlTriangleBatchMatrix(state, renderProxy),
    renderProxy.alpha,
    getTriangleBatchColorMatrix(renderProxy),
  );
}

/** The opt-in TriangleBatch renderer: `registerRenderer(state, TriangleBatchKind, glTriangleBatchRenderer)`. */
export const glTriangleBatchRenderer: Scene2DRenderer = {
  createData: noopRendererData,
  submit: drawGlTriangleBatch,
};

// The node's color adjustment as the 4x5 row-major matrix the triangle draw takes: the full matrix when
// the node carries one, else its scale/bias as a diagonal, else null.
function getTriangleBatchColorMatrix(renderProxy: Readonly<RenderProxy2D>): Readonly<Float32Array> | null {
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

// Column-major mat3 = projection · world transform, mapping batch-local points to clip space exactly as
// the shape mesh and quad-batch paths build it.
function writeGlTriangleBatchMatrix(state: GlRenderState, renderProxy: Readonly<RenderProxy2D>): Float32Array {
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

// Per-draw staging, written immediately before each drawGlTriangles on the single-threaded render loop.
const _colorMatrix = new Float32Array(20);
const _matrix = new Float32Array(9);
