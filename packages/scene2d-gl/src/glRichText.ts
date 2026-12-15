import { computeRgbaCssString } from '@flighthq/color/contract';
import { allocateEntity } from '@flighthq/entity/contract';
import type { EntityConstruction } from '@flighthq/entity/contract';
import { invalidateImageResource } from '@flighthq/image/contract';
import type { ImageResource } from '@flighthq/image/contract';
import type { NodeAny, RendererData } from '@flighthq/node/contract';
import { bindGlImageResourceTexture, drawGlQuad, useGlProgram } from '@flighthq/render-gl/contract';
import { getGlRenderStateRuntime, resolveGlShader } from '@flighthq/render-gl/contract';
import type { GlRenderState } from '@flighthq/render-gl/contract';
import { createCanvasHostSurface, destroyCanvasHostSurface } from '@flighthq/render/contract';
import type { RenderProxy2D, Scene2DRenderer } from '@flighthq/render/contract';
import { computeRasterPixelRatio } from '@flighthq/scene2d/contract';
import { setCanvasTextRaster } from '@flighthq/surface/contract';
import type { CanvasSurface } from '@flighthq/surface/contract';
import {
  computeRichTextContent,
  computeTextFormatFontKerningString,
  computeTextFormatFontString,
  computeTextFormatLetterSpacingString,
  explainCanvasTextFormatSupport,
  getRichTextContent,
  getRichTextPasswordCharacter,
  getRichTextRuntime,
  getRichTextScrollYOffset,
  getTextLayoutResult,
  resolveCanvasTextFormatRanges,
} from '@flighthq/text/contract';
import type { RichText, RichTextRuntime, TextLabelRuntime } from '@flighthq/text/contract';
import type { TextFormat } from '@flighthq/textformat/contract';
import {
  computeTextBoundsHeight,
  computeTextBoundsOffsetX,
  computeTextBoundsWidth,
  computeTextLayout,
  computeTextLayoutGroupRuns,
} from '@flighthq/textlayout/contract';
import type { TextLayoutGroupRun } from '@flighthq/textlayout/contract';

import { flushGlQuadBatchWriter } from './glQuadBatchWriter.ts';
import type { GlRichTextOverlay } from './glRichTextOverlay.ts';

// The raster surface belongs to the render node rather than the module. Its Image identity is the
// GPU-cache key, so two RichText nodes drawn in one frame cannot overwrite each other's upload.
interface GlRichTextData extends RendererData {
  allocH: number;
  allocW: number;
  image: ImageResource | null;
  surface: CanvasSurface | null;
}

export function createGlRichTextData(_state: GlRenderState, _source: NodeAny): RendererData {
  const out = allocateEntity<GlRichTextData>();
  initializeGlRichTextData(out, _state, _source);
  return out;
}

