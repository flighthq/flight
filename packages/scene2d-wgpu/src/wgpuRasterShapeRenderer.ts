import { createRectangle, createVector2 } from '@flighthq/geometry/contract';
import { invalidateImageResource } from '@flighthq/image/contract';
import { getNodeLocalBoundsRectangle, getNodeLocalContentRevision } from '@flighthq/node/contract';
import { bindWgpuImageResourceTexture, resolveWgpuQuadMaterialRenderer } from '@flighthq/render-wgpu/contract';
import { getWgpuRenderStateRuntime } from '@flighthq/render-wgpu/contract';
import type { WgpuRenderState } from '@flighthq/render-wgpu/contract';
import { createCanvasHostSurface, destroyCanvasHostSurface, BatchFormat } from '@flighthq/render/contract';
import { RenderRegistryTable } from '@flighthq/render/contract';
import type { RenderProxy2D, Scene2DRenderer } from '@flighthq/render/contract';
import { computeRasterOrigin, computeRasterPixelRatio, computeRasterRectangle } from '@flighthq/scene2d/contract';
import type { Shape } from '@flighthq/shape/contract';
import { ShapeKind } from '@flighthq/shape/contract';

import {
  QUAD_BATCH_INSTANCE_FLOATS,
  ensureWgpuQuadBatchResources,
  packWgpuQuadBatchMaterialInstance,
  prepareWgpuQuadBatchWrite,
  recordWgpuQuadBatchColorScaleBias,
  writeWgpuQuadBatchInstance,
} from './wgpuQuadBatchWriter.ts';
import {
  acquireWgpuShapeRasterSurface,
  createWgpuShapeData,
  destroyWgpuShapeData,
  getWgpuShapeData,
} from './wgpuShapeData.ts';
import { getWgpuShapeRasterizer } from './wgpuShapeRasterizer.ts';

