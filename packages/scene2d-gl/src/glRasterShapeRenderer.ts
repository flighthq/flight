import { createRectangle, createVector2 } from '@flighthq/geometry/contract';
import { invalidateImageResource } from '@flighthq/image/contract';
import { getNodeLocalBoundsRectangle, getNodeLocalContentRevision } from '@flighthq/node/contract';
import { bindGlImageResourceTexture, resolveGlQuadMaterialRenderer } from '@flighthq/render-gl/contract';
import { getGlRenderStateRuntime } from '@flighthq/render-gl/contract';
import type { GlRenderState } from '@flighthq/render-gl/contract';
import { createCanvasHostSurface, destroyCanvasHostSurface, BatchFormat } from '@flighthq/render/contract';
import { RenderRegistryTable } from '@flighthq/render/contract';
import type { RenderProxy2D, Scene2DRenderer } from '@flighthq/render/contract';
import { computeRasterOrigin, computeRasterPixelScale, computeRasterRectangle } from '@flighthq/scene2d/contract';
import type { Shape } from '@flighthq/shape/contract';
import { ShapeKind } from '@flighthq/shape/contract';

import {
  QUAD_BATCH_INSTANCE_FLOATS,
  ensureGlQuadBatchShader,
  packGlQuadBatchMaterialInstance,
  prepareGlQuadBatchWrite,
  recordGlQuadBatchColorScaleBias,
  writeGlQuadBatchInstance,
} from './glQuadBatchWriter.ts';
import { acquireGlShapeRasterSurface, createGlShapeData, destroyGlShapeData, getGlShapeData } from './glShapeData.ts';
import { getGlShapeRasterizer } from './glShapeRasterizer.ts';

