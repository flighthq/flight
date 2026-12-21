import type { MatrixLike } from '@flighthq/geometry/contract';
import { formatSvgNumber, formatSvgPathData } from '@flighthq/path-formats/contract';
import { createPath, PathCommand } from '@flighthq/path/contract';
import type { Path } from '@flighthq/path/contract';
import {
  appendShapeGeometryCommand,
  normalizeShapeStrokeWidth,
  writeShapeGeometryCommandEnd,
} from '@flighthq/shape/contract';
import type { Shape, ShapeCommandToken } from '@flighthq/shape/contract';

import type { ShapeSvgExplanation, ShapeSvgFormatOptions } from './types.ts';

/**
 * The commands of shape that formatShapeSvg leaves out, because SVG markup cannot carry them without
 * embedding image data: texture fills and strokes, and drawTriangles. Each name is listed once, in
 * order of first use; an empty list means the markup draws the whole shape.
 */
export function explainShapeSvg(shape: Readonly<Shape>): ShapeSvgExplanation {
  const unsupported: string[] = [];
  const commands = shape.data.commands;
  let i = 0;
  while (i < commands.length) {
    const name = commands[i] as string;
    if (UNSUPPORTED_COMMANDS.includes(name) && !unsupported.includes(name)) unsupported.push(name);
    i += 2 + (commands[i + 1] as number);
  }
  return { unsupported };
}

/**
 * Formats a whole shape as standalone SVG markup: one `<path>` per fill span and per stroke span in
 * the order they complete, with solid and gradient paints. Colours are packed 0xRRGGBBAA, written as
 * a `#rrggbb` colour plus an opacity when alpha is below 0xff. Gradients become userSpaceOnUse
 * definitions over the same ±819.2 gradient box the renderers use, transformed by the command's
 * matrix, with its spread and interpolation methods. The root's viewBox (and width and height)
 * encloses every path point and control point, padded by half the widest stroke.
 *
 * Texture fills and strokes and drawTriangles are left out; explainShapeSvg names them.
 */
export function formatShapeSvg(shape: Readonly<Shape>, options?: Readonly<ShapeSvgFormatOptions>): string {
  const writer: SvgWriter = {
    bounds: { maxX: -Infinity, maxY: -Infinity, minX: Infinity, minY: Infinity },
    defs: [],
    elements: [],
    gradientCount: 0,
    idPrefix: options?.idPrefix ?? 'shape-gradient-',
    precision: options?.precision,
    strokePadding: 0,
  };
  const commands = shape.data.commands;
  let fill: SvgSpan | null = null;
  let stroke: SvgSpan | null = null;
  let penX = 0;
  let penY = 0;

  let i = 0;
  while (i < commands.length) {
    const name = commands[i] as string;
    const a = i + 2;
    i = a + (commands[i + 1] as number);
    switch (name) {
      case 'beginFill':
        flushSpan(writer, fill);
        fill = createSpan(writeSolidPaint(commands[a] as number, 'fill'));
        break;
      case 'beginGradientFill':
        flushSpan(writer, fill);
        fill = createSpan(writeGradientPaint(writer, commands, a, 'fill'));
        break;
      case 'beginTextureFill':
      case 'endFill':
        flushSpan(writer, fill);
        fill = null;
        break;
      case 'lineStyle':
        flushSpan(writer, stroke);
        stroke = createSpan(
          writeSolidPaint(commands[a + 1] as number, 'stroke') + writeStrokeAttributes(writer, commands, a, a + 2),
        );
        break;
      case 'lineGradientStyle':
        flushSpan(writer, stroke);
        stroke = createSpan(
          writeGradientPaint(writer, commands, a + 1, 'stroke') + writeStrokeAttributes(writer, commands, a, a + 8),
        );
        break;
      case 'lineTextureStyle':
      case 'endStroke':
        flushSpan(writer, stroke);
        stroke = null;
        break;
      default:
        if (fill !== null) {
          // SVG path data starts with a move; a fill span opened by a line or curve starts from the pen.
          if (fill.path.commands.length === 0 && PEN_RELATIVE_COMMANDS.includes(name)) {
            fill.path.commands.push(PathCommand.MOVE_TO);
            fill.path.data.push(penX, penY);
          }
          appendShapeGeometryCommand(fill.path, name, commands, a);
        }
        if (stroke !== null && isGeometryCommand(name)) {
          // A stroke span whose first geometry is not a moveTo starts from the current pen, as on Canvas.
          if (stroke.path.commands.length === 0 && name !== 'moveTo') {
            stroke.path.commands.push(PathCommand.MOVE_TO);
            stroke.path.data.push(penX, penY);
          }
          appendShapeGeometryCommand(stroke.path, name, commands, a);
        }
        if (writeShapeGeometryCommandEnd(penEnd, penX, penY, name, commands, a)) {
          penX = penEnd.x;
          penY = penEnd.y;
        }
        break;
    }
  }
  flushSpan(writer, fill);
  flushSpan(writer, stroke);

  const b = writer.bounds;
  const pad = writer.strokePadding;
  const empty = b.minX > b.maxX;
  const x = empty ? 0 : b.minX - pad;
  const y = empty ? 0 : b.minY - pad;
  const width = empty ? 0 : b.maxX - b.minX + 2 * pad;
  const height = empty ? 0 : b.maxY - b.minY + 2 * pad;
  const p = writer.precision;
  let out =
    `<svg xmlns="http://www.w3.org/2000/svg" viewBox="${formatSvgNumber(x, p)} ${formatSvgNumber(y, p)} ` +
    `${formatSvgNumber(width, p)} ${formatSvgNumber(height, p)}" width="${formatSvgNumber(width, p)}" ` +
    `height="${formatSvgNumber(height, p)}">`;
  if (writer.defs.length > 0) out += `<defs>${writer.defs.join('')}</defs>`;
  return out + writer.elements.join('') + '</svg>';
}

