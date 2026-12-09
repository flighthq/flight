import type { RenderProxy2D, Scene2DRenderer } from '@flighthq/render/contract';
import { getTextureViewSize } from '@flighthq/texture/contract';
import type { TriangleBatch } from '@flighthq/trianglebatch/contract';

import {
  getCanvasRenderStateTextureResolvers,
  resolveCanvasTextureSmoothing,
  setCanvasGlobalAlpha,
  setCanvasImageSmoothing,
} from './canvasRenderState.ts';
import { resolveCanvasTexture } from './canvasTextureResolver.ts';
import { drawCanvasTextureView } from './canvasTextureView.ts';
import { setCanvasTransform } from './canvasTransform.ts';
import type { CanvasRenderState } from './types/CanvasRenderState.ts';

/**
 * Draws a TriangleBatch one triangle at a time on a 2D canvas: the per-triangle fallback for the GPU
 * single-draw renderers, in the same index order so translucent overlap composites identically.
 *
 * Canvas cannot interpolate across a triangle, so each triangle takes the average of its three vertex
 * colors: an untextured triangle fills with that color, and a textured one clips to the triangle and
 * draws the texture view under the affine map from its UV corners, scaled by the average alpha only
 * (canvas cannot tint an image). Each triangle is a separate antialiased fill, so adjacent edges can
 * show hairline seams the GPU renderers do not. Culling tests the same local winding as the GPU draws
 * and the hit test; zero-area and out-of-range triangles are skipped.
 */
export function drawCanvasTriangleBatch(state: CanvasRenderState, renderProxy: RenderProxy2D): void {
  const data = (renderProxy.source as TriangleBatch).data;
  const { colors, culling, indices, positions, uvs, vertexCount } = data;
  const end = data.indexCount - (data.indexCount % 3);
  if (end === 0 || vertexCount === 0) return;
  const texture = data.texture;
  let drawable: CanvasImageSource | null = null;
  let viewWidth = 0;
  let viewHeight = 0;
  if (texture !== null) {
    if (texture.dimension !== '2d') return;
    drawable = resolveCanvasTexture(getCanvasRenderStateTextureResolvers(state), texture);
    if (drawable === null) return;
    getTextureViewSize(_viewSize, texture);
    viewWidth = _viewSize.x;
    viewHeight = _viewSize.y;
    if (viewWidth <= 0 || viewHeight <= 0) return;
  }

  const context = state.context;
  state.applyBlendMode?.(state, renderProxy.blendMode);
  setCanvasGlobalAlpha(state, renderProxy.alpha);
  setCanvasTransform(state, context, renderProxy.transform2D);
  const smoothing = texture === null || resolveCanvasTextureSmoothing(state, texture.sampler.magFilter);
  if (!smoothing) setCanvasImageSmoothing(state, false);

  for (let i = 0; i < end; i += 3) {
    const i0 = indices[i];
    const i1 = indices[i + 1];
    const i2 = indices[i + 2];
    if (i0 >= vertexCount || i1 >= vertexCount || i2 >= vertexCount) continue;
    const x0 = positions[i0 * 2];
    const y0 = positions[i0 * 2 + 1];
    const x1 = positions[i1 * 2];
    const y1 = positions[i1 * 2 + 1];
    const x2 = positions[i2 * 2];
    const y2 = positions[i2 * 2 + 1];
    const area = (x1 - x0) * (y2 - y0) - (x2 - x0) * (y1 - y0);
    if (area === 0 || (culling === 'positive' && area > 0) || (culling === 'negative' && area < 0)) continue;

    let alpha = 1;
    let red = 255;
    let green = 255;
    let blue = 255;
    if (colors !== null) {
      const c0 = colors[i0];
      const c1 = colors[i1];
      const c2 = colors[i2];
      red = (((c0 >>> 24) & 0xff) + ((c1 >>> 24) & 0xff) + ((c2 >>> 24) & 0xff)) / 3;
      green = (((c0 >>> 16) & 0xff) + ((c1 >>> 16) & 0xff) + ((c2 >>> 16) & 0xff)) / 3;
      blue = (((c0 >>> 8) & 0xff) + ((c1 >>> 8) & 0xff) + ((c2 >>> 8) & 0xff)) / 3;
      alpha = ((c0 & 0xff) + (c1 & 0xff) + (c2 & 0xff)) / 765;
    }
    if (alpha <= 0) continue;

    if (drawable === null) {
      context.fillStyle = `rgba(${Math.round(red)},${Math.round(green)},${Math.round(blue)},${alpha})`;
      traceCanvasTriangle(context, x0, y0, x1, y1, x2, y2);
      context.fill();
      continue;
    }
    if (!solveCanvasTriangleTextureMatrix(uvs, i0, i1, i2, viewWidth, viewHeight, x0, y0, x1, y1, x2, y2)) continue;
    context.save();
    traceCanvasTriangle(context, x0, y0, x1, y1, x2, y2);
    context.clip();
    if (alpha < 1) context.globalAlpha *= alpha;
    context.transform(_matrix[0], _matrix[1], _matrix[2], _matrix[3], _matrix[4], _matrix[5]);
    drawCanvasTextureView(context, drawable, texture!, viewWidth, viewHeight);
    context.restore();
  }

  if (!smoothing) setCanvasImageSmoothing(state, true);
}

