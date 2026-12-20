import type { Path } from '@flighthq/path/contract';

// One solid-color filled region resolved from a Shape's drawing commands: the fill outline as a `Path`
// (curves intact, flattened/tessellated by the renderer) plus its packed color. Produced by
// `getShapeFillRegions` for the GPU shape-fill path; gradient and texture fills use the same packed RGBA
// convention in their color arrays but are not expressed as `ShapeFillRegion` values.
export interface ShapeFillRegion {
  path: Path;
  color: number;
}