// Remove the GPU realization while its Image key is still valid, then return the raster allocation to
// the provider that created it. A node that never rasterized owns neither resource.
export function destroyGlRichTextData(state: GlRenderState, data: RendererData): void {
  const richData = data as GlRichTextData;
  const { image, surface } = richData;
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

export function drawGlRichText(state: GlRenderState, renderProxy: RenderProxy2D): void {
  // The editable-input overlay rasterizes onto the offscreen field texture, so it is passed into the
  // rasterization pass — only when the input slot is present. registerGlTextInputOverlay
  // (enableGlTextInput) installs it; a static RichText leaves the slot null and pulls no text-input code.
  const overlay =
    _webglTextInputOverlay !== null && getRichTextRuntime(renderProxy.source as RichText).input !== null
      ? _webglTextInputOverlay
      : undefined;
  drawGlRichTextWithOverlay(state, renderProxy, overlay);
}

export function drawGlRichTextWithOverlay(
  state: GlRenderState,
  renderProxy: RenderProxy2D,
  overlay?: GlRichTextOverlay,
): void {
  flushGlQuadBatchWriter(state);
  const source = renderProxy.source as RichText;
  const data = source.data;
  const richTextRuntime = getRichTextRuntime(source) as RichTextRuntime;
  const content = getRichTextContent(richTextRuntime);
  computeRichTextContent(content, data, getRichTextPasswordCharacter(source) ?? undefined);
  if (content.text.length === 0 && !data.background && !data.border) return;
  if (renderProxy.rendererData === null || state.canvasHost === null || state.imageHost === null) return;
  const richTextData = renderProxy.rendererData as GlRichTextData;
  let surface = richTextData.surface ?? _ensureGlRichTextSurface(state, richTextData, 1, 1);
  if (surface === null) return;

  const result = layoutRichText(source, richTextRuntime, content.text, content.formatRanges, surface.context);
  const fieldW = Math.ceil(computeTextBoundsWidth(data, result));
  const fieldH = Math.ceil(computeTextBoundsHeight(data, result));
  if (fieldW <= 0 || fieldH <= 0) return;

  // The field rasterizes by its own controls, not the renderer's: its scale (the display's, or a fixed
  // one the transform then stretches), its glyph raster, and its sampling below.
  const pixelRatio = computeRasterPixelRatio(data.rasterScaleMode, data.rasterScale, state.pixelRatio);
  const pw = Math.ceil(fieldW * pixelRatio);
  const ph = Math.ceil(fieldH * pixelRatio);
  surface = _ensureGlRichTextSurface(state, richTextData, pw, ph);
  if (surface === null) return;
  setCanvasTextRaster(state.canvasHost, surface, {
    antialiasing: data.antialiasing,
    fractionalPositioning: data.fractionalPositioning,
    hinting: data.hinting,
  });
  const offCtx = surface.context;
  offCtx.setTransform(pixelRatio, 0, 0, pixelRatio, 0, 0);
  offCtx.clearRect(0, 0, fieldW, fieldH);

  if (data.background) {
    offCtx.fillStyle = computeRgbaCssString(data.backgroundColor);
    offCtx.fillRect(0, 0, fieldW, fieldH);
  }

  if (data.border) {
    offCtx.strokeStyle = computeRgbaCssString(data.borderColor);
    offCtx.lineWidth = 1;
    offCtx.strokeRect(0, 0, fieldW, fieldH);
  }

  if (content.text.length > 0) {
    drawRichTextToCanvas(offCtx, source, result, fieldW, fieldH, content.text);
  }
  overlay?.(offCtx, source, result, fieldW, fieldH, content.text);
  if (richTextData.image !== null) invalidateImageResource(richTextData.image);

  const shader = resolveGlShader(state, renderProxy);
  useGlProgram(state, shader);
  if (richTextData.image === null) return;
  // The field's own image is sampled by the field's smoothing, whatever the renderer's default.
  bindGlImageResourceTexture(state, richTextData.image, null, data.smoothing, true);

  shader.bind(state.gl, state, renderProxy);

  // Anchor the field box for autoSize 'right'/'center' so the rendered quad lines up with the local
  // bounds (computeRichTextLocalBoundsRectangle applies the same offset). Zero for 'none'/'left'.
  const offsetX = computeTextBoundsOffsetX(data, result);
  drawGlQuad(state, offsetX, 0, offsetX + fieldW, fieldH, 0, 0, 1, 1);
}

export function initializeGlRichTextData(
  out: EntityConstruction<GlRichTextData>,
  _state: GlRenderState,
  _source: NodeAny,
): void {
  out.allocH = 0;
  out.allocW = 0;
  out.image = null;
  out.surface = null;
}

export function registerGlTextInputOverlay(overlay: GlRichTextOverlay): void {
  _webglTextInputOverlay = overlay;
}

export const glRichTextRenderer: Scene2DRenderer = {
  createData: createGlRichTextData,
  destroyData: destroyGlRichTextData,
  submit: drawGlRichText,
};

function drawRichTextToCanvas(
  context: CanvasRenderingContext2D,
  source: RichText,
  result: ReturnType<typeof getTextLayoutResult>,
  fieldW: number,
  fieldH: number,
  text: string,
): void {
  const data = source.data;
  const firstVisibleLine = data.scrollV - 1;
  const scrollYOffset = firstVisibleLine > 0 ? getRichTextScrollYOffset(result.lineHeights, firstVisibleLine) : 0;
  const scrollXOffset = data.scrollH;

  context.save();
  context.beginPath();
  context.rect(0, 0, fieldW, fieldH);
  context.clip();
  context.textBaseline = 'alphabetic';
  context.textAlign = 'start';

  for (const group of result.groups) {
    if (group.lineIndex < firstVisibleLine) continue;

    context.font = computeTextFormatFontString(group.format);

    context.letterSpacing = computeTextFormatLetterSpacingString(group.format);
    context.fontKerning = computeTextFormatFontKerningString(group.format);
    context.fillStyle = computeRgbaCssString(group.format.color ?? data.textColor);
    const x = group.offsetX - scrollXOffset;
    const y = group.offsetY + group.ascent - scrollYOffset;
    // Each tab-free run draws at its layout x, so text after a tab sits on the layout's tab stop.
    const runCount = computeTextLayoutGroupRuns(_groupRuns, text, group);
    for (let r = 0; r < runCount; r++) {
      const run = _groupRuns[r];
      context.fillText(text.substring(run.start, run.end), x + run.x, y);
    }

    if (group.format.underline || group.format.strikethrough) {
      context.strokeStyle = computeRgbaCssString(group.format.color ?? data.textColor);
      context.lineWidth = Math.max(1, (group.format.size ?? 12) / 16);
      if (group.format.underline) {
        const lineY = y + group.descent;
        context.beginPath();
        context.moveTo(x, lineY);
        context.lineTo(x + group.width, lineY);
        context.stroke();
      }
      // Strikethrough sits ~35% of the ascent above the baseline — through the middle of the glyphs,
      // matching scene2d-canvas's canvasRichText.
      if (group.format.strikethrough) {
        const lineY = y - group.ascent * 0.35;
        context.beginPath();
        context.moveTo(x, lineY);
        context.lineTo(x + group.width, lineY);
        context.stroke();
      }
    }
  }

  context.restore();
}

function layoutRichText(
  source: RichText,
  richTextRuntime: RichTextRuntime,
  text: string,
  formatRanges: Parameters<typeof computeTextLayout>[1]['formatRanges'],
  context: CanvasRenderingContext2D,
): ReturnType<typeof getTextLayoutResult> {
  const data = source.data;
  const measure = (value: string, format: TextFormat): number => {
    context.font = computeTextFormatFontString(format);
    context.letterSpacing = computeTextFormatLetterSpacingString(format);
    context.fontKerning = computeTextFormatFontKerningString(format);
    return context.measureText(value).width;
  };

  const result = getTextLayoutResult(richTextRuntime as TextLabelRuntime);
  computeTextLayout(result, {
    text,
    // Measure what this context draws: see resolveCanvasTextFormatRanges.
    formatRanges: resolveCanvasTextFormatRanges(formatRanges, explainCanvasTextFormatSupport(context)),
    width: data.width,
    height: data.height,
    measure,
    multiline: data.multiline,
    verticalAlign: data.autoSize === 'none' ? data.verticalAlign : 'top',
    wordWrap: data.wordWrap,
    wrappedTrailingWhitespace: data.wrappedTrailingWhitespace,
  });
  return result;
}

// Returns a surface at the requested pixel dimensions, creating or resizing via destroy+recreate as
// needed. The paired image resource stays in sync with the surface lifecycle.
function _ensureGlRichTextSurface(
  state: GlRenderState,
  data: GlRichTextData,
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

let _webglTextInputOverlay: GlRichTextOverlay | null = null;

const _groupRuns: TextLayoutGroupRun[] = [];