function createSpan(paint: string): SvgSpan {
  return { paint, path: createPath('nonZero') };
}

function flushSpan(writer: SvgWriter, span: Readonly<SvgSpan> | null): void {
  if (span === null || span.path.commands.length === 0) return;
  const path = span.path;
  const data = path.data;
  const bounds = writer.bounds;
  for (let j = 0; j + 1 < data.length; j += 2) {
    bounds.minX = Math.min(bounds.minX, data[j]);
    bounds.maxX = Math.max(bounds.maxX, data[j]);
    bounds.minY = Math.min(bounds.minY, data[j + 1]);
    bounds.maxY = Math.max(bounds.maxY, data[j + 1]);
  }
  const d = formatSvgPathData(path, { precision: writer.precision });
  const rule = path.winding === 'evenOdd' ? ' fill-rule="evenodd"' : '';
  writer.elements.push(`<path d="${d}"${span.paint}${rule}/>`);
}

function formatColor(color: number): string {
  return '#' + ((color >>> 8) & 0xffffff).toString(16).padStart(6, '0');
}

function formatMatrix(m: Readonly<MatrixLike>, precision: number | undefined): string {
  const values = [m.a, m.b, m.c, m.d, m.tx, m.ty].map((value) => formatSvgNumber(value, precision));
  return `matrix(${values.join(' ')})`;
}

// Alpha as an opacity, to four decimals: one byte step is about 0.0039, so four keep every step distinct.
function formatOpacity(color: number): string {
  return formatSvgNumber((color & 0xff) / 0xff, 4);
}

function isGeometryCommand(name: string): boolean {
  return GEOMETRY_COMMANDS.includes(name);
}

