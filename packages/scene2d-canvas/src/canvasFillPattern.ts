import { createMatrix } from '@flighthq/geometry/contract';
import type { Matrix, MatrixLike } from '@flighthq/geometry/contract';
import type { GradientType, InterpolationMethod, SpreadMethod } from '@flighthq/shape/contract';
import { getSurfaceHandle } from '@flighthq/surface/contract';
import type { Texture } from '@flighthq/texture/contract';

import { acquireCanvasTextureResolverSurface } from './canvasTextureResolver.ts';
import { resolveCanvasTextureWindowSource } from './canvasTextureWindowSource.ts';
import type { CanvasTextureResolvers } from './types/CanvasTextureResolver.ts';

// Flash's gradient box is normalized to ±819.2 units.
const GRADIENT_HALF = 819.2;
// One gradient box covers 256 texels, matching the 8-bit authored stop positions.
const GRADIENT_TILE_WIDTH = 256;

export function createBitmapPattern(
  context: CanvasRenderingContext2D,
  texture: Readonly<Texture>,
  resolvers: CanvasTextureResolvers,
  allowSmoothing = true,
): CanvasPattern | null {
  const source = resolveCanvasTextureWindowSource(resolvers, texture);
  if (source === null) return null;
  const smooth = allowSmoothing && !texture.sampler.magFilter.startsWith('nearest');
  setSmoothing(context, smooth);
  return context.createPattern(source, getCanvasPatternRepetition(texture));
}

export function createGradientPattern(
  context: CanvasRenderingContext2D,
  resolvers: CanvasTextureResolvers,
  gradientType: GradientType,
  colors: number[],
  ratios: number[],
  m: Matrix | null,
  spreadMethod: SpreadMethod,
  _interpolationMethod: InterpolationMethod,
  focalPointRatio: number,
): CanvasPattern | CanvasGradient | null {
  const mat = m ?? IDENTITY;

  if (gradientType === 'radial') {
    return createRadialGradient(context, colors, ratios, mat, focalPointRatio);
  }
  return createLinearGradient(context, resolvers, colors, ratios, mat, spreadMethod);
}

// ---------------------------------------------------------------------------
// Private helpers
// ---------------------------------------------------------------------------

const IDENTITY = createMatrix();

function tp(m: MatrixLike, x: number, y: number): [number, number] {
  return [m.a * x + m.c * y + m.tx, m.b * x + m.d * y + m.ty];
}

function addColorStops(gradient: CanvasGradient, colors: number[], ratios: number[]): void {
  for (let i = 0; i < colors.length; i++) {
    const ratio = Math.max(0, Math.min(1, ratios[i] / 0xff));
    gradient.addColorStop(ratio, rgbaString(colors[i]));
  }
}

function createRadialGradient(
  context: CanvasRenderingContext2D,
  colors: number[],
  ratios: number[],
  m: MatrixLike,
  focalPointRatio: number,
): CanvasGradient {
  const clampedFocal = Math.max(-1, Math.min(1, focalPointRatio));

  const [fx, fy] = tp(m, clampedFocal * GRADIENT_HALF, 0);
  const [cx, cy] = tp(m, 0, 0);
  const [ex, ey] = tp(m, GRADIENT_HALF, 0);

  const dx = ex - cx;
  const dy = ey - cy;
  const radius = Math.sqrt(dx * dx + dy * dy);

  const gradient = context.createRadialGradient(fx, fy, 0, cx, cy, radius);
  addColorStops(gradient, colors, ratios);
  return gradient;
}

function createLinearGradient(
  context: CanvasRenderingContext2D,
  resolvers: CanvasTextureResolvers,
  colors: number[],
  ratios: number[],
  m: MatrixLike,
  spreadMethod: SpreadMethod,
): CanvasGradient | CanvasPattern | null {
  const [x1, y1] = tp(m, -GRADIENT_HALF, 0);
  const [x2, y2] = tp(m, GRADIENT_HALF, 0);
  if (spreadMethod === 'pad') {
    const [ex, ey] = getLinearGradientEnd(m, x1, y1, x2, y2);
    const gradient = context.createLinearGradient(x1, y1, ex, ey);
    addColorStops(gradient, colors, ratios);
    return gradient;
  }

  // Author a complete period in gradient space. The pattern covers negative coordinates and the
  // target's crop has no effect on the phase.
  const reflected = spreadMethod === 'reflect';
  const width = reflected ? 2 * GRADIENT_TILE_WIDTH : GRADIENT_TILE_WIDTH;
  const surface = acquireCanvasTextureResolverSurface(resolvers, width, 1);
  if (surface === null) return null;
  const offscreen = getSurfaceHandle(surface) as HTMLCanvasElement;
  const octx = surface.context;

  const tiledGradient = octx.createLinearGradient(0, 0, width, 0);
  if (reflected) {
    for (let i = 0; i < colors.length; i++) {
      const ratio = Math.max(0, Math.min(1, ratios[i] / 0xff)) * 0.5;
      tiledGradient.addColorStop(ratio, rgbaString(colors[i]));
    }
    for (let i = colors.length - 1; i >= 0; i--) {
      const ratio = Math.max(0, Math.min(1, ratios[i] / 0xff)) * 0.5;
      tiledGradient.addColorStop(1 - ratio, rgbaString(colors[i]));
    }
  } else {
    addColorStops(tiledGradient, colors, ratios);
  }

  octx.fillStyle = tiledGradient;
  octx.fillRect(0, 0, width, 1);
  const pattern = context.createPattern(offscreen, 'repeat');
  pattern?.setTransform({
    a: (x2 - x1) / GRADIENT_TILE_WIDTH,
    b: (y2 - y1) / GRADIENT_TILE_WIDTH,
    c: m.c,
    d: m.d,
    e: x1,
    f: y1,
  });
  return pattern;
}

// A canvas linear gradient's bands run perpendicular to its two points, but a skewed matrix's bands run
// along its transformed y axis. Moving the end point onto the normal of that axis, keeping its distance
// along the normal, gives the same colour at every point. A degenerate y axis keeps the end point.
function getLinearGradientEnd(m: MatrixLike, x1: number, y1: number, x2: number, y2: number): [number, number] {
  const length = Math.hypot(m.d, m.c);
  if (length === 0 || !Number.isFinite(length)) return [x2, y2];
  const nx = m.d / length;
  const ny = -m.c / length;
  const along = (x2 - x1) * nx + (y2 - y1) * ny;
  return [x1 + nx * along, y1 + ny * along];
}

function getCanvasPatternRepetition(texture: Readonly<Texture>): 'no-repeat' | 'repeat' | 'repeat-x' | 'repeat-y' {
  const repeatX = texture.sampler.wrapU !== 'clamp-to-edge';
  const repeatY = texture.sampler.wrapV !== 'clamp-to-edge';
  if (repeatX && repeatY) return 'repeat';
  if (repeatX) return 'repeat-x';
  if (repeatY) return 'repeat-y';
  return 'no-repeat';
}

function setSmoothing(context: CanvasRenderingContext2D, smooth: boolean): void {
  if (context.imageSmoothingEnabled !== smooth) {
    context.imageSmoothingEnabled = smooth;
  }
}

function rgbaString(color: number): string {
  const r = (color >>> 24) & 0xff;
  const g = (color >>> 16) & 0xff;
  const b = (color >>> 8) & 0xff;
  const a = (color & 0xff) / 0xff;
  return `rgba(${r},${g},${b},${a})`;
}
