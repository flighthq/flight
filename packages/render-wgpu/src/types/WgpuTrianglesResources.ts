import type { WgpuBindGroup } from './WgpuBindGroup.ts';
import type { WgpuBindGroupLayout } from './WgpuBindGroupLayout.ts';
import type { WgpuBuffer } from './WgpuBuffer.ts';
import type { WgpuPipelineLayout } from './WgpuPipelineLayout.ts';
import type { WgpuRenderPipeline } from './WgpuRenderPipeline.ts';
import type { WgpuShaderModule } from './WgpuShaderModule.ts';
import type { WgpuTexture } from './WgpuTexture.ts';

// One triangle list's GPU buffers, owned by the caller (a renderer keeps one set per node) because a
// WebGPU queue write lands before the pass executes, so two lists drawn in one pass cannot share a
// stream. Each buffer is null until the first draw that needs it and grows by replacement; the
// superseded buffer is retired rather than destroyed, since an in-flight submit may still read it.
export interface WgpuTrianglesBuffers {
  colorBuffer: WgpuBuffer | null;
  colorCapacity: number;
  indexBuffer: WgpuBuffer | null;
  indexCapacity: number;
  positionBuffer: WgpuBuffer | null;
  positionCapacity: number;
  uniformBindGroup: WgpuBindGroup | null;
  uniformBuffer: WgpuBuffer | null;
  uvBuffer: WgpuBuffer | null;
  uvCapacity: number;
}

// The indexed-triangle shader, layouts and pipelines for one device, created by the first
// drawWgpuTriangles. Pipelines are keyed by color format, node blend mode and cull face, all baked
// pipeline state. `whiteBindGroup` binds a 1x1 white texture for a list drawn without a texture, and
// `compactedIndices` is the scratch stream for index data naming vertices past the vertex count.
export interface WgpuTrianglesResources {
  compactedIndices: Uint32Array;
  module: WgpuShaderModule;
  pipelineLayout: WgpuPipelineLayout;
  pipelines: Map<string, WgpuRenderPipeline>;
  uniformBindGroupLayout: WgpuBindGroupLayout;
  whiteBindGroup: WgpuBindGroup;
  whiteTexture: WgpuTexture;
}
