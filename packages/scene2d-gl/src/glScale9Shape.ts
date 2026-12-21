import { allocateEntity } from '@flighthq/entity/contract';
import type { EntityConstruction } from '@flighthq/entity/contract';
import { createRectangle } from '@flighthq/geometry/contract';
import type { MatrixLike } from '@flighthq/geometry/contract';
import { invalidateImageResource } from '@flighthq/image/contract';
import type { HostImageCapability, ImageResource } from '@flighthq/image/contract';
import { getNodeLocalBoundsRectangle, getNodeLocalContentRevision } from '@flighthq/node/contract';
import type { NodeAny, RendererData } from '@flighthq/node/contract';
import { bindGlImageResourceTexture, drawGlQuad, useGlProgram } from '@flighthq/render-gl/contract';
import { getGlRenderStateRuntime } from '@flighthq/render-gl/contract';
import { setGlBaseUniforms, setGlMatrixFromValues } from '@flighthq/render-gl/contract';
import type { GlContext, GlRenderState } from '@flighthq/render-gl/contract';
import { createCanvasHostSurface, destroyCanvasHostSurface } from '@flighthq/render/contract';
import { RenderRegistryTable } from '@flighthq/render/contract';
import type { RenderProxy2D, Scene2DRenderer } from '@flighthq/render/contract';
import { computeShapeBoundsRectangle, mapScale9ShapeCommands } from '@flighthq/shape/contract';
import type { Scale9Shape, ShapeCommandToken } from '@flighthq/shape/contract';
import { Scale9ShapeKind } from '@flighthq/shape/contract';
import type { CanvasSurface, HostCanvasCapability } from '@flighthq/surface/contract';

import { flushGlQuadBatchWriter } from './glQuadBatchWriter.ts';
import { buildGlScale9Mapper } from './glScale9Mapper.ts';
import { drawGlShape } from './glShape.ts';
import { getGlShapeRasterizer } from './glShapeRasterizer.ts';

interface GlScale9ShapeData extends RendererData {
  image: ImageResource | null;
  lastH: number;
  lastScaleX: number;
  lastScaleY: number;
  lastContentId: number;
  lastPixelRatio: number;
  lastW: number;
  surface: CanvasSurface | null;
}

const _remappedCommands: ShapeCommandToken[] = [];

export function acquireGlScale9ShapeRasterSurface(
  canvasHost: Readonly<HostCanvasCapability>,
  imageHost: Readonly<HostImageCapability>,
  data: GlScale9ShapeData,
): CanvasSurface | null {
  const existing = data.surface;
  if (existing !== null) return existing;
  const surface = createCanvasHostSurface(canvasHost, 1, 1);
  if (surface === null) return null;
  data.surface = surface;
  data.image = imageHost.createImageFromSurface?.(surface) ?? null;
  return surface;
}

export function createGlScale9ShapeData(_state: GlRenderState, _source: NodeAny): RendererData | null {
  const out = allocateEntity<GlScale9ShapeData>();
  initializeGlScale9ShapeData(out, _state, _source);
  return out;
}

// Remove the Image-keyed GPU entry before returning this per-node surface to the provider that created it.
export function destroyGlScale9ShapeData(state: GlRenderState, data: RendererData): void {
  const shapeData = getGlScale9ShapeData(data);
  const { image, surface } = shapeData;
  if (image !== null) {
    const cache = getGlRenderStateRuntime(state).context.textureSourcePremultipliedTextureCache;
    const entry = cache.get(image);
    if (entry !== undefined) {
      state.gl.deleteTexture(entry.texture);
      cache.delete(image);
    }
  }
  if (surface !== null) destroyCanvasHostSurface(surface);
}