// Replays the shape's whole command stream into an offscreen 2D canvas and draws the result as one
// textured quad. Every command in the stream is replayed, not just the ones the mesh path could not
// express, which is why a state that can rasterize at all needs the full canvas command vocabulary
// registered rather than some subset of it. Mirrors scene2d-gl/glRasterShapeRenderer.
export function drawWgpuRasterShape(state: WgpuRenderState, renderProxy: RenderProxy2D): void {
  const runtime = getWgpuRenderStateRuntime(state);
  if (runtime.renderPass === null) return;

  const source = renderProxy.source as Shape;
  const { commands } = source.data;
  if (commands.length === 0 || renderProxy.rendererData === null) return;

  const rasterizer = getWgpuShapeRasterizer(state);
  if (rasterizer === null) {
    runtime.registryMiss?.(RenderRegistryTable.ShapeRasterizer, ShapeKind);
    return;
  }

  const material = renderProxy.material;
  const materialRenderer = resolveWgpuQuadMaterialRenderer(state, material);
  if (materialRenderer === null) return;

  const shapeData = getWgpuShapeData(renderProxy.rendererData);
  if (shapeData === null) return;
  const bounds = getNodeLocalBoundsRectangle(source);
  if (bounds.width <= 0 || bounds.height <= 0) return;

  // Sized in device pixels with the replay pre-scaled to match, exactly as the text renderers treat
  // their offscreen canvases. The quad stays in local units and samples the whole texture, so a denser
  // raster is only sharper — no geometry moves with it.
  const version = getNodeLocalContentRevision(source);
  // The raster is the shape's own pixels at the scale it asks for: the display's pixel ratio, or a fixed
  // scale the transform then stretches. Its rectangle is the bounds grown outward to whole raster pixels,
  // so the texture holds exactly w * pixelRatio by h * pixelRatio pixels and the quad covers exactly that
  // rectangle: each texel lands on one pixel cell, unstretched.
  const pixelRatio = computeRasterPixelRatio(
    source.data.rasterScaleMode ?? 'display',
    source.data.rasterScale ?? 1,
    state.pixelRatio,
  );
  computeRasterRectangle(rasterRectangle, bounds, pixelRatio);
  const w = rasterRectangle.width;
  const h = rasterRectangle.height;
  if (state.canvasHost === null || state.imageHost === null) return;
  let surface = acquireWgpuShapeRasterSurface(state.canvasHost, state.imageHost, shapeData);
  if (surface === null) return;
  if (
    version !== shapeData.lastContentId ||
    w !== shapeData.lastW ||
    h !== shapeData.lastH ||
    pixelRatio !== shapeData.lastPixelRatio
  ) {
    const pw = Math.round(w * pixelRatio);
    const ph = Math.round(h * pixelRatio);
    const oldPw = shapeData.lastW > 0 ? Math.round(shapeData.lastW * shapeData.lastPixelRatio) : 0;
    const oldPh = shapeData.lastH > 0 ? Math.round(shapeData.lastH * shapeData.lastPixelRatio) : 0;
    if (pw !== oldPw || ph !== oldPh) {
      if (shapeData.image !== null) {
        const cache = runtime.context.textureSourcePremultipliedTextureCache;
        const entry = cache.get(shapeData.image);
        if (entry !== undefined) {
          entry.texture.destroy();
          cache.delete(shapeData.image);
        }
      }
      destroyCanvasHostSurface(surface);
      const newSurface = createCanvasHostSurface(state.canvasHost, pw, ph);
      if (newSurface === null) {
        shapeData.surface = null;
        shapeData.image = null;
        return;
      }
      shapeData.surface = newSurface;
      shapeData.image = state.imageHost.createImageFromSurface?.(newSurface) ?? null;
      surface = newSurface;
    }
    const { context } = surface;
    context.setTransform(
      pixelRatio,
      0,
      0,
      pixelRatio,
      -rasterRectangle.x * pixelRatio,
      -rasterRectangle.y * pixelRatio,
    );
    context.clearRect(rasterRectangle.x, rasterRectangle.y, w, h);
    rasterizer(context, commands, state);
    context.setTransform(1, 0, 0, 1, 0, 0);
    if (shapeData.image !== null) invalidateImageResource(shapeData.image);
    shapeData.lastContentId = version;
    shapeData.lastPixelRatio = pixelRatio;
    shapeData.lastW = w;
    shapeData.lastH = h;
  }

  ensureWgpuQuadBatchResources(state);

  const t = renderProxy.transform2D;
  computeRasterOrigin(rasterOrigin, t, rasterRectangle, state.pixelRatio);
  const tx = rasterOrigin.x;
  const ty = rasterOrigin.y;

  if (shapeData.image === null) return;
  const textureEntry = bindWgpuImageResourceTexture(state, shapeData.image, false, true);
  if (textureEntry === null) return;
  const startInstance = prepareWgpuQuadBatchWrite(
    state,
    textureEntry,
    null,
    renderProxy.blendMode,
    material,
    materialRenderer,
    1,
  );
  const base = startInstance * QUAD_BATCH_INSTANCE_FLOATS;
  const d = runtime.quadBatchWriterInstanceData;
  rasterShapeTransform.a = t.a;
  rasterShapeTransform.b = t.b;
  rasterShapeTransform.c = t.c;
  rasterShapeTransform.d = t.d;
  rasterShapeTransform.tx = tx;
  rasterShapeTransform.ty = ty;
  writeWgpuQuadBatchInstance(d, base, rasterShapeTransform, w, h, 0, 0, 1, 1, renderProxy.alpha);
  packWgpuQuadBatchMaterialInstance(state, renderProxy.materialData, startInstance);
  recordWgpuQuadBatchColorScaleBias(state, renderProxy.colorMatrix ?? renderProxy.colorScaleBias, startInstance);
  runtime.quadBatchWriterCount++;
}

// The canvas-only shape strategy: every shape rasterizes through the registered rasterizer, and this
// module never references the tessellator — so registering this renderer instead of
// wgpuShapeRenderer leaves @flighthq/path's tessellatePath and shape's region resolvers out of
// the bundle.
//
// Choosing it means the full canvas command vocabulary must be registered on this state, unconditionally:
// every shape replays its whole command stream. Pick it for exact 2D-canvas fidelity, or to avoid
// shipping a tessellator at all; pick wgpuMeshShapeRenderer for the opposite trade.
export const wgpuRasterShapeRenderer: Scene2DRenderer = {
  format: BatchFormat.Quad,
  createData: createWgpuShapeData,
  destroyData: destroyWgpuShapeData,
  submit: drawWgpuRasterShape,
};

const rasterShapeTransform = { a: 1, b: 0, c: 0, d: 1, tx: 0, ty: 0 };
const rasterRectangle = createRectangle();
const rasterOrigin = createVector2();
