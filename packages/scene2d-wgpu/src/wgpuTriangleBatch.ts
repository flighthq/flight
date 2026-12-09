import type { NodeAny, RendererData } from '@flighthq/node/contract';
import {
  createWgpuTrianglesBuffers,
  disposeWgpuTrianglesBuffers,
  drawWgpuTriangles,
  getWgpuRenderPassViewport,
  getWgpuRenderStateRuntime,
  resolveWgpuTexture,
  resolveWgpuTextureSamplerBindGroup,
} from '@flighthq/render-wgpu/contract';
import type { WgpuBindGroup, WgpuRenderState, WgpuTrianglesBuffers } from '@flighthq/render-wgpu/contract';
import { SCENE2D_WORKING_COLOR_SPACE } from '@flighthq/render/contract';
import type { RenderProxy2D, RenderState, Scene2DRenderer } from '@flighthq/render/contract';
import { hasTextureSource } from '@flighthq/texture/contract';
import type { TriangleBatch } from '@flighthq/trianglebatch/contract';

import { createWgpuRendererData, getWgpuRendererData } from './wgpuRendererData.ts';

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
 * whose texture has no source yet draws nothing rather than drawing untextured.
 */
export function drawWgpuTriangleBatch(state: WgpuRenderState, renderProxy: RenderProxy2D): void {
  const data = (renderProxy.source as TriangleBatch).data;
  const buffers = getWgpuRendererData<WgpuTrianglesBuffers>(renderProxy.rendererData);
  if (buffers === null || data.indexCount < 3 || data.vertexCount === 0) return;
  // Pending batched quads draw first, under the state they were recorded with.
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
  drawWgpuTriangles(
    state,
    data,
    buffers,
    textureBindGroup,
    straightAlpha,
    writeWgpuTriangleBatchMatrix(state, renderProxy),
    renderProxy.alpha,
    getWgpuTriangleBatchColorMatrix(renderProxy),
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

// The node's color adjustment as the 4x5 row-major matrix the triangle draw takes: the full matrix when
// the node carries one, else its scale/bias as a diagonal, else null.
function getWgpuTriangleBatchColorMatrix(renderProxy: Readonly<RenderProxy2D>): Readonly<Float32Array> | null {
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

// Column-major mat3 = projection · world transform over the open pass's viewport, the same clip space
// the shape mesh and quad paths build.
function writeWgpuTriangleBatchMatrix(state: WgpuRenderState, renderProxy: Readonly<RenderProxy2D>): Float32Array {
  const viewport = getWgpuRenderPassViewport(state);
  const iw = 2 / (viewport.width || 1);
  const ih = 2 / (viewport.height || 1);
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

// Per-draw staging, written immediately before each drawWgpuTriangles on the single-threaded render loop.
const _colorMatrix = new Float32Array(20);
const _matrix = new Float32Array(9);
