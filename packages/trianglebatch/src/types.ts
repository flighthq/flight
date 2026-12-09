import type { Entity } from '@flighthq/entity/contract';
import type { Rectangle } from '@flighthq/geometry/contract';
import type { ShaderAttribute } from '@flighthq/materials/contract';
import type { Node2D, Node2DData, Node2DRuntime } from '@flighthq/scene2d/contract';
import type { Signal } from '@flighthq/signals/contract';
import type { Texture } from '@flighthq/texture/contract';

// A 2D batch of indexed, optionally textured and vertex-colored triangles drawn in one pass. The layout is
// fixed: `positions` holds one (x, y) pair per vertex, `uvs` one (u, v, w) triple per vertex, `colors` one
// packed 0xRRGGBBAA per vertex (null draws every vertex opaque white, so the texture or white shows
// unmodulated), and `indices` three vertex indices per triangle. Only `[0, vertexCount)` and `[0, indexCount)`
// are live; the arrays may be longer, which is reserved capacity.
//
// `u` and `v` are normalized over the texture view. `w` is reserved room for a perspective-correct
// coordinate: it is stored and carried but every renderer maps textures affinely today, so it has no
// visible effect yet. Without a texture the UVs are ignored and each triangle draws its vertex colors under
// the node's color adjustment.
//
// Sampling (wrap and filtering) belongs to the texture, through its `sampler`, exactly as for a Sprite: the
// batch carries no repeat or smoothing setting of its own, so one texture samples the same way wherever it
// is drawn.
//
// Indices are 32-bit. A batch is meant to be one draw, and 16-bit indices would cap it at 65,536 vertices
// and force callers to split large meshes; both GPU backends index with 32-bit values natively, and the cost
// is two extra bytes per index, small beside the eight bytes of position and eight of UV each vertex carries.
//
// The texture is a plain `Texture` rather than an atlas and frame id. A triangle names its own UVs, so the
// region an atlas would supply is already in the UV data; a caller drawing from an atlas bakes the frame's
// UV window into `uvs` once and points `texture` at the atlas page, which keeps the draw path free of any
// atlas lookup.
export interface TriangleBatchData extends Node2DData {
  // Named per-vertex float streams for a CustomShaderMaterial, one record per vertex (see
  // ShaderAttribute). Absent or null when no stream is used, so a batch without streams carries no
  // field. The caller sizes each stream to at least `vertexCount` records and calls
  // `invalidateTriangleBatch` after writing one. Stock renderers ignore the streams.
  attributes?: Record<string, ShaderAttribute> | null;
  colors: Uint32Array | null;
  // Which triangles the renderers drop by winding (see TriangleBatchCulling).
  culling: TriangleBatchCulling;
  indexCount: number;
  indices: Uint32Array;
  positions: Float32Array;
  texture: Texture | null;
  uvs: Float32Array;
  // Bumped by every Flight mutation of the arrays or counts, and by `invalidateTriangleBatch` after a direct
  // write to them, so renderers and caches can compare instead of re-uploading every frame.
  version: number;
  vertexCount: number;
}

export interface TriangleBatchRuntime extends Node2DRuntime {
  // Local bounds computed from the vertices, and the payload version they were computed at (-1 before
  // the first computation).
  localBoundsRectangle: Rectangle | null;
  localBoundsVersion: number;
}

export interface TriangleBatch extends Node2D {
  data: TriangleBatchData;
}

// Which triangles a batch drops by winding, with the values and sign convention of shape's TriangleCulling:
// the signed area of a triangle's corners in y-down local space is positive when they run clockwise as
// drawn, `positive` drops those, `negative` drops the rest, and `none` keeps both. GPU renderers cull
// natively; canvas tests each triangle.
export type TriangleBatchCulling = 'negative' | 'none' | 'positive';

export const TriangleBatchKind = 'TriangleBatch';

// Why a batch would not draw every index it holds, as plain data (see `explainTriangleBatch`).
export interface TriangleBatchExplanation {
  // Live indices naming no live vertex; a renderer drops each triangle that uses one.
  readonly outOfRangeIndexCount: number;
  // Live indices past the last whole triangle (`indexCount % 3`); they draw nothing.
  readonly partialTriangleIndexCount: number;
  readonly status: TriangleBatchStatus;
  // Whole triangles a renderer draws.
  readonly triangleCount: number;
}

export type TriangleBatchGuard = (
  source: Readonly<TriangleBatch>,
  explanation: Readonly<TriangleBatchExplanation>,
) => void;

export interface TriangleBatchSignals extends Entity {
  onCleared: Signal<void>;
  // Emits the new version after any Flight mutation or `invalidateTriangleBatch`.
  onInvalidated: Signal<number>;
}

export type TriangleBatchStatus = 'complete' | 'out-of-range-indices' | 'partial-triangle';
