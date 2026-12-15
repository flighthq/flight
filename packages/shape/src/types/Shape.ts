import type { Node2D, Node2DData, Node2DRuntime, RasterScaleMode } from '@flighthq/scene2d/contract';

import type { ShapeCommandToken } from './ShapeCommand.ts';

// A shape's retained command stream, and the scale a raster shape renderer rasterizes it at. Under
// rasterScaleMode 'display' the shape rasterizes at the display's pixel ratio and again when that changes;
// under 'fixed' it rasterizes once at rasterScale device pixels per unit and the node transform stretches it.
export interface ShapeData extends Node2DData {
  commands: ShapeCommandToken[];
  rasterScale: number;
  rasterScaleMode: RasterScaleMode;
}

export interface ShapeRuntime extends Node2DRuntime {
  shapeBoundsCommandRegistryRevision: number;
}

export interface Shape extends Node2D {
  data: ShapeData;
}

export const ShapeKind = 'Shape';
