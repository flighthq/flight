import { CustomShaderMaterialKind } from '@flighthq/materials/contract';
import { drawGlTriangles, getGlRenderStateRuntime, resolveGlTexture } from '@flighthq/render-gl/contract';
import type { GlRenderState, GlTextureRealization } from '@flighthq/render-gl/contract';
import { RenderRegistryTable, SCENE2D_WORKING_COLOR_SPACE, noopRendererData } from '@flighthq/render/contract';
import type { RenderProxy2D, Scene2DRenderer } from '@flighthq/render/contract';
import { hasTextureSource } from '@flighthq/texture/contract';
import type { TriangleBatch } from '@flighthq/trianglebatch/contract';

import { getGlRenderProxy2DColorMatrix, writeGlRenderProxy2DClipMatrix } from './glRenderProxy2DDraw.ts';

/**
 * Draws a TriangleBatch in one indexed GL draw through `drawGlTriangles`: node transform, alpha, blend
 * mode and color adjustment applied, the texture (when set) sampled with its own sampler. A batch whose
 * texture has no source yet draws nothing rather than drawing untextured, and a batch carrying a
 * CustomShaderMaterial draws nothing (register glCustomShaderTriangleBatchRenderer to run it).
 */
export function drawGlTriangleBatch(state: GlRenderState, renderProxy: RenderProxy2D): void {
  const data = (renderProxy.source as TriangleBatch).data;
  if (data.indexCount < 3 || data.vertexCount === 0) return;
  const runtime = getGlRenderStateRuntime(state);
  // A CustomShaderMaterial names a program only the custom-shader batch renderer composes. The stock
  // renderer cannot run it and does not substitute its own shading: the batch draws nothing, and the
  // miss is reported like any unresolved material.
  if (renderProxy.material?.kind === CustomShaderMaterialKind) {
    runtime.registryMiss?.(RenderRegistryTable.MaterialRenderer, CustomShaderMaterialKind);
    return;
  }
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
    writeGlRenderProxy2DClipMatrix(state, renderProxy),
    renderProxy.alpha,
    getGlRenderProxy2DColorMatrix(renderProxy),
  );
}

/** The opt-in TriangleBatch renderer: `registerRenderer(state, TriangleBatchKind, glTriangleBatchRenderer)`. */
export const glTriangleBatchRenderer: Scene2DRenderer = {
  createData: noopRendererData,
  submit: drawGlTriangleBatch,
};
