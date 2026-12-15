import { computeRgbaCssString } from '@flighthq/color/contract';
import { invalidateImageResource } from '@flighthq/image/contract';
import type { ImageResource } from '@flighthq/image/contract';
import { getNodeLocalContentRevision } from '@flighthq/node/contract';
import type { NodeAny, RendererData } from '@flighthq/node/contract';
import { bindWgpuImageResourceTexture, resolveWgpuQuadMaterialRenderer } from '@flighthq/render-wgpu/contract';
import { getWgpuRenderStateRuntime } from '@flighthq/render-wgpu/contract';
import type { WgpuRenderState } from '@flighthq/render-wgpu/contract';
import { createCanvasHostSurface, destroyCanvasHostSurface, BatchFormat } from '@flighthq/render/contract';
import type { RenderProxy2D, RenderState, Scene2DRenderer } from '@flighthq/render/contract';
import { computeRasterPixelRatio } from '@flighthq/scene2d/contract';
import { setCanvasTextRaster } from '@flighthq/surface/contract';
import type { CanvasSurface, CanvasTextRaster } from '@flighthq/surface/contract';
import {
  computeTextFormatFontKerningString,
  computeTextFormatFontString,
  computeTextFormatLetterSpacingString,
  explainCanvasTextFormatSupport,
  getTextLabelRuntime,
  getTextLayoutResult,
  resolveCanvasTextFormatRanges,
} from '@flighthq/text/contract';
import type { TextLabel, TextLabelRuntime } from '@flighthq/text/contract';
import { createTextFormatRange } from '@flighthq/textformat/contract';
import type { TextFormat } from '@flighthq/textformat/contract';
import { computeTextLayout, computeTextLayoutGroupRuns } from '@flighthq/textlayout/contract';
import type { TextLayoutGroupRun } from '@flighthq/textlayout/contract';

import {
  QUAD_BATCH_INSTANCE_FLOATS,
  ensureWgpuQuadBatchResources,
  packWgpuQuadBatchMaterialInstance,
  prepareWgpuQuadBatchWrite,
  recordWgpuQuadBatchColorScaleBias,
  writeWgpuQuadBatchInstance,
} from './wgpuQuadBatchWriter.ts';
import { createWgpuRendererData, getWgpuRendererData } from './wgpuRendererData.ts';

interface WgpuTextLabelData extends RendererData {
  allocH: number;
  allocW: number;
  image: ImageResource | null;
  lastContentId: number;
  lastPixelRatio: number;
  // The text raster the surface was last drawn with; a change re-rasterizes the label.
  lastRaster: CanvasTextRaster | null;
  logH: number;
  logW: number;
  surface: CanvasSurface | null;
}

function createWgpuTextLabelData(_state: RenderState, _source: NodeAny): RendererData {
  return createWgpuRendererData({
    allocH: 0,
    allocW: 0,
    image: null,
    lastContentId: -1,
    lastPixelRatio: 0,
    lastRaster: null,
    logH: 0,
    logW: 0,
    surface: null,
  });
}

function destroyWgpuTextLabelData(state: WgpuRenderState, data: RendererData): void {
  const runtime = getWgpuRenderStateRuntime(state);
  const textLabelData = getWgpuRendererData<WgpuTextLabelData>(data);
  if (textLabelData === null) return;
  const { image, surface } = textLabelData;
  if (image !== null) {
    const entry = runtime.context.textureSourcePremultipliedTextureCache.get(image);
    if (entry !== undefined) {
      entry.texture.destroy();
      runtime.context.textureSourcePremultipliedTextureCache.delete(image);
    }
  }
  if (surface !== null) destroyCanvasHostSurface(surface);
}

