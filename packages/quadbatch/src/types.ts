import type { Entity } from '@flighthq/entity/contract';
import type { Rectangle } from '@flighthq/geometry/contract';
import type { MaterialData, ShaderAttribute } from '@flighthq/materials/contract';
import type { Node2D, Node2DData, Node2DRuntime } from '@flighthq/scene2d/contract';
import type { Signal } from '@flighthq/signals/contract';
import type { TextureAtlas } from '@flighthq/textureatlas/contract';

export interface QuadBatchData extends Node2DData {
  atlas: TextureAtlas | null;
  // Named per-quad float streams for a CustomShaderMaterial, one record per quad (see ShaderAttribute).
  // Absent or null when no stream is used, so a batch without streams carries no field. The caller sizes
  // each stream to at least `instanceCount` records; swap-remove and compaction move a quad's records
  // with it. Stock renderers ignore the streams.
  attributes?: Record<string, ShaderAttribute> | null;
  ids: Uint16Array;
  instanceCount: number;
  // Per-quad color adjustment, indexed by quad (a ColorScaleBias value, typed through the shared
  // MaterialData alias). Null (or a null/absent element) falls back to the node-level
  // HasColorScaleBias trait, so a whole-batch tint stays one uniform; per-quad values that vary
  // promote the batch to per-instance tints. Null array → no per-quad tints.
  materialData: (MaterialData | null)[] | null;
  transforms: Float32Array;
  transformType: QuadTransformType;
}

export interface QuadBatchRuntime extends Node2DRuntime {
  localBoundsRectangle: Rectangle | null;
  // Per-instance velocity, interleaved as (x, y) in node units per instance: index 2*i is instance i's
  // x velocity, 2*i+1 its y. This is a batch-owned array — NOT an entry in the per-entity VelocityField —
  // because an individual quad instance is not a stable object key the field can index. Whatever drives the
  // instances (physics, tween, manual update) fills this so the velocity pass can emit per-instance motion
  // vectors instead of one coarse velocity over the whole batch. Null when no per-instance velocity is
  // tracked, in which case the velocity writer falls back to the batch's coarse world-bounds velocity.
  instanceVelocities: Float32Array | null;
}

export interface QuadBatch extends Node2D {
  data: QuadBatchData;
}

export const QuadBatchKind = 'QuadBatch';

export interface QuadBatchSignals extends Entity {
  onCleared: Signal<void>;
  onInstanceAppended: Signal<number>;
  onInstanceRemoved: Signal<readonly [index: number, swapSource: number]>;
}

export type QuadTransformType = 'vector2' | 'matrix3x2';

// A QuadBatch expanded into an indexed triangle list (expandQuadBatchTriangles): four vertices and two
// triangles per drawable quad, in quad order, with the corners and texture coordinates the stock quad
// renderers draw and each named per-quad attribute record repeated on its quad's four vertices. It is
// shaped as a render triangle list (no vertex colors, no culling), so a triangle draw takes it directly.
// The arrays are reusable capacity; only `[0, vertexCount)` and `[0, indexCount)` are live.
export interface QuadBatchTriangles extends Entity {
  attributes: Record<string, ShaderAttribute> | null;
  colors: null;
  culling: 'none';
  indexCount: number;
  indices: Uint32Array;
  positions: Float32Array;
  uvs: Float32Array;
  vertexCount: number;
}