export function drawGlScale9Shape(state: GlRenderState, renderProxy: RenderProxy2D): void {
  const runtime = getGlRenderStateRuntime(state);
  flushGlQuadBatchWriter(state);
  const source = renderProxy.source as Scale9Shape;
  const { commands, scale9Grid } = source.data;
  const version = getNodeLocalContentRevision(source);
  if (commands.length === 0) return;
  if (renderProxy.rendererData === null) return;

  // A fill with no tessellated form is the registered rasterizer's job; an absent one is reported
  // rather than quietly dropping the fill.
  const rasterizer = getGlShapeRasterizer(state);
  if (rasterizer === null) {
    getGlRenderStateRuntime(state).registryMiss?.(RenderRegistryTable.ShapeRasterizer, Scale9ShapeKind);
    return;
  }

  // The grid lays out the geometry; a stroke's overhang past it keeps its authored width, so the
  // raster spans the laid-out geometry plus that overhang and is placed at the ink origin.
  const bounds = getNodeLocalBoundsRectangle(source);
  computeShapeBoundsRectangle(_fillBounds, source, 'fill');
  const mapper = buildGlScale9Mapper(_fillBounds, scale9Grid, source.scaleX, source.scaleY);
  if (mapper === null) {
    drawGlShape(state, renderProxy);
    return;
  }

  const shapeData = getGlScale9ShapeData(renderProxy.rendererData);
  const pixelRatio = state.pixelRatio;
  const w = Math.ceil(bounds.width - _fillBounds.width + _fillBounds.width * source.scaleX);
  const h = Math.ceil(bounds.height - _fillBounds.height + _fillBounds.height * source.scaleY);
  if (w <= 0 || h <= 0) return;
  if (state.canvasHost === null || state.imageHost === null) return;
  let surface = acquireGlScale9ShapeRasterSurface(state.canvasHost, state.imageHost, shapeData);
  if (surface === null) return;
  // Sized in device pixels with the replay pre-scaled to match, exactly as glTextLabel and glRichText
  // treat their offscreen canvases. The quad below stays in local units and samples the whole texture,
  // so a denser raster is only sharper — no geometry moves with it.

  if (
    version !== shapeData.lastContentId ||
    w !== shapeData.lastW ||
    h !== shapeData.lastH ||
    source.scaleX !== shapeData.lastScaleX ||
    source.scaleY !== shapeData.lastScaleY ||
    pixelRatio !== shapeData.lastPixelRatio
  ) {
    const pw = Math.ceil(w * pixelRatio);
    const ph = Math.ceil(h * pixelRatio);
    const oldPw = shapeData.lastW > 0 ? Math.ceil(shapeData.lastW * shapeData.lastPixelRatio) : 0;
    const oldPh = shapeData.lastH > 0 ? Math.ceil(shapeData.lastH * shapeData.lastPixelRatio) : 0;
    if (pw !== oldPw || ph !== oldPh) {
      if (shapeData.image !== null) {
        const entry = runtime.context.textureSourcePremultipliedTextureCache.get(shapeData.image);
        if (entry !== undefined) {
          state.gl.deleteTexture(entry.texture);
          runtime.context.textureSourcePremultipliedTextureCache.delete(shapeData.image);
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
    context.setTransform(pixelRatio, 0, 0, pixelRatio, -bounds.x * pixelRatio, -bounds.y * pixelRatio);
    context.clearRect(bounds.x, bounds.y, w, h);
    mapScale9ShapeCommands(_remappedCommands, commands, mapper);
    rasterizer(context, _remappedCommands, state);
    context.setTransform(1, 0, 0, 1, 0, 0);
    if (shapeData.image !== null) invalidateImageResource(shapeData.image);
    shapeData.lastH = h;
    shapeData.lastScaleX = source.scaleX;
    shapeData.lastScaleY = source.scaleY;
    shapeData.lastContentId = version;
    shapeData.lastPixelRatio = pixelRatio;
    shapeData.lastW = w;
  }

  useGlProgram(state);

  const gl = state.gl;
  if (shapeData.image === null) return;
  bindGlImageResourceTexture(state, shapeData.image, null, null, true);

  const { matrixArray } = runtime;
  const locations = runtime.context.currentShader!.locations!;
  setGlBaseUniforms(gl, locations, renderProxy);

  const t = renderProxy.transform2D;
  setStrippedGlMatrixFromValues(
    gl,
    locations,
    matrixArray,
    t,
    source.scaleX,
    source.scaleY,
    runtime.renderTargetViewport?.width ?? gl.drawingBufferWidth,
    runtime.renderTargetViewport?.height ?? gl.drawingBufferHeight,
  );

  drawGlQuad(state, bounds.x, bounds.y, bounds.x + w, bounds.y + h, 0, 0, 1, 1);
}

export function drawGlScale9ShapeMask(state: GlRenderState, data: RenderProxy2D): void {
  drawGlScale9Shape(state, data);
}

export function getGlScale9ShapeData(data: RendererData): GlScale9ShapeData {
  return data as GlScale9ShapeData;
}

export const glScale9ShapeRenderer: Scene2DRenderer = {
  createData: createGlScale9ShapeData,
  destroyData: destroyGlScale9ShapeData,
  submit: drawGlScale9Shape,
};

export function initializeGlScale9ShapeData(
  out: EntityConstruction<GlScale9ShapeData>,
  _state: GlRenderState,
  _source: NodeAny,
): void {
  out.image = null;
  out.lastH = 0;
  out.lastScaleX = -1;
  out.lastScaleY = -1;
  out.lastContentId = -1;
  out.lastPixelRatio = 0;
  out.lastW = 0;
  out.surface = null;
}

function setStrippedGlMatrixFromValues(
  gl: GlContext,
  loc: Parameters<typeof setGlMatrixFromValues>[1],
  m: Float32Array,
  t: Readonly<MatrixLike>,
  scaleX: number,
  scaleY: number,
  viewportWidth: number,
  viewportHeight: number,
): void {
  const a = scaleX !== 0 ? t.a / scaleX : t.a;
  const b = scaleX !== 0 ? t.b / scaleX : t.b;
  const c = scaleY !== 0 ? t.c / scaleY : t.c;
  const d = scaleY !== 0 ? t.d / scaleY : t.d;
  setGlMatrixFromValues(gl, loc, m, a, b, c, d, t.tx, t.ty, viewportWidth, viewportHeight);
}

const _fillBounds = createRectangle();
