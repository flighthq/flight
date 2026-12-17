import type { RectangleLike } from '@flighthq/geometry/contract';

import type { Scale9Mapper, Scale9ShapeCommandRemap, ShapeCommandToken } from './contract.shape-types.ts';

/** Snapshots a local grid and unscaled bounds. Borders shrink together if they cannot fit. */
export function createShapeScale9MapperFromGrid(
  bounds: Readonly<RectangleLike>,
  grid: Readonly<RectangleLike>,
  scaleX: number,
  scaleY: number,
): Scale9Mapper | null {
  const mapX = createAxisMapper(grid.x, grid.width, bounds.width, scaleX);
  const mapY = createAxisMapper(grid.y, grid.height, bounds.height, scaleY);
  return mapX && mapY ? { mapX, mapY } : null;
}

function createAxisMapper(
  start: number,
  span: number,
  extent: number,
  scale: number,
): ((pos: number) => number) | null {
  const size = extent * scale;
  if (
    !Number.isFinite(size) ||
    !Number.isFinite(start) ||
    !Number.isFinite(span) ||
    start < 0 ||
    span <= 0 ||
    start + span > extent ||
    size <= 0
  )
    return null;
  const fixed = extent - span;
  const borderScale = size < fixed ? size / fixed : 1;
  const middle = Math.max(0, size - fixed);
  return (pos: number) => {
    if (pos <= start) return pos * borderScale;
    if (pos >= start + span) return (pos - span) * borderScale + middle;
    return start * borderScale + (middle * (pos - start)) / span;
  };
}

// Rewrites a shape's command stream through a nine-slice mapper, so the corners of a scaled shape keep
// their size while the edges and centre stretch. This is pure command geometry — no renderer, no
// context — which is why it lives beside the commands rather than in the backend that happens to
// rasterize the result: every backend that supports nine-slice needs the same rewrite.
//
// `out` may be `source`, in which case the rewrite is in place.
export function mapScale9ShapeCommands(
  out: ShapeCommandToken[],
  source: readonly ShapeCommandToken[],
  mapper: Scale9Mapper,
): void {
  if (out !== (source as unknown[])) {
    out.length = source.length;
    for (let k = 0; k < source.length; k++) out[k] = source[k];
  }

  let i = 0;
  while (i < out.length) {
    const key = out[i] as string;
    const argCount = out[i + 1] as number;

    switch (key) {
      case 'moveTo':
      case 'lineTo':
        out[i + 2] = mapper.mapX(out[i + 2] as number);
        out[i + 3] = mapper.mapY(out[i + 3] as number);
        break;
      case 'quadraticCurveTo':
        out[i + 2] = mapper.mapX(out[i + 2] as number);
        out[i + 3] = mapper.mapY(out[i + 3] as number);
        out[i + 4] = mapper.mapX(out[i + 4] as number);
        out[i + 5] = mapper.mapY(out[i + 5] as number);
        break;
      case 'cubicCurveTo':
        out[i + 2] = mapper.mapX(out[i + 2] as number);
        out[i + 3] = mapper.mapY(out[i + 3] as number);
        out[i + 4] = mapper.mapX(out[i + 4] as number);
        out[i + 5] = mapper.mapY(out[i + 5] as number);
        out[i + 6] = mapper.mapX(out[i + 6] as number);
        out[i + 7] = mapper.mapY(out[i + 7] as number);
        break;
      case 'drawRectangle': {
        const x = out[i + 2] as number;
        const y = out[i + 3] as number;
        const w = out[i + 4] as number;
        const h = out[i + 5] as number;
        const mx = mapper.mapX(x);
        const my = mapper.mapY(y);
        out[i + 2] = mx;
        out[i + 3] = my;
        out[i + 4] = mapper.mapX(x + w) - mx;
        out[i + 5] = mapper.mapY(y + h) - my;
        break;
      }
      case 'drawEllipse': {
        const centerX = out[i + 2] as number;
        const centerY = out[i + 3] as number;
        const radiusX = out[i + 4] as number;
        const radiusY = out[i + 5] as number;
        const left = mapper.mapX(centerX - radiusX);
        const right = mapper.mapX(centerX + radiusX);
        const top = mapper.mapY(centerY - radiusY);
        const bottom = mapper.mapY(centerY + radiusY);
        out[i + 2] = (left + right) / 2;
        out[i + 3] = (top + bottom) / 2;
        out[i + 4] = Math.abs(right - left) / 2;
        out[i + 5] = Math.abs(bottom - top) / 2;
        break;
      }
      case 'drawRoundedRectangle': {
        const x = out[i + 2] as number;
        const y = out[i + 3] as number;
        const w = out[i + 4] as number;
        const h = out[i + 5] as number;
        const mx = mapper.mapX(x);
        const my = mapper.mapY(y);
        out[i + 2] = mx;
        out[i + 3] = my;
        out[i + 4] = mapper.mapX(x + w) - mx;
        out[i + 5] = mapper.mapY(y + h) - my;
        break;
      }
      case 'drawCircle':
        out[i + 2] = mapper.mapX(out[i + 2] as number);
        out[i + 3] = mapper.mapY(out[i + 3] as number);
        break;
      case 'drawPath': {
        const remappedPathData: number[] = [];
        remapPathData(remappedPathData, out[i + 3] as readonly number[], out[i + 2] as readonly number[], mapper);
        out[i + 3] = remappedPathData;
        break;
      }
      default:
        // A command outside the built-in vocabulary is remapped by whatever its caller registered.
        _scale9ShapeCommands.get(key)?.(out, i + 2, mapper);
    }

    i += argCount + 2;
  }
}