// Replays the shape's whole command stream into an offscreen 2D canvas and draws the result as one
// textured quad. Every command in the stream is replayed, not just the ones the mesh path could not
// express, which is why a state that can rasterize at all needs the full canvas command vocabulary
// registered rather than some subset of it.
//
// Drawing at all is the registered rasterizer's job, so an absent one is reported rather than quietly
// dropping the shape.
export function drawGlRasterShape(state: GlRenderState, renderProxy: RenderProxy2D): void {
  const runtime = getGlRenderStateRuntime(state);
  const source = renderProxy.source as Shape;
  const { commands } = source.data;
  if (commands.length === 0 || renderProxy.rendererData === null) return;

  const rasterizer = getGlShapeRasterizer(state);
  if (rasterizer === null) {
    runtime.registryMiss?.(RenderRegistryTable.ShapeRasterizer, ShapeKind);
    return;
  }

  const material = renderProxy.material;
  const materialRenderer = resolveGlQuadMaterialRenderer(state, material);
  if (materialRenderer === null) return;

  const version = getNodeLocalContentRevision(source);
  const shapeData = getGlShapeData(renderProxy.rendererData);
  const bounds = getNodeLocalBoundsRectangle(source);
  if (bounds.width <= 0 || bounds.height <= 0) return;

  // The raster is the shape's own pixels at the scale it asks for: the display's pixel ratio, a fixed scale
  // the transform then stretches, or its on-screen scale on each axis, capped to the device's largest
  // texture. Its rectangle is the bounds grown outward to whole raster pixels, so the raster holds exactly
  // w * ratioX by h * ratioY pixels and the quad covers exactly that rectangle: each texel lands on one
  // pixel cell, unstretched. The ratios join the invalidation check because a changed scale re-rasterizes.
  computeRasterPixelScale(
    rasterScale,
    source.data.rasterScaleMode ?? 'display',
    source.data.rasterScale ?? 1,
    renderProxy.transform2D,
    state.pixelRatio,
    bounds,
    shapeData.maxTextureSize,
  );
  const ratioX = rasterScale.x;
  const ratioY = rasterScale.y;
  computeRasterRectangle(rasterRectangle, bounds, ratioX, ratioY);
  const w = rasterRectangle.width;
  const h = rasterRectangle.height;
  const pw = Math.round(w * ratioX);
  const ph = Math.round(h * ratioY);
  if (state.canvasHost === null || state.imageHost === null) return;
  let surface = acquireGlShapeRasterSurface(state.canvasHost, state.imageHost, shapeData);
  if (surface === null) return;
  if (
    version !== shapeData.lastContentId ||
    w !== shapeData.lastW ||
    h !== shapeData.lastH ||
    ratioX !== shapeData.lastPixelRatioX ||
    ratioY !== shapeData.lastPixelRatioY
  ) {
    // The backing only grows, each side to the largest raster it has had to hold.
    if (pw > shapeData.allocW || ph > shapeData.allocH) {
      const allocW = Math.max(pw, shapeData.allocW);
      const allocH = Math.max(ph, shapeData.allocH);
      if (shapeData.image !== null) {
        const entry = runtime.context.textureSourcePremultipliedTextureCache.get(shapeData.image);
        if (entry !== undefined) {
          state.gl.deleteTexture(entry.texture);
          runtime.context.textureSourcePremultipliedTextureCache.delete(shapeData.image);
        }
      }
      destroyCanvasHostSurface(surface);
      const newSurface = createCanvasHostSurface(state.canvasHost, allocW, allocH);
      if (newSurface === null) {
        shapeData.surface = null;
        shapeData.image = null;
        shapeData.allocW = 0;
        shapeData.allocH = 0;
        return;
      }
      shapeData.surface = newSurface;
      shapeData.image = state.imageHost.createImageFromSurface?.(newSurface) ?? null;
      shapeData.allocW = allocW;
      shapeData.allocH = allocH;
      surface = newSurface;
    }
    const { context } = surface;
    // A raster smaller than the backing must not leave an earlier, larger one around it.
    context.setTransform(1, 0, 0, 1, 0, 0);
    context.clearRect(0, 0, shapeData.allocW, shapeData.allocH);
    context.setTransform(ratioX, 0, 0, ratioY, -rasterRectangle.x * ratioX, -rasterRectangle.y * ratioY);
    rasterizer(context, commands, state);
    context.setTransform(1, 0, 0, 1, 0, 0);
    // Re-reads the surface dimensions and bumps the resource version so the batch's version-aware cache
    // re-uploads from the updated backing store.
    if (shapeData.image !== null) invalidateImageResource(shapeData.image);
    shapeData.lastContentId = version;
    shapeData.lastPixelRatioX = ratioX;
    shapeData.lastPixelRatioY = ratioY;
    shapeData.lastW = w;
    shapeData.lastH = h;
  }
  // The raster occupies the backing's top-left pw by ph pixels.
  const u1 = shapeData.allocW > 0 ? pw / shapeData.allocW : 1;
  const v1 = shapeData.allocH > 0 ? ph / shapeData.allocH : 1;

  ensureGlQuadBatchShader(state);

  const t = renderProxy.transform2D;
  computeRasterOrigin(rasterOrigin, t, rasterRectangle, state.pixelRatio);
  const tx = rasterOrigin.x;
  const ty = rasterOrigin.y;

  if (shapeData.image === null) return;
  const texture = bindGlImageResourceTexture(state, shapeData.image, null, null, true);
  const straightAlpha = runtime.context.currentTextureRealization!.straightAlpha;
  const startInstance = prepareGlQuadBatchWrite(
    state,
    texture,
    straightAlpha,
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
  writeGlQuadBatchInstance(d, base, rasterShapeTransform, w, h, 0, 0, u1, v1, renderProxy.alpha);
  packGlQuadBatchMaterialInstance(state, renderProxy.materialData, startInstance);
  recordGlQuadBatchColorScaleBias(state, renderProxy.colorMatrix ?? renderProxy.colorScaleBias, startInstance);
  runtime.quadBatchWriterCount++;
}

// The canvas-only shape strategy: every shape rasterizes through the registered rasterizer, and this
// module never references the tessellator — so registering this renderer instead of glShapeRenderer
// leaves @flighthq/path's tessellatePath and shape's region resolvers out of the bundle.
//
// Choosing it means the full canvas command vocabulary must be registered on this state, unconditionally:
// every shape replays its whole command stream. Pick it for exact 2D-canvas fidelity, or to avoid
// shipping a tessellator at all; pick glMeshShapeRenderer for the opposite trade.
export const glRasterShapeRenderer: Scene2DRenderer = {
  format: BatchFormat.Quad,
  createData: createGlShapeData,
  destroyData: destroyGlShapeData,
  submit: drawGlRasterShape,
};

const rasterShapeTransform = { a: 1, b: 0, c: 0, d: 1, tx: 0, ty: 0 };
const rasterRectangle = createRectangle();
const rasterOrigin = createVector2();
const rasterScale = createVector2();