export function drawWgpuTextLabel(state: WgpuRenderState, renderProxy: RenderProxy2D): void {
  const runtime = getWgpuRenderStateRuntime(state);
  if (runtime.renderPass === null) return;

  const source = renderProxy.source as TextLabel;
  const { text, textFormat, width: fieldWidth, height: fieldHeight } = source.data;
  if (text.length === 0) return;
  if (renderProxy.rendererData === null) return;

  const material = renderProxy.material;
  const materialRenderer = resolveWgpuQuadMaterialRenderer(state, material);
  if (materialRenderer === null) return;

  if (state.canvasHost === null || state.imageHost === null) return;
  const textData = getWgpuRendererData<WgpuTextLabelData>(renderProxy.rendererData);
  if (textData === null) return;
  let surface = textData.surface ?? _ensureWgpuTextLabelSurface(state, textData, 1, 1);
  if (surface === null) return;
  const maxTexDim = state.device.limits.maxTextureDimension2D;
  // The label rasterizes by its own controls, not the renderer's: its scale (the display's, or a fixed
  // one the transform then stretches), its glyph raster, and its sampling below.
  const pixelRatio = computeRasterPixelRatio(source.data.rasterScaleMode, source.data.rasterScale, state.pixelRatio);
  const raster: CanvasTextRaster = {
    antialiasing: source.data.antialiasing,
    fractionalPositioning: source.data.fractionalPositioning,
    hinting: source.data.hinting,
  };
  const version = getNodeLocalContentRevision(source);
  const last = textData.lastRaster;
  const rasterChanged =
    last?.antialiasing !== raster.antialiasing ||
    last.fractionalPositioning !== raster.fractionalPositioning ||
    last.hinting !== raster.hinting;

  if (version !== textData.lastContentId || pixelRatio !== textData.lastPixelRatio || rasterChanged) {
    const measure = (t: string, format: TextFormat): number => {
      surface!.context.font = computeTextFormatFontString(format);
      surface!.context.letterSpacing = computeTextFormatLetterSpacingString(format);
      surface!.context.fontKerning = computeTextFormatFontKerningString(format);
      return surface!.context.measureText(t).width;
    };

    const result = getTextLayoutResult(getTextLabelRuntime(source) as TextLabelRuntime);
    computeTextLayout(result, {
      text,
      // Measure what this context draws: see resolveCanvasTextFormatRanges.
      formatRanges: resolveCanvasTextFormatRanges(
        [createTextFormatRange(textFormat, 0, text.length)],
        explainCanvasTextFormatSupport(surface!.context),
      ),
      width: fieldWidth,
      height: fieldHeight,
      measure,
      verticalAlign: source.data.autoSize === 'none' ? source.data.verticalAlign : 'top',
      wrappedTrailingWhitespace: source.data.wrappedTrailingWhitespace,
    });

    textData.lastContentId = version;
    textData.lastPixelRatio = pixelRatio;
    textData.lastRaster = raster;
    textData.logW = 0;
    textData.logH = 0;

    if (result.groups.length === 0) return;

    let maxX = 0;
    let maxY = 0;
    for (const group of result.groups) {
      const right = group.offsetX + group.width;
      const bottom = group.offsetY + group.ascent + group.descent;
      if (right > maxX) maxX = right;
      if (bottom > maxY) maxY = bottom;
    }

    const maxLogical = Math.floor(maxTexDim / pixelRatio);
    const w = Math.min(Math.ceil(maxX), maxLogical);
    const h = Math.min(Math.ceil(maxY), maxLogical);
    if (w <= 0 || h <= 0) return;

    const pw = Math.ceil(w * pixelRatio);
    const ph = Math.ceil(h * pixelRatio);
    surface = _ensureWgpuTextLabelSurface(state, textData, pw, ph);
    if (surface === null) return;
    setCanvasTextRaster(state.canvasHost, surface, raster);

    const ctx = surface.context;
    ctx.setTransform(pixelRatio, 0, 0, pixelRatio, 0, 0);
    ctx.clearRect(0, 0, w, h);
    ctx.textBaseline = 'alphabetic';
    ctx.textAlign = 'start';

    for (const group of result.groups) {
      ctx.font = computeTextFormatFontString(group.format);
      ctx.letterSpacing = computeTextFormatLetterSpacingString(group.format);
      ctx.fontKerning = computeTextFormatFontKerningString(group.format);
      ctx.fillStyle = computeRgbaCssString(group.format.color ?? 0x000000ff);
      // Each tab-free run draws at its layout x, so text after a tab sits on the layout's tab stop.
      const runCount = computeTextLayoutGroupRuns(_groupRuns, text, group);
      for (let r = 0; r < runCount; r++) {
        const run = _groupRuns[r];
        ctx.fillText(text.substring(run.start, run.end), group.offsetX + run.x, group.offsetY + group.ascent * 0.815);
      }
    }

    if (textData.image !== null) invalidateImageResource(textData.image);

    textData.logW = w;
    textData.logH = h;
  }

  if (textData.logW <= 0 || textData.logH <= 0) return;

  ensureWgpuQuadBatchResources(state);

  if (textData.image === null) return;
  const textureEntry = bindWgpuImageResourceTexture(state, textData.image, false, true);
  if (textureEntry === null) return;
  const startInstance = prepareWgpuQuadBatchWrite(
    state,
    textureEntry,
    null,
    renderProxy.blendMode,
    material,
    materialRenderer,
    1,
    source.data.smoothing,
  );
  const base = startInstance * QUAD_BATCH_INSTANCE_FLOATS;
  const d = runtime.quadBatchWriterInstanceData;
  const t = renderProxy.transform2D;
  writeWgpuQuadBatchInstance(d, base, t, textData.logW, textData.logH, 0, 0, 1, 1, renderProxy.alpha);
  packWgpuQuadBatchMaterialInstance(state, renderProxy.materialData, startInstance);
  recordWgpuQuadBatchColorScaleBias(state, renderProxy.colorMatrix ?? renderProxy.colorScaleBias, startInstance);
  runtime.quadBatchWriterCount++;
}

export const wgpuTextLabelRenderer: Scene2DRenderer = {
  format: BatchFormat.Quad,
  createData: createWgpuTextLabelData,
  destroyData: destroyWgpuTextLabelData,
  submit: drawWgpuTextLabel,
};

function _ensureWgpuTextLabelSurface(
  state: WgpuRenderState,
  data: WgpuTextLabelData,
  pw: number,
  ph: number,
): CanvasSurface | null {
  if (data.surface !== null && data.allocW === pw && data.allocH === ph) return data.surface;
  if (data.surface !== null) {
    if (data.image !== null) {
      const cache = getWgpuRenderStateRuntime(state).context.textureSourcePremultipliedTextureCache;
      const entry = cache.get(data.image);
      if (entry !== undefined) {
        entry.texture.destroy();
        cache.delete(data.image);
      }
    }
    destroyCanvasHostSurface(data.surface);
  }
  const canvasHost = state.canvasHost;
  const imageHost = state.imageHost;
  if (canvasHost === null || imageHost === null) {
    data.surface = null;
    data.image = null;
    data.allocW = 0;
    data.allocH = 0;
    return null;
  }
  const surface = createCanvasHostSurface(canvasHost, pw, ph);
  if (surface === null) {
    data.surface = null;
    data.image = null;
    data.allocW = 0;
    data.allocH = 0;
    return null;
  }
  data.surface = surface;
  data.image = imageHost.createImageFromSurface?.(surface) ?? null;
  data.allocW = pw;
  data.allocH = ph;
  return surface;
}

const _groupRuns: TextLayoutGroupRun[] = [];
