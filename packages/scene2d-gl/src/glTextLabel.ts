import { computeRgbaCssString } from '@flighthq/color/contract';
import { allocateEntity } from '@flighthq/entity/contract';
import type { EntityConstruction } from '@flighthq/entity/contract';
import { invalidateImageResource } from '@flighthq/image/contract';
import type { ImageResource } from '@flighthq/image/contract';
import { getNodeLocalContentRevision } from '@flighthq/node/contract';
import type { NodeAny, RendererData } from '@flighthq/node/contract';
import { bindGlImageResourceTexture, resolveGlQuadMaterialRenderer } from '@flighthq/render-gl/contract';
import { getGlRenderStateRuntime } from '@flighthq/render-gl/contract';
import type { GlRenderState } from '@flighthq/render-gl/contract';
import { createCanvasHostSurface, destroyCanvasHostSurface, BatchFormat } from '@flighthq/render/contract';
import type { RenderProxy2D, Scene2DRenderer } from '@flighthq/render/contract';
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
  ensureGlQuadBatchShader,
  packGlQuadBatchMaterialInstance,
  prepareGlQuadBatchWrite,
  recordGlQuadBatchColorScaleBias,
  writeGlQuadBatchInstance,
} from './glQuadBatchWriter.ts';

// NodeRenderer-private scratch state stored as an Entity in the opaque RendererData slot.
interface GlTextLabelData extends RendererData {
  allocH: number;
  allocW: number;
  image: ImageResource | null;
  // Content revision and pixel ratio at last rasterization.
  lastContentId: number;
  lastPixelRatio: number;
  // The text raster the surface was last drawn with; a change re-rasterizes the label.
  lastRaster: CanvasTextRaster | null;
  logH: number;
  logW: number;
  surface: CanvasSurface | null;
}

function getGlTextLabelData(data: RendererData): GlTextLabelData {
  return data as GlTextLabelData;
}

function createGlTextLabelData(_state: GlRenderState, _source: NodeAny): RendererData {
  const out = allocateEntity<GlTextLabelData>();
  initializeGlTextLabelData(out);
  return out;
}

// Remove the GPU cache entry while its Image key is still valid, then return the raster allocation to
// the host that created it. A node that never rasterized owns neither resource.
function destroyGlTextLabelData(state: GlRenderState, data: RendererData): void {
  const runtime = getGlRenderStateRuntime(state);
  const textData = getGlTextLabelData(data);
  if (textData.surface === null) return;
  if (textData.image !== null) {
    const entry = runtime.context.textureSourcePremultipliedTextureCache.get(textData.image);
    if (entry !== undefined) {
      state.gl.deleteTexture(entry.texture);
      runtime.context.textureSourcePremultipliedTextureCache.delete(textData.image);
    }
  }
  destroyCanvasHostSurface(textData.surface);
}

export function drawGlTextLabel(state: GlRenderState, renderProxy: RenderProxy2D): void {
  const runtime = getGlRenderStateRuntime(state);
  const source = renderProxy.source as TextLabel;
  const { text, textFormat, width: fieldWidth, height: fieldHeight } = source.data;
  if (text.length === 0) return;
  if (renderProxy.rendererData === null) return;

  const material = renderProxy.material;
  const materialRenderer = resolveGlQuadMaterialRenderer(state, material);
  if (materialRenderer === null) return;

  if (state.canvasHost === null || state.imageHost === null) return;
  const textData = getGlTextLabelData(renderProxy.rendererData);
  let surface = textData.surface ?? _ensureGlTextLabelSurface(state, textData, 1, 1);
  if (surface === null) return;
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
    const w = Math.ceil(maxX);
    const h = Math.ceil(maxY);
    if (w <= 0 || h <= 0) return;

    const pw = Math.ceil(w * pixelRatio);
    const ph = Math.ceil(h * pixelRatio);
    surface = _ensureGlTextLabelSurface(state, textData, pw, ph);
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

    invalidateImageResource(textData.image!);
    textData.logW = w;
    textData.logH = h;
  }

  if (textData.logW <= 0 || textData.logH <= 0) return;

  ensureGlQuadBatchShader(state);

  const texture = bindGlImageResourceTexture(state, textData.image!, null, null, true);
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
    source.data.smoothing,
  );
  const base = startInstance * QUAD_BATCH_INSTANCE_FLOATS;
  const d = runtime.quadBatchWriterInstanceData;
  const t = renderProxy.transform2D;
  writeGlQuadBatchInstance(d, base, t, textData.logW, textData.logH, 0, 0, 1, 1, renderProxy.alpha);
  packGlQuadBatchMaterialInstance(state, renderProxy.materialData, startInstance);
  recordGlQuadBatchColorScaleBias(state, renderProxy.colorMatrix ?? renderProxy.colorScaleBias, startInstance);
  runtime.quadBatchWriterCount++;
}

export function initializeGlTextLabelData(out: EntityConstruction<GlTextLabelData>): void {
  out.allocH = 0;
  out.allocW = 0;
  out.image = null;
  out.lastContentId = -1;
  out.lastPixelRatio = 0;
  out.lastRaster = null;
  out.logH = 0;
  out.logW = 0;
  out.surface = null;
}

export const glTextLabelRenderer: Scene2DRenderer = {
  format: BatchFormat.Quad,
  createData: createGlTextLabelData,
  destroyData: destroyGlTextLabelData,
  submit: drawGlTextLabel,
};

function _ensureGlTextLabelSurface(
  state: GlRenderState,
  data: GlTextLabelData,
  pw: number,
  ph: number,
): CanvasSurface | null {
  if (data.surface !== null && data.allocW === pw && data.allocH === ph) return data.surface;
  if (data.surface !== null) {
    if (data.image !== null) {
      const cache = getGlRenderStateRuntime(state).context.textureSourcePremultipliedTextureCache;
      const entry = cache.get(data.image);
      if (entry !== undefined) {
        state.gl.deleteTexture(entry.texture);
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
