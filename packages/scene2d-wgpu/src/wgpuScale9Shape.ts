import { createRectangle } from '@flighthq/geometry/contract';
import { invalidateImageResource } from '@flighthq/image/contract';
import type { HostImageCapability, ImageResource } from '@flighthq/image/contract';
import { getNodeLocalBoundsRectangle, getNodeLocalContentRevision } from '@flighthq/node/contract';
import type { NodeAny, RendererData } from '@flighthq/node/contract';
import { bindWgpuImageResourceTexture, drawWgpuQuadWithTransform } from '@flighthq/render-wgpu/contract';
import { getWgpuRenderStateRuntime } from '@flighthq/render-wgpu/contract';
import type { WgpuRenderState } from '@flighthq/render-wgpu/contract';
import { createCanvasHostSurface, destroyCanvasHostSurface } from '@flighthq/render/contract';
import { RenderRegistryTable } from '@flighthq/render/contract';
import type { RenderProxy2D, RenderState, Scene2DRenderer } from '@flighthq/render/contract';
import { computeShapeBoundsRectangle, mapScale9ShapeCommands, Scale9ShapeKind } from '@flighthq/shape/contract';
import type { Scale9Shape, ShapeCommandToken } from '@flighthq/shape/contract';
import type { CanvasSurface, HostCanvasCapability } from '@flighthq/surface/contract';

import { flushWgpuQuadBatchWriter } from './wgpuQuadBatchWriter.ts';
import { createWgpuRendererData, getWgpuRendererData } from './wgpuRendererData.ts';
import { buildWgpuScale9Mapper } from './wgpuScale9Mapper.ts';
import { drawWgpuShape } from './wgpuShape.ts';
import { getWgpuShapeRasterizer } from './wgpuShapeRasterizer.ts';

// Scale9 rasterizes its remapped shape commands into a per-node 2D surface at the scaled size, uploads
// that surface's stable Image through the shared texture cache, and draws a quad with the scale stripped
// from the transform (the size is already baked into the texture). Mirrors the Gl Scale9 renderer.
interface WgpuScale9ShapeData extends RendererData {
  image: ImageResource | null;
  lastH: number;
  lastScaleX: number;
  lastScaleY: number;
  lastContentId: number;
  lastPixelRatio: number;
  lastW: number;
  surface: CanvasSurface | null;
}

export function acquireWgpuScale9ShapeRasterSurface(
  canvasHost: Readonly<HostCanvasCapability>,
  imageHost: Readonly<HostImageCapability>,
  data: WgpuScale9ShapeData,
): CanvasSurface | null {
  const existing = data.surface;
  if (existing !== null) return existing;
  const surface = createCanvasHostSurface(canvasHost, 1, 1);
  if (surface === null) return null;
  data.surface = surface;
  data.image = imageHost.createImageFromSurface?.(surface) ?? null;
  return surface;
}

export function createWgpuScale9ShapeData(_state: RenderState, _source: NodeAny): RendererData {
  return createWgpuRendererData({
    image: null,
    lastH: 0,
    lastScaleX: -1,
    lastScaleY: -1,
    lastContentId: -1,
    lastPixelRatio: 0,
    lastW: 0,
    surface: null,
  });
}

export function destroyWgpuScale9ShapeData(state: WgpuRenderState, data: RendererData): void {
  const shapeData = getWgpuScale9ShapeData(data);
  if (shapeData === null) return;
  const { image, surface } = shapeData;
  if (image !== null) {
    const cache = getWgpuRenderStateRuntime(state).context.textureSourcePremultipliedTextureCache;
    const entry = cache.get(image);
    if (entry !== undefined) {
      entry.texture.destroy();
      cache.delete(image);
    }
  }
  if (surface !== null) destroyCanvasHostSurface(surface);
}

export function drawWgpuScale9Shape(state: WgpuRenderState, renderProxy: RenderProxy2D): void {
  const runtime = getWgpuRenderStateRuntime(state);
  if (runtime.renderPass === null) return;
  flushWgpuQuadBatchWriter(state);

  const source = renderProxy.source as Scale9Shape;
  const { commands, scale9Grid } = source.data;
  const version = getNodeLocalContentRevision(source);
  if (commands.length === 0) return;
  if (renderProxy.rendererData === null) return;

  // A fill with no tessellated form is the registered rasterizer's job; an absent one is reported
  // rather than quietly dropping the fill.
  const rasterizer = getWgpuShapeRasterizer(state);
  if (rasterizer === null) {
    getWgpuRenderStateRuntime(state).registryMiss?.(RenderRegistryTable.ShapeRasterizer, Scale9ShapeKind);
    return;
  }

  // The grid lays out the geometry; a stroke's overhang past it keeps its authored width, so the
  // raster spans the laid-out geometry plus that overhang and is placed at the ink origin.
  const bounds = getNodeLocalBoundsRectangle(source);
  computeShapeBoundsRectangle(_fillBounds, source, 'fill');
  const mapper = buildWgpuScale9Mapper(_fillBounds, scale9Grid, source.scaleX, source.scaleY);
  if (mapper === null) {
    drawWgpuShape(state, renderProxy);
    return;
  }

  const shapeData = getWgpuScale9ShapeData(renderProxy.rendererData);
  const pixelRatio = state.pixelRatio;
  if (shapeData === null) return;
  const w = Math.ceil(bounds.width - _fillBounds.width + _fillBounds.width * source.scaleX);
  const h = Math.ceil(bounds.height - _fillBounds.height + _fillBounds.height * source.scaleY);
  if (w <= 0 || h <= 0) return;
  if (state.canvasHost === null || state.imageHost === null) return;
  let surface = acquireWgpuScale9ShapeRasterSurface(state.canvasHost, state.imageHost, shapeData);
  if (surface === null) return;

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

  if (shapeData.image === null) return;
  const entry = bindWgpuImageResourceTexture(state, shapeData.image, false, true);
  if (entry === null) return;

  // Strip the node scale from the transform: the texture is already rasterized at the scaled size, so
  // the quad must be drawn at unit scale (only the non-scale parts of the transform apply).
  const t = renderProxy.transform2D;
  const a = source.scaleX !== 0 ? t.a / source.scaleX : t.a;
  const b = source.scaleX !== 0 ? t.b / source.scaleX : t.b;
  const c = source.scaleY !== 0 ? t.c / source.scaleY : t.c;
  const d = source.scaleY !== 0 ? t.d / source.scaleY : t.d;
  drawWgpuQuadWithTransform(
    state,
    renderProxy,
    { a, b, c, d, tx: t.tx, ty: t.ty },
    entry,
    bounds.x,
    bounds.y,
    bounds.x + w,
    bounds.y + h,
    0,
    0,
    1,
    1,
  );
}

export function drawWgpuScale9ShapeMask(state: WgpuRenderState, data: RenderProxy2D): void {
  drawWgpuScale9Shape(state, data);
}

export const wgpuScale9ShapeRenderer: Scene2DRenderer = {
  createData: createWgpuScale9ShapeData,
  destroyData: destroyWgpuScale9ShapeData,
  submit: drawWgpuScale9Shape,
};

export function getWgpuScale9ShapeData(data: RendererData): WgpuScale9ShapeData | null {
  return getWgpuRendererData<WgpuScale9ShapeData>(data);
}

const _remappedCommands: ShapeCommandToken[] = [];

const _fillBounds = createRectangle();