// Registers how `mapScale9ShapeCommands` remaps a command it has no built-in rule for. This is the
// nine-slice seam for opt-in command vocabularies such as the triangle read path, which registers
// through `registerShapeDrawTriangles`; it is contract-only, so applications reach it through such a
// registrar. An unregistered command keeps its arguments unmapped.
export function registerScale9ShapeCommand(key: string, remap: Scale9ShapeCommandRemap): void {
  _scale9ShapeCommands.set(key, remap);
}

export function unregisterScale9ShapeCommand(key: string): void {
  _scale9ShapeCommands.delete(key);
}

function remapPathData(out: number[], source: readonly number[], cmds: readonly number[], mapper: Scale9Mapper): void {
  if (out !== (source as number[])) {
    out.length = source.length;
    for (let k = 0; k < source.length; k++) out[k] = source[k];
  }
  let di = 0;
  for (const pc of cmds) {
    switch (pc) {
      case 1: // MOVE_TO [x, y]
      case 2: // LINE_TO [x, y]
        out[di] = mapper.mapX(out[di]);
        out[di + 1] = mapper.mapY(out[di + 1]);
        di += 2;
        break;
      case 3: // QUADRATIC_CURVE_TO [controlX, controlY, x, y]
        out[di] = mapper.mapX(out[di]);
        out[di + 1] = mapper.mapY(out[di + 1]);
        out[di + 2] = mapper.mapX(out[di + 2]);
        out[di + 3] = mapper.mapY(out[di + 3]);
        di += 4;
        break;
      case 4: // WIDE_MOVE_TO [?, ?, x, y]
      case 5: // WIDE_LINE_TO [?, ?, x, y]
        out[di + 2] = mapper.mapX(out[di + 2]);
        out[di + 3] = mapper.mapY(out[di + 3]);
        di += 4;
        break;
      case 6: // CUBIC_CURVE_TO [controlX1, controlY1, controlX2, controlY2, x, y]
        out[di] = mapper.mapX(out[di]);
        out[di + 1] = mapper.mapY(out[di + 1]);
        out[di + 2] = mapper.mapX(out[di + 2]);
        out[di + 3] = mapper.mapY(out[di + 3]);
        out[di + 4] = mapper.mapX(out[di + 4]);
        out[di + 5] = mapper.mapY(out[di + 5]);
        di += 6;
        break;
      default:
        break;
    }
  }
}

// Nine-slice remapping is backend-neutral geometry policy, so it is process policy like the shape bounds
// registry. It starts empty and only explicit register calls populate it.
const _scale9ShapeCommands = new Map<string, Scale9ShapeCommandRemap>();
