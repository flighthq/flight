import type { WgpuBindGroup, WgpuBuffer } from '@flighthq/render-wgpu/contract';

// A custom-shaded batch's per-node GPU buffers, by role ('position', 'uv', 'color', 'index',
// 'stream:<name>', 'uniform:flight', 'uniform:custom'), each with its byte capacity, plus the uniform bind
// group naming the two uniform buffers. Allocated by the first draw and grown as needed.
export interface WgpuCustomShaderBatchBuffers {
  buffers: Map<string, { buffer: WgpuBuffer; capacity: number }>;
  customUniformBytes: number;
  uniformBindGroup: WgpuBindGroup | null;
}

// Why a CustomShaderMaterial batch would or would not draw (explainWgpuCustomShaderBatch).
export interface WgpuCustomShaderBatchExplanation {
  status: WgpuCustomShaderBatchStatus;
}

// 'ready' draws. Every other status draws nothing: no shader key, no batch source registered for the
// key, a stream this pipeline cannot carry (more than 5, a name that is not a WGSL identifier, components
// outside 1-4, or too few values for the elements), a uniform with more than four values or a name that
// is not a WGSL identifier, or more than 2 named textures or one not named as a WGSL identifier.
export type WgpuCustomShaderBatchStatus =
  | 'empty-key'
  | 'invalid-attribute'
  | 'invalid-texture'
  | 'invalid-uniform'
  | 'missing-source'
  | 'ready'
  | 'too-many-attributes'
  | 'too-many-textures';
