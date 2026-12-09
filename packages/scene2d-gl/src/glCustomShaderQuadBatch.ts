import { CustomShaderMaterialKind } from '@flighthq/materials/contract';
import type { CustomShaderMaterial } from '@flighthq/materials/contract';
import { createQuadBatchTriangles, expandQuadBatchTriangles } from '@flighthq/quadbatch/contract';
import type { QuadBatch } from '@flighthq/quadbatch/contract';
import { getGlRenderStateRuntime, resolveGlTexture } from '@flighthq/render-gl/contract';
import type { GlRenderState } from '@flighthq/render-gl/contract';
import { BatchFormat, SCENE2D_WORKING_COLOR_SPACE, noopRendererData } from '@flighthq/render/contract';
import type { RenderProxy2D, SpriteRenderer } from '@flighthq/render/contract';
import { hasTextureSource } from '@flighthq/texture/contract';

import { drawGlCustomShaderTriangles } from './glCustomShaderBatch.ts';
import { glQuadBatchRenderer } from './glQuadBatch.ts';
import { getGlRenderProxy2DColorMatrix, writeGlRenderProxy2DClipMatrix } from './glRenderProxy2DDraw.ts';

/**
 * Draws a QuadBatch whose material is a CustomShaderMaterial through the batch hook source its key
 * holds; any other batch draws exactly as the stock quad-batch renderer. Each drawable quad expands to
 * two triangles over its atlas region, with the same corners and texture coordinates the stock path
 * draws, and each named per-quad attribute stream repeats its quad's record on the quad's four
 * vertices. The batch then draws in one call through the program TriangleBatch uses, so one hook source
 * serves both nodes. Per-quad tints (`data.materialData`) belong to the stock path and are not applied;
 * the node's color adjustment and alpha are. A custom-shaded batch whose material cannot draw draws
 * nothing (see explainGlCustomShaderBatch).
 */
export function drawGlCustomShaderQuadBatch(state: GlRenderState, renderProxy: RenderProxy2D): void {
  const material = renderProxy.material;
  if (material === null || material.kind !== CustomShaderMaterialKind) {
    glQuadBatchRenderer.submit(state, renderProxy);
    return;
  }
  const source = renderProxy.source as QuadBatch;
  const atlas = source.data.atlas;
  if (atlas === null || atlas.texture === null || !hasTextureSource(atlas.texture)) return;
  expandQuadBatchTriangles(_triangles, source);
  if (_triangles.indexCount === 0) return;
  const runtime = getGlRenderStateRuntime(state);
  runtime.flushPendingDraws?.(state);
  if (resolveGlTexture(state, atlas.texture, true, SCENE2D_WORKING_COLOR_SPACE) === null) return;
  state.applyBlendMode?.(state, renderProxy.blendMode);
  drawGlCustomShaderTriangles(
    state,
    _triangles,
    _triangles.attributes,
    material as Readonly<CustomShaderMaterial>,
    runtime.context.currentTextureRealization,
    writeGlRenderProxy2DClipMatrix(state, renderProxy),
    renderProxy.alpha,
    getGlRenderProxy2DColorMatrix(renderProxy),
  );
}

/**
 * The opt-in QuadBatch renderer that also draws CustomShaderMaterial batches. Register it in place of
 * `glQuadBatchRenderer`: `registerRenderer(state, QuadBatchKind, glCustomShaderQuadBatchRenderer)`.
 */
export const glCustomShaderQuadBatchRenderer: SpriteRenderer = {
  format: BatchFormat.Quad,
  createData: noopRendererData,
  submit: drawGlCustomShaderQuadBatch,
};

// Expansion scratch reused across draws on the single-threaded render loop, grown to the largest batch.
const _triangles = createQuadBatchTriangles();
