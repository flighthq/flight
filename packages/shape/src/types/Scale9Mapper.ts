import type { Matrix, RectangleLike } from '@flighthq/geometry/contract';

import type { ShapeCommandToken } from './ShapeCommand.ts';

// `grid` is the grid in the commands' own coordinates when the mapper was built from one. Paint
// mapping needs it to find the regions; a mapper without it leaves paint unmapped.
export interface Scale9Mapper {
  mapX(x: number): number;
  mapY(y: number): number;
  readonly grid?: Readonly<RectangleLike>;
}

// Remaps one command's arguments in place through a nine-slice mapper. `argumentIndex` is the command's
// first argument in `out`.
export type Scale9ShapeCommandRemap = (
  out: ShapeCommandToken[],
  argumentIndex: number,
  mapper: Readonly<Scale9Mapper>,
) => void;

// Why paint in a nine-slice command stream would be left unmapped or refused: `complete` when every
// paint command has a registered handler, the split strategy is installed, the mapper names its grid,
// no paint is refused, and no geometry is left unsplit. `refusedPaintKeys` names registered paint the
// definition cannot be drawn for under this mapper, which the mapping leaves out rather than
// approximates: a radial gradient stroke at a line scale mode other than normal, stretched unevenly by
// some region, since its width is resolved by the renderer after mapping. `unsplitGeometryKeys` names
// geometry under mapped paint that the split cannot cut, such as triangles without texture
// coordinates, which is drawn whole under the authored paint.
export interface Scale9ShapePaintExplanation {
  complete: boolean;
  missingGrid: boolean;
  missingSplit: boolean;
  refusedPaintKeys: string[];
  unmappedPaintKeys: string[];
  unsplitGeometryKeys: string[];
}

// Given each stream `mapScale9ShapeCommands` is about to map, with its mapper.
export type Scale9ShapePaintGuard = (source: readonly ShapeCommandToken[], mapper: Readonly<Scale9Mapper>) => void;

// Composes a nine-slice region's transform into one paint command's paint matrix in place.
// `argumentIndex` is the command's first argument; `region` maps the region from the commands' own
// coordinates to the sliced layout.
export type Scale9ShapePaintRemap = (out: ShapeCommandToken[], argumentIndex: number, region: Readonly<Matrix>) => void;

// Rewrites a stream so geometry under a registered paint is split at the grid, each piece carrying
// its region's paint transform. The stream stays in the commands' own coordinates.
export type Scale9ShapePaintSplit = (
  out: ShapeCommandToken[],
  mapper: Readonly<Scale9Mapper>,
  handlers: ReadonlyMap<string, Scale9ShapePaintRemap>,
) => void;
