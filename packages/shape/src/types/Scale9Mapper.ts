import type { ShapeCommandToken } from './ShapeCommand.ts';

export interface Scale9Mapper {
  mapX(x: number): number;
  mapY(y: number): number;
}

// Remaps one command's arguments in place through a nine-slice mapper. `argumentIndex` is the command's
// first argument in `out`.
export type Scale9ShapeCommandRemap = (
  out: ShapeCommandToken[],
  argumentIndex: number,
  mapper: Readonly<Scale9Mapper>,
) => void;
