import { CustomShaderMaterialKind } from '@flighthq/materials/contract';
import type { CustomShaderMaterial } from '@flighthq/materials/contract';
import type { NodeAny, RendererData } from '@flighthq/node/contract';
import {
  createWgpuTrianglesBuffers,
  disposeWgpuTrianglesBuffers,
  getWgpuRenderStateRuntime,
  resolveWgpuTexture,
  resolveWgpuTextureSamplerBindGroup,
} from '@flighthq/render-wgpu/contract';
import type { WgpuBindGroup, WgpuRenderState, WgpuTrianglesBuffers } from '@flighthq/render-wgpu/contract';
import { SCENE2D_WORKING_COLOR_SPACE } from '@flighthq/render/contract';
import type { RenderProxy2D, RenderState, Scene2DRenderer } from '@flighthq/render/contract';
import { hasTextureSource } from '@flighthq/texture/contract';
import type { TriangleBatch } from '@flighthq/trianglebatch/contract';

import type { WgpuCustomShaderBatchBuffers } from './types/WgpuCustomShaderBatch.ts';
import {
  createWgpuCustomShaderBatchBuffers,
  disposeWgpuCustomShaderBatchBuffers,
  drawWgpuCustomShaderTriangles,
} from './wgpuCustomShaderBatch.ts';
import { createWgpuRendererData, getWgpuRendererData } from './wgpuRendererData.ts';
import { getWgpuRenderProxy2DColorMatrix, writeWgpuRenderProxy2DClipMatrix } from './wgpuRenderProxy2DDraw.ts';
import { drawWgpuTriangleBatch } from './wgpuTriangleBatch.ts';

/**
 * A TriangleBatch's per-node GPU buffers under the custom-shader renderer: the stock set for a batch drawn
 * without a CustomShaderMaterial, and the custom set for one drawn with it. Both start empty.
 */
export function createWgpuCustomShaderTriangleBatchData(_state: RenderState, _source: NodeAny): RendererData {
  return createWgpuRendererData<WgpuCustomShaderTriangleBatchData>({
    custom: createWgpuCustomShaderBatchBuffers(),
    stock: createWgpuTrianglesBuffers(),
  });
}

/** Retires both buffer sets when the node's proxy is destroyed or re-rendered. */
export function destroyWgpuCustomShaderTriangleBatchData(state: WgpuRenderState, data: RendererData): void {
  const buffers = getWgpuRendererData<WgpuCustomShaderTriangleBatchData>(data);
  if (buffers === null) return;
  disposeWgpuTrianglesBuffers(state, buffers.stock);
  disposeWgpuCustomShaderBatchBuffers(state, buffers.custom);
}

/**
 * Draws a TriangleBatch whose material is a CustomShaderMaterial through the batch hook source its key
 * holds, with the batch's named per-vertex attribute streams; any other batch draws exactly as
 * `drawWgpuTriangleBatch`. A custom-shaded batch whose material cannot draw draws nothing (see
 * explainWgpuCustomShaderBatch).
 */
export function drawWgpuCustomShaderTriangleBatch(state: WgpuRenderState, renderProxy: RenderProxy2D): void {
  const buffers = getWgpuRendererData<WgpuCustomShaderTriangleBatchData>(renderProxy.rendererData);
  if (buffers === null) return;
  const material = renderProxy.material;
  if (material === null || material.kind !== CustomShaderMaterialKind) {
    // The stock draw reads its own buffer set from the proxy; lend it for the call.
    const own = renderProxy.rendererData;
    renderProxy.rendererData = buffers.stock as unknown as RendererData;
    drawWgpuTriangleBatch(state, renderProxy);
    renderProxy.rendererData = own;
    return;
  }
  const data = (renderProxy.source as TriangleBatch).data;
  if (data.indexCount < 3 || data.vertexCount === 0) return;
  getWgpuRenderStateRuntime(state).flushPendingDraws?.(state);
  let textureBindGroup: WgpuBindGroup | null = null;
  let straightAlpha = false;
  if (data.texture !== null) {
    if (!hasTextureSource(data.texture)) return;
    const entry = resolveWgpuTexture(state, data.texture, true, SCENE2D_WORKING_COLOR_SPACE);
    if (entry === null) return;
    textureBindGroup = resolveWgpuTextureSamplerBindGroup(state, entry, data.texture.sampler);
    straightAlpha = entry.straightAlpha === true;
  }
  drawWgpuCustomShaderTriangles(
    state,
    data,
    data.attributes ?? null,
    material as Readonly<CustomShaderMaterial>,
    buffers.custom,
    textureBindGroup,
    straightAlpha,
    writeWgpuRenderProxy2DClipMatrix(state, renderProxy),
    renderProxy.alpha,
    getWgpuRenderProxy2DColorMatrix(renderProxy),
    renderProxy.blendMode,
  );
}

/**
 * The opt-in TriangleBatch renderer that also draws CustomShaderMaterial batches. Register it in place of
 * `wgpuTriangleBatchRenderer`: `registerRenderer(state, TriangleBatchKind, wgpuCustomShaderTriangleBatchRenderer)`.
 */
export const wgpuCustomShaderTriangleBatchRenderer: Scene2DRenderer = {
  createData: createWgpuCustomShaderTriangleBatchData,
  destroyData: (state, data) => destroyWgpuCustomShaderTriangleBatchData(state as WgpuRenderState, data),
  submit: drawWgpuCustomShaderTriangleBatch,
};

interface WgpuCustomShaderTriangleBatchData {
  custom: WgpuCustomShaderBatchBuffers;
  stock: WgpuTrianglesBuffers;
}
