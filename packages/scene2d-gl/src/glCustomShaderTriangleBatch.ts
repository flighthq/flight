import { CustomShaderMaterialKind } from '@flighthq/materials/contract';
import type { CustomShaderMaterial } from '@flighthq/materials/contract';
import { getGlRenderStateRuntime, resolveGlTexture } from '@flighthq/render-gl/contract';
import type { GlRenderState, GlTextureRealization } from '@flighthq/render-gl/contract';
import { SCENE2D_WORKING_COLOR_SPACE, noopRendererData } from '@flighthq/render/contract';
import type { RenderProxy2D, Scene2DRenderer } from '@flighthq/render/contract';
import { hasTextureSource } from '@flighthq/texture/contract';
import type { TriangleBatch } from '@flighthq/trianglebatch/contract';

import { drawGlCustomShaderTriangles } from './glCustomShaderBatch.ts';
import { getGlRenderProxy2DColorMatrix, writeGlRenderProxy2DClipMatrix } from './glRenderProxy2DDraw.ts';
import { drawGlTriangleBatch } from './glTriangleBatch.ts';

/**
 * Draws a TriangleBatch whose material is a CustomShaderMaterial through the batch hook source its key
 * holds, with the batch's named per-vertex attribute streams; any other batch draws exactly as
 * `drawGlTriangleBatch`. A custom-shaded batch whose material cannot draw draws nothing (see
 * explainGlCustomShaderBatch).
 */
export function drawGlCustomShaderTriangleBatch(state: GlRenderState, renderProxy: RenderProxy2D): void {
  const material = renderProxy.material;
  if (material === null || material.kind !== CustomShaderMaterialKind) {
    drawGlTriangleBatch(state, renderProxy);
    return;
  }
  const data = (renderProxy.source as TriangleBatch).data;
  if (data.indexCount < 3 || data.vertexCount === 0) return;
  const runtime = getGlRenderStateRuntime(state);
  runtime.flushPendingDraws?.(state);
  let texture: GlTextureRealization | null = null;
  if (data.texture !== null) {
    if (!hasTextureSource(data.texture)) return;
    if (resolveGlTexture(state, data.texture, true, SCENE2D_WORKING_COLOR_SPACE) === null) return;
    texture = runtime.context.currentTextureRealization;
  }
  state.applyBlendMode?.(state, renderProxy.blendMode);
  drawGlCustomShaderTriangles(
    state,
    data,
    data.attributes ?? null,
    material as Readonly<CustomShaderMaterial>,
    texture,
    writeGlRenderProxy2DClipMatrix(state, renderProxy),
    renderProxy.alpha,
    getGlRenderProxy2DColorMatrix(renderProxy),
  );
}

/**
 * The opt-in TriangleBatch renderer that also draws CustomShaderMaterial batches. Register it in place of
 * `glTriangleBatchRenderer`: `registerRenderer(state, TriangleBatchKind, glCustomShaderTriangleBatchRenderer)`.
 */
export const glCustomShaderTriangleBatchRenderer: Scene2DRenderer = {
  createData: noopRendererData,
  submit: drawGlCustomShaderTriangleBatch,
};
