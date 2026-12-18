import type { WgpuBindGroup } from './WgpuBindGroup.ts';
import type { WgpuBindGroupLayout } from './WgpuBindGroupLayout.ts';
import type { WgpuBuffer } from './WgpuBuffer.ts';
import type { WgpuDevice } from './WgpuDevice.ts';
import type { WgpuCustomDrawTarget } from './WgpuRenderPass.ts';
import type {
  WgpuBlendState,
  WgpuCullMode,
  WgpuFrontFace,
  WgpuIndexFormat,
  WgpuPrimitiveTopology,
  WgpuRenderPipeline,
  WgpuStencilState,
  WgpuVertexAttribute,
  WgpuVertexStepMode,
} from './WgpuRenderPipeline.ts';
import type {
  WgpuAddressMode,
  WgpuCompareFunction,
  WgpuFilterMode,
  WgpuMipmapFilterMode,
  WgpuSampler,
} from './WgpuSampler.ts';
import type { WgpuShaderModule } from './WgpuShaderModule.ts';
import type { WgpuTextureFormat } from './WgpuTextureFormat.ts';
import type { WgpuTextureView, WgpuTextureViewDimension } from './WgpuTextureView.ts';

// What a custom buffer is read as, combined with `|`. Every custom buffer can also be written with
// writeWgpuBuffer. Flight's own codes, shared by every backend's custom draw resources.
export const WgpuCustomBufferUsage = {
  INDEX: 2,
  STORAGE: 8,
  UNIFORM: 4,
  VERTEX: 1,
} as const;

// The kind of resource one custom bind group layout entry binds: a uniform or read-only storage buffer
// (its offset given when the group is set when dynamic), a float texture view of one dimension, or a
// sampler.
export type WgpuCustomBindingKind =
  | { readonly kind: 'buffer'; readonly storage: boolean; readonly dynamic: boolean }
  | { readonly kind: 'sampler'; readonly filtering: boolean }
  | { readonly kind: 'texture'; readonly viewDimension: WgpuTextureViewDimension };

export interface WgpuCustomBindGroupLayoutEntry {
  binding: number;
  kind: WgpuCustomBindingKind;
  // WgpuShaderStage bits: VERTEX, FRAGMENT or both.
  visibility: number;
}

export interface WgpuCustomBindGroupLayoutDescriptor {
  entries: WgpuCustomBindGroupLayoutEntry[];
}

// A caller bind group layout: the native layout, the entries it was built from, and the device it
// belongs to. A bind group fits a pipeline slot only when both were built from the same layout object.
export interface WgpuCustomBindGroupLayout {
  readonly device: WgpuDevice;
  readonly entries: readonly Readonly<WgpuCustomBindGroupLayoutEntry>[];
  readonly native: WgpuBindGroupLayout;
}

export type WgpuCustomBindingResource =
  | { readonly kind: 'buffer'; readonly buffer: WgpuBuffer; readonly offset: number; readonly size: number }
  | { readonly kind: 'sampler'; readonly sampler: WgpuSampler }
  | { readonly kind: 'texture-view'; readonly view: WgpuTextureView };

export interface WgpuCustomBindGroupDescriptor {
  entries: [binding: number, resource: WgpuCustomBindingResource][];
  layout: WgpuCustomBindGroupLayout;
}

// A dynamic buffer binding's bounds, checked against the offset given when its group is set.
export interface WgpuCustomDynamicBinding {
  readonly alignment: number;
  readonly bufferSize: number;
  readonly offset: number;
  readonly size: number;
}

// A caller bind group: the native group, the layout it was built for and the bounds of its dynamic
// buffer bindings, in binding order.
export interface WgpuCustomBindGroup {
  readonly device: WgpuDevice;
  readonly dynamicBindings: readonly WgpuCustomDynamicBinding[];
  readonly layout: WgpuCustomBindGroupLayout;
  readonly native: WgpuBindGroup;
}

// One non-indexed draw of a batch; see drawWgpuCustomBatch.
export interface WgpuCustomDrawRange {
  readonly firstInstance: number;
  readonly firstVertex: number;
  readonly instanceCount: number;
  readonly vertexCount: number;
}

// One indexed draw of a batch; see drawWgpuCustomIndexedBatch.
export interface WgpuCustomIndexedDrawRange {
  readonly baseVertex: number;
  readonly firstIndex: number;
  readonly firstInstance: number;
  readonly indexCount: number;
  readonly instanceCount: number;
}

// Which faces a caller stencil test setter configures.
export type WgpuCustomStencilFace = 'back' | 'both' | 'front';

// The color blending a custom render pipeline descriptor starts from: replace, Flight's
// premultiplied-alpha blend, or straight-alpha blend.
export type WgpuCustomBlendPreset = 'premultiplied-alpha' | 'replace' | 'straight-alpha';

// One vertex buffer slot of a custom render pipeline; a stride of 0 reads every vertex or instance from
// the same bytes.
export interface WgpuCustomVertexBufferLayout {
  attributes: WgpuVertexAttribute[];
  stepMode: WgpuVertexStepMode;
  stride: number;
}

