import { CustomShaderMaterialKind } from '@flighthq/materials/contract';
import type { CustomShaderMaterial } from '@flighthq/materials/contract';
import type { NodeAny, RendererData } from '@flighthq/node/contract';
import { createQuadBatchTriangles, expandQuadBatchTriangles } from '@flighthq/quadbatch/contract';
import type { QuadBatch } from '@flighthq/quadbatch/contract';
import {
  getWgpuRenderStateRuntime,
  resolveWgpuTexture,
  resolveWgpuTextureSamplerBindGroup,
} from '@flighthq/render-wgpu/contract';
import type { WgpuRenderState } from '@flighthq/render-wgpu/contract';
import { BatchFormat, SCENE2D_WORKING_COLOR_SPACE } from '@flighthq/render/contract';
import type { RenderProxy2D, RenderState, SpriteRenderer } from '@flighthq/render/contract';
import { hasTextureSource } from '@flighthq/texture/contract';

import type { WgpuCustomShaderBatchBuffers } from './types/WgpuCustomShaderBatch.ts';
import {
  createWgpuCustomShaderBatchBuffers,
  disposeWgpuCustomShaderBatchBuffers,
  drawWgpuCustomShaderTriangles,
} from './wgpuCustomShaderBatch.ts';
import { wgpuQuadBatchRenderer } from './wgpuQuadBatch.ts';
import { createWgpuRendererData, getWgpuRendererData } from './wgpuRendererData.ts';
import { getWgpuRenderProxy2DColorMatrix, writeWgpuRenderProxy2DClipMatrix } from './wgpuRenderProxy2DDraw.ts';

/** A QuadBatch's per-node GPU buffers for a custom-shaded draw, allocated empty and filled by its first draw. */
export function createWgpuCustomShaderQuadBatchData(_state: RenderState, _source: NodeAny): RendererData {
  return createWgpuRendererData(createWgpuCustomShaderBatchBuffers());
}

/** Retires a QuadBatch's custom-shaded buffers when its proxy is destroyed or re-rendered. */
export function destroyWgpuCustomShaderQuadBatchData(state: WgpuRenderState, data: RendererData): void {
  const buffers = getWgpuRendererData<WgpuCustomShaderBatchBuffers>(data);
  if (buffers !== null) disposeWgpuCustomShaderBatchBuffers(state, buffers);
}

/**
 * Draws a QuadBatch whose material is a CustomShaderMaterial through the batch hook source its key holds,
 * expanded to triangles (expandQuadBatchTriangles) with each named per-quad stream repeated on its quad's
 * four vertices, in one call through the program TriangleBatch uses; any other batch draws exactly as the
 * stock quad-batch renderer. Per-quad tints (`data.materialData`) belong to the stock path and are not
 * applied; the node's color adjustment and alpha are. A custom-shaded batch whose material cannot draw
 * draws nothing (see explainWgpuCustomShaderBatch).
 */
export function drawWgpuCustomShaderQuadBatch(state: WgpuRenderState, renderProxy: RenderProxy2D): void {
  const material = renderProxy.material;
  if (material === null || material.kind !== CustomShaderMaterialKind) {
    wgpuQuadBatchRenderer.submit(state, renderProxy);
    return;
  }
  const buffers = getWgpuRendererData<WgpuCustomShaderBatchBuffers>(renderProxy.rendererData);
  const source = renderProxy.source as QuadBatch;
  const atlas = source.data.atlas;
  if (buffers === null || atlas === null || atlas.texture === null || !hasTextureSource(atlas.texture)) return;
  expandQuadBatchTriangles(_triangles, source);
  if (_triangles.indexCount === 0) return;
  getWgpuRenderStateRuntime(state).flushPendingDraws?.(state);
  const entry = resolveWgpuTexture(state, atlas.texture, true, SCENE2D_WORKING_COLOR_SPACE);
  if (entry === null) return;
  drawWgpuCustomShaderTriangles(
    state,
    _triangles,
    _triangles.attributes,
    material as Readonly<CustomShaderMaterial>,
    buffers,
    resolveWgpuTextureSamplerBindGroup(state, entry, atlas.texture.sampler),
    entry.straightAlpha === true,
    writeWgpuRenderProxy2DClipMatrix(state, renderProxy),
    renderProxy.alpha,
    getWgpuRenderProxy2DColorMatrix(renderProxy),
    renderProxy.blendMode,
  );
}

/**
 * The opt-in QuadBatch renderer that also draws CustomShaderMaterial batches. Register it in place of
 * `wgpuQuadBatchRenderer`: `registerRenderer(state, QuadBatchKind, wgpuCustomShaderQuadBatchRenderer)`.
 */
export const wgpuCustomShaderQuadBatchRenderer: SpriteRenderer = {
  format: BatchFormat.Quad,
  createData: createWgpuCustomShaderQuadBatchData,
  destroyData: (state, data) => destroyWgpuCustomShaderQuadBatchData(state as WgpuRenderState, data),
  submit: drawWgpuCustomShaderQuadBatch,
};

// Expansion scratch reused across draws on the single-threaded render loop, grown to the largest batch.
const _triangles = createQuadBatchTriangles();