// Writes a gradient definition from the command arguments starting at its gradient type, and returns
// the attribute that paints with it.
function writeGradientPaint(
  writer: SvgWriter,
  commands: readonly ShapeCommandToken[],
  a: number,
  attribute: 'fill' | 'stroke',
): string {
  const type = commands[a] as string;
  const colors = commands[a + 1] as readonly number[];
  const ratios = commands[a + 2] as readonly number[];
  const matrix = commands[a + 3] as Readonly<MatrixLike> | null;
  const spread = commands[a + 4] as string;
  const interpolation = commands[a + 5] as string;
  const focal = Math.max(-1, Math.min(1, commands[a + 6] as number));
  const p = writer.precision;
  const id = `${writer.idPrefix}${writer.gradientCount++}`;
  let element =
    type === 'radial'
      ? `<radialGradient id="${id}" gradientUnits="userSpaceOnUse" cx="0" cy="0" r="${GRADIENT_HALF}" fx="${formatSvgNumber(focal * GRADIENT_HALF, p)}" fy="0"`
      : `<linearGradient id="${id}" gradientUnits="userSpaceOnUse" x1="${-GRADIENT_HALF}" y1="0" x2="${GRADIENT_HALF}" y2="0"`;
  if (matrix !== null) element += ` gradientTransform="${formatMatrix(matrix, p)}"`;
  if (spread === 'reflect' || spread === 'repeat') element += ` spreadMethod="${spread}"`;
  if (interpolation === 'linearRGB') element += ' color-interpolation="linearRGB"';
  element += '>';
  for (let j = 0; j < colors.length; j++) {
    const offset = Math.max(0, Math.min(1, (ratios[j] ?? 0) / 0xff));
    const color = colors[j];
    element += `<stop offset="${formatSvgNumber(offset, p)}" stop-color="${formatColor(color)}"`;
    if ((color & 0xff) !== 0xff) element += ` stop-opacity="${formatOpacity(color)}"`;
    element += '/>';
  }
  element += type === 'radial' ? '</radialGradient>' : '</linearGradient>';
  writer.defs.push(element);
  return ` ${attribute}="url(#${id})"` + (attribute === 'stroke' ? ' fill="none"' : '');
}

function writeSolidPaint(color: number, attribute: 'fill' | 'stroke'): string {
  let out = ` ${attribute}="${formatColor(color)}"`;
  if ((color & 0xff) !== 0xff) out += ` ${attribute}-opacity="${formatOpacity(color)}"`;
  return attribute === 'stroke' ? out + ' fill="none"' : out;
}

// Stroke width from the thickness at `thickness`, and the line options (pixel hinting, scale mode,
// caps, joints, miter limit) from `options` on.
function writeStrokeAttributes(
  writer: SvgWriter,
  commands: readonly ShapeCommandToken[],
  thickness: number,
  options: number,
): string {
  const width = normalizeShapeStrokeWidth(commands[thickness] as number);
  writer.strokePadding = Math.max(writer.strokePadding, width / 2);
  const scaleMode = commands[options + 1] as string;
  const caps = commands[options + 2] as string;
  const joints = commands[options + 3] as string;
  const miterLimit = commands[options + 4] as number;
  let out = ` stroke-width="${formatSvgNumber(width, writer.precision)}"`;
  out += ` stroke-linecap="${caps === 'none' ? 'butt' : caps}" stroke-linejoin="${joints}"`;
  if (joints === 'miter') out += ` stroke-miterlimit="${formatSvgNumber(miterLimit, writer.precision)}"`;
  if (scaleMode === 'none') out += ' vector-effect="non-scaling-stroke"';
  return out;
}

interface SvgSpan {
  readonly paint: string;
  readonly path: Path;
}

interface SvgWriter {
  readonly bounds: { maxX: number; maxY: number; minX: number; minY: number };
  readonly defs: string[];
  readonly elements: string[];
  gradientCount: number;
  readonly idPrefix: string;
  readonly precision: number | undefined;
  strokePadding: number;
}

const GEOMETRY_COMMANDS: readonly string[] = [
  'cubicCurveTo',
  'drawCircle',
  'drawEllipse',
  'drawPath',
  'drawRectangle',
  'drawRoundedRectangle',
  'lineTo',
  'moveTo',
  'quadraticCurveTo',
];

// The gradient box the renderers map a gradient matrix onto, ±819.2 units each way.
const GRADIENT_HALF = 819.2;

const PEN_RELATIVE_COMMANDS: readonly string[] = ['cubicCurveTo', 'lineTo', 'quadraticCurveTo'];

const UNSUPPORTED_COMMANDS: readonly string[] = ['beginTextureFill', 'drawTriangles', 'lineTextureStyle'];

const penEnd = { x: 0, y: 0 };