/** The opt-in TriangleBatch renderer: `registerRenderer(state, TriangleBatchKind, canvasTriangleBatchRenderer)`. */
export const canvasTriangleBatchRenderer: Scene2DRenderer = {
  createData: () => null,
  submit: drawCanvasTriangleBatch,
};

// Writes into _matrix the affine map taking each corner's texture-view pixel (u * width, v * height) to
// the corner, solved from the two edge vectors out of the first corner. False when the UV pixels have
// no area, so the triangle cannot be textured.
function solveCanvasTriangleTextureMatrix(
  uvs: Readonly<Float32Array>,
  i0: number,
  i1: number,
  i2: number,
  width: number,
  height: number,
  x0: number,
  y0: number,
  x1: number,
  y1: number,
  x2: number,
  y2: number,
): boolean {
  const px = uvs[i0 * 3] * width;
  const py = uvs[i0 * 3 + 1] * height;
  const p1x = uvs[i1 * 3] * width - px;
  const p1y = uvs[i1 * 3 + 1] * height - py;
  const p2x = uvs[i2 * 3] * width - px;
  const p2y = uvs[i2 * 3 + 1] * height - py;
  const det = p1x * p2y - p2x * p1y;
  if (det === 0 || !Number.isFinite(det)) return false;
  const q1x = x1 - x0;
  const q1y = y1 - y0;
  const q2x = x2 - x0;
  const q2y = y2 - y0;
  const a = (q1x * p2y - q2x * p1y) / det;
  const c = (q2x * p1x - q1x * p2x) / det;
  const b = (q1y * p2y - q2y * p1y) / det;
  const d = (q2y * p1x - q1y * p2x) / det;
  _matrix[0] = a;
  _matrix[1] = b;
  _matrix[2] = c;
  _matrix[3] = d;
  _matrix[4] = x0 - (a * px + c * py);
  _matrix[5] = y0 - (b * px + d * py);
  return true;
}

function traceCanvasTriangle(
  context: CanvasRenderingContext2D,
  x0: number,
  y0: number,
  x1: number,
  y1: number,
  x2: number,
  y2: number,
): void {
  context.beginPath();
  context.moveTo(x0, y0);
  context.lineTo(x1, y1);
  context.lineTo(x2, y2);
  context.closePath();
}

// Scratch for the per-triangle texture map and the texture view size, single-threaded render loop.
const _matrix = [0, 0, 0, 0, 0, 0];
const _viewSize = { x: 0, y: 0 };