// The caller-owned description of one custom render pipeline. Attachment formats, sample count and the
// clip's stencil test come from the custom draw the pipeline is created on.
export interface WgpuCustomRenderPipelineDescriptor {
  bindGroupLayouts: WgpuCustomBindGroupLayout[];
  blend: WgpuBlendState | null;
  colorWriteMask: number;
  cullMode: WgpuCullMode;
  depthCompare: WgpuCompareFunction;
  depthWrite: boolean;
  fragmentEntry: string;
  immediateSize?: number;
  frontFace: WgpuFrontFace;
  module: WgpuShaderModule;
  // The caller's own stencil test, run only on a caller-owned target; null leaves the stencil to the clip
  // the draw sits inside.
  stencil: WgpuStencilState | null;
  topology: WgpuPrimitiveTopology;
  vertexBuffers: WgpuCustomVertexBufferLayout[];
  vertexEntry: string;
}

// What a draw needs from the pipeline it runs: the target shape it was built for, its bind group
// layouts, and per vertex buffer slot the stride, step mode and the end of its last attribute.
export interface WgpuCustomPipelineShape {
  readonly bindGroupLayouts: readonly WgpuCustomBindGroupLayout[];
  readonly callerStencil: boolean;
  readonly clipped: boolean;
  readonly colorFormat: string;
  readonly depthStencilFormat: string;
  readonly immediateSize: number;
  readonly sampleCount: number;
  readonly vertexBuffers: readonly (readonly [stride: number, stepMode: WgpuVertexStepMode, end: number])[];
}

// A caller render pipeline: the native pipeline and the shape a draw is checked against.
export interface WgpuCustomRenderPipeline {
  readonly device: WgpuDevice;
  readonly native: WgpuRenderPipeline;
  readonly shape: WgpuCustomPipelineShape;
}

// Caller-owned attachments a custom draw renders into in a pass of its own, outside Flight's: a color
// view, a depth-stencil view of the same extent and sample count, and, when multisampled, the
// single-sample view the color resolves into. The caller keeps the textures; Flight neither samples,
// composites nor destroys them.
export interface WgpuCustomRenderTarget {
  readonly colorView: WgpuTextureView;
  readonly depthStencilView: WgpuTextureView;
  readonly device: WgpuDevice;
  readonly resolveView: WgpuTextureView | null;
  readonly target: Readonly<WgpuCustomDrawTarget>;
}

// The validated command state of one custom draw: what is bound so far, so each command is checked
// before it reaches Flight's shared pass.
export interface WgpuCustomDrawRecorder {
  bindGroups: Map<number, WgpuCustomBindGroupLayout>;
  readonly device: WgpuDevice;
  // Each bound group with dynamic bindings, by index: what a batch rebinds with each draw's offsets.
  dynamicGroups: Map<number, WgpuCustomBindGroup>;
  indexBuffer: { readonly format: WgpuIndexFormat; readonly available: number } | null;
  readonly maxBindGroups: number;
  readonly maxVertexBuffers: number;
  pipeline: WgpuCustomPipelineShape | null;
  readonly target: Readonly<WgpuCustomDrawTarget>;
  vertexBuffers: Map<number, number>;
}

// The caller-owned description of one sampler: an address mode per axis, the magnification, minification
// and mipmap filters, the maximum anisotropy (1 to 16; above 1 needs every filter linear) and the clamps on
// the mip level sampled. WebGPU has no LOD bias; see explainWgpuSamplerLodBias.
export interface WgpuCustomSamplerDescriptor {
  addressModeU: WgpuAddressMode;
  addressModeV: WgpuAddressMode;
  addressModeW: WgpuAddressMode;
  lodMaxClamp: number;
  lodMinClamp: number;
  magFilter: WgpuFilterMode;
  maxAnisotropy: number;
  minFilter: WgpuFilterMode;
  mipmapFilter: WgpuMipmapFilterMode;
}

// The block compression family a texture format needs and the device feature that enables it: BC (BC1 to
// BC7), ETC2 (ETC2 and EAC) and ASTC.
export type WgpuCustomTextureCompression = 'astc' | 'bc' | 'etc2' | 'none';

// Why createWgpuTexture would refuse a descriptor. `missingCompression` names the family a
// 'missing-compression' status needs and is 'none' otherwise.
export interface WgpuCustomTextureExplanation {
  readonly missingCompression: WgpuCustomTextureCompression;
  readonly status: WgpuCustomTextureStatus;
}

// Whether a texture descriptor can be created on a device, or the first reason it cannot: 'invalid-shape'
// (the layer count does not suit the dimension, a cube is not square, or the dimension is 1D),
// 'invalid-extent' (a side or the layer count is zero or over the device's limit), 'invalid-mip-level-count',
// 'attachment-only-format' (a depth or stencil format, which only createWgpuAttachmentTexture takes),
// 'compressed-dimension' (a block-compressed 3D texture), 'unaligned-compressed-extent' (a side that is not a
// whole number of blocks) or 'missing-compression' (the device lacks the format's family).
export type WgpuCustomTextureStatus =
  | 'attachment-only-format'
  | 'compressed-dimension'
  | 'creatable'
  | 'invalid-extent'
  | 'invalid-mip-level-count'
  | 'invalid-shape'
  | 'missing-compression'
  | 'unaligned-compressed-extent';

// The caller-owned description of one native texture. Plain data: nothing is allocated on a device until
// createWgpuTexture. A cube is 6 square layers and a cube array a multiple of 6; the dimension is checked
// against the layer count and shape when a texture is created. A mipLevelCount of 0 requests the full
// chain down to 1x1 (1x1x1 for a volume), and a null format uses the render state's own format.
export interface WgpuCustomTextureDescriptor {
  depthOrArrayLayers: number;
  dimension: WgpuTextureViewDimension;
  format: WgpuTextureFormat | null;
  height: number;
  mipLevelCount: number;
  width: number;
}
