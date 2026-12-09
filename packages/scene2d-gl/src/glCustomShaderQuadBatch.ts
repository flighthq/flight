import { CustomShaderMaterialKind } from '@flighthq/materials/contract';
import type { CustomShaderMaterial, ShaderAttribute } from '@flighthq/materials/contract';
import type { QuadBatch } from '@flighthq/quadbatch/contract';
import { getGlRenderStateRuntime, resolveGlTexture } from '@flighthq/render-gl/contract';
import type { GlRenderState } from '@flighthq/render-gl/contract';
import { BatchFormat, SCENE2D_WORKING_COLOR_SPACE, noopRendererData } from '@flighthq/render/contract';
import type { RenderProxy2D, SpriteRenderer } from '@flighthq/render/contract';
import { getTextureHeight, getTextureWidth, hasTextureSource } from '@flighthq/texture/contract';
import { TextureAtlasRotation } from '@flighthq/textureatlas/contract';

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
  const data = (renderProxy.source as QuadBatch).data;
  const { atlas, ids, instanceCount, transforms } = data;
  if (atlas === null || atlas.texture === null || !hasTextureSource(atlas.texture) || instanceCount === 0) return;
  const runtime = getGlRenderStateRuntime(state);
  runtime.flushPendingDraws?.(state);
  if (resolveGlTexture(state, atlas.texture, true, SCENE2D_WORKING_COLOR_SPACE) === null) return;
  const texture = runtime.context.currentTextureRealization;

  const vertexCapacity = instanceCount * 4;
  if (_positions.length < vertexCapacity * 2) {
    _positions = new Float32Array(vertexCapacity * 2);
    _uvs = new Float32Array(vertexCapacity * 3);
    _indices = new Uint32Array(instanceCount * 6);
  }
  const streamNames = data.attributes === null ? [] : Object.keys(data.attributes);
  for (const name of streamNames) {
    const { components } = data.attributes![name];
    let expanded = _attributes[name];
    if (expanded === undefined || expanded.values.length < vertexCapacity * components) {
      expanded = { components, values: new Float32Array(vertexCapacity * components) };
      _attributes[name] = expanded;
    }
    expanded.components = components;
  }

  const regions = atlas.regions;
  const iw = 1 / Math.max(1, getTextureWidth(atlas.texture));
  const ih = 1 / Math.max(1, getTextureHeight(atlas.texture));
  const isVector2 = data.transformType === 'vector2';
  let quads = 0;
  for (let i = 0; i < instanceCount; i++) {
    const id = ids[i];
    if (id >= regions.length) continue;
    const region = regions[id];
    if (region.width <= 0 || region.height <= 0) continue;
    let a = 1,
      b = 0,
      c = 0,
      d = 1,
      tx: number,
      ty: number;
    if (isVector2) {
      tx = transforms[i * 2];
      ty = transforms[i * 2 + 1];
    } else {
      const o = i * 6;
      a = transforms[o];
      b = transforms[o + 1];
      c = transforms[o + 2];
      d = transforms[o + 3];
      tx = transforms[o + 4];
      ty = transforms[o + 5];
    }
    const rotated = region.rotation !== TextureAtlasRotation.None;
    const counterclockwise = region.rotation === TextureAtlasRotation.Counterclockwise90;
    const w = rotated ? region.height : region.width;
    const h = rotated ? region.width : region.height;
    const u0 = region.x * iw;
    const v0 = region.y * ih;
    const u1 = (region.x + region.width) * iw;
    const v1 = (region.y + region.height) * ih;
    // Texture coordinate = origin + axisU * cornerX + axisV * cornerY, as the stock quad shader maps it.
    const originU = rotated ? (counterclockwise ? u0 : u1) : u0;
    const originV = rotated && counterclockwise ? v1 : v0;
    const axisUU = rotated ? 0 : u1 - u0;
    const axisUV = rotated ? (counterclockwise ? v0 - v1 : v1 - v0) : 0;
    const axisVU = rotated ? (counterclockwise ? u1 - u0 : u0 - u1) : 0;
    const axisVV = rotated ? 0 : v1 - v0;
    const vertex = quads * 4;
    for (let corner = 0; corner < 4; corner++) {
      const cx = CORNER_X[corner];
      const cy = CORNER_Y[corner];
      const p = (vertex + corner) * 2;
      _positions[p] = a * cx * w + c * cy * h + tx;
      _positions[p + 1] = b * cx * w + d * cy * h + ty;
      const t = (vertex + corner) * 3;
      _uvs[t] = originU + axisUU * cx + axisVU * cy;
      _uvs[t + 1] = originV + axisUV * cx + axisVV * cy;
      _uvs[t + 2] = 0;
    }
    for (const name of streamNames) {
      const source = data.attributes![name];
      const target = _attributes[name].values;
      const n = source.components;
      for (let corner = 0; corner < 4; corner++) {
        for (let k = 0; k < n; k++) target[(vertex + corner) * n + k] = source.values[i * n + k] ?? 0;
      }
    }
    const index = quads * 6;
    _indices[index] = vertex;
    _indices[index + 1] = vertex + 1;
    _indices[index + 2] = vertex + 2;
    _indices[index + 3] = vertex;
    _indices[index + 4] = vertex + 2;
    _indices[index + 5] = vertex + 3;
    quads++;
  }
  if (quads === 0) return;

  let streams: Record<string, ShaderAttribute> | null = null;
  if (streamNames.length > 0) {
    streams = {};
    for (const name of streamNames) streams[name] = _attributes[name];
  }
  _triangles.positions = _positions;
  _triangles.uvs = _uvs;
  _triangles.indices = _indices;
  _triangles.vertexCount = quads * 4;
  _triangles.indexCount = quads * 6;
  state.applyBlendMode?.(state, renderProxy.blendMode);
  drawGlCustomShaderTriangles(
    state,
    _triangles,
    streams,
    material as Readonly<CustomShaderMaterial>,
    texture,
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

const CORNER_X = [0, 1, 1, 0];
const CORNER_Y = [0, 0, 1, 1];

// Expansion scratch reused across draws on the single-threaded render loop, grown to the largest batch.
let _positions = new Float32Array(0);
let _uvs = new Float32Array(0);
let _indices = new Uint32Array(0);
const _attributes: Record<string, ShaderAttribute> = {};
const _triangles = {
  colors: null,
  culling: 'none' as const,
  indexCount: 0,
  indices: _indices,
  positions: _positions,
  uvs: _uvs,
  vertexCount: 0,
};
