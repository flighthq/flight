import { CustomShaderMaterialKind } from '@flighthq/materials/contract';
import type { NodeAny, RendererData } from '@flighthq/node/contract';
import {
  createWgpuTrianglesBuffers,
  disposeWgpuTrianglesBuffers,
  drawWgpuTriangles,
  getWgpuRenderStateRuntime,
  resolveWgpuTexture,
  resolveWgpuTextureSamplerBindGroup,
} from '@flighthq/render-wgpu/contract';
import type { WgpuBindGroup, WgpuRenderState, WgpuTrianglesBuffers } from '@flighthq/render-wgpu/contract';
import { RenderRegistryTable, SCENE2D_WORKING_COLOR_SPACE } from '@flighthq/render/contract';
import type { RenderProxy2D, RenderState, Scene2DRenderer } from '@flighthq/render/contract';
import { hasTextureSource } from '@flighthq/texture/contract';
import type { TriangleBatch } from '@flighthq/trianglebatch/contract';

import { createWgpuRendererData, getWgpuRendererData } from './wgpuRendererData.ts';
import { getWgpuRenderProxy2DColorMatrix, writeWgpuRenderProxy2DClipMatrix } from './wgpuRenderProxy2DDraw.ts';

/** A TriangleBatch's per-node GPU buffers, allocated empty and filled by its first draw. */
export function createWgpuTriangleBatchData(_state: RenderState, _source: NodeAny): RendererData {
  return createWgpuRendererData(createWgpuTrianglesBuffers());
}

/** Retires a TriangleBatch's per-node GPU buffers when its proxy is destroyed or re-rendered. */
export function destroyWgpuTriangleBatchData(state: WgpuRenderState, data: RendererData): void {
  const buffers = getWgpuRendererData<WgpuTrianglesBuffers>(data);
  if (buffers !== null) disposeWgpuTrianglesBuffers(state, buffers);
}

/**
 * Draws a TriangleBatch in one indexed WebGPU draw through `drawWgpuTriangles`: node transform, alpha,
 * blend mode and color adjustment applied, the texture (when set) sampled with its own sampler. A batch
 * whose texture has no source yet draws nothing rather than drawing untextured, and a batch carrying a
 * CustomShaderMaterial draws nothing (register wgpuCustomShaderTriangleBatchRenderer to run it).
 */
export function drawWgpuTriangleBatch(state: WgpuRenderState, renderProxy: RenderProxy2D): void {
  const data = (renderProxy.source as TriangleBatch).data;
  const buffers = getWgpuRendererData<WgpuTrianglesBuffers>(renderProxy.rendererData);
  if (buffers === null || data.indexCount < 3 || data.vertexCount === 0) return;
  const runtime = getWgpuRenderStateRuntime(state);
  // A CustomShaderMaterial names a program only the custom-shader batch renderer composes. The stock
  // renderer cannot run it and does not substitute its own shading: the batch draws nothing, and the
  // miss is reported like any unresolved material.
  if (renderProxy.material?.kind === CustomShaderMaterialKind) {
    runtime.registryMiss?.(RenderRegistryTable.MaterialRenderer, CustomShaderMaterialKind);
    return;
  }
  // Pending batched quads draw first, under the state they were recorded with.
  runtime.flushPendingDraws?.(state);
  let textureBindGroup: WgpuBindGroup | null = null;
  let straightAlpha = false;
  if (data.texture !== null) {
    if (!hasTextureSource(data.texture)) return;
    const entry = resolveWgpuTexture(state, data.texture, true, SCENE2D_WORKING_COLOR_SPACE);
    if (entry === null) return;
    textureBindGroup = resolveWgpuTextureSamplerBindGroup(state, entry, data.texture.sampler);
    straightAlpha = entry.straightAlpha === true;
  }
  drawWgpuTriangles(
    state,
    data,
    buffers,
    textureBindGroup,
    straightAlpha,
    writeWgpuRenderProxy2DClipMatrix(state, renderProxy),
    renderProxy.alpha,
    getWgpuRenderProxy2DColorMatrix(renderProxy),
    renderProxy.blendMode,
  );
}

/**
 * The opt-in TriangleBatch renderer: `registerRenderer(state, TriangleBatchKind, wgpuTriangleBatchRenderer)`.
 * It keeps one buffer set per node, so batches drawn in one pass never share a stream.
 */
export const wgpuTriangleBatchRenderer: Scene2DRenderer = {
  createData: createWgpuTriangleBatchData,
  destroyData: (state, data) => destroyWgpuTriangleBatchData(state as WgpuRenderState, data),
  submit: drawWgpuTriangleBatch,
};
