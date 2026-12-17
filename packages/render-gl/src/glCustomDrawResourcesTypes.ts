import type { GlContext } from './types.ts';

// What a caller buffer is read as, combined with `|`. Every caller buffer can also be written with
// writeGlCustomBuffer. Flight's own codes, shared by every backend's custom draw resources.
export const GlCustomBufferUsage = {
  INDEX: 2,
  UNIFORM: 4,
  VERTEX: 1,
} as const;

// The colour channels a caller pipeline writes, combined with `|`.
export const GlCustomColorWrite = {
  ALL: 15,
  ALPHA: 8,
  BLUE: 4,
  GREEN: 2,
  RED: 1,
} as const;

export type GlCustomAddressMode = 'clamp-to-edge' | 'mirror-repeat' | 'repeat';

export type GlCustomBlendFactor =
  | 'constant'
  | 'dst'
  | 'dst-alpha'
  | 'one'
  | 'one-minus-constant'
  | 'one-minus-dst'
  | 'one-minus-dst-alpha'
  | 'one-minus-src'
  | 'one-minus-src-alpha'
  | 'src'
  | 'src-alpha'
  | 'src-alpha-saturated'
  | 'zero';

export type GlCustomBlendOperation = 'add' | 'max' | 'min' | 'reverse-subtract' | 'subtract';

export type GlCustomCompareFunction =
  | 'always'
  | 'equal'
  | 'greater'
  | 'greater-equal'
  | 'less'
  | 'less-equal'
  | 'never'
  | 'not-equal';

export type GlCustomCullMode = 'back' | 'front' | 'none';

export type GlCustomFilterMode = 'linear' | 'nearest';

export type GlCustomFrontFace = 'ccw' | 'cw';

export type GlCustomIndexFormat = 'uint16' | 'uint32';

export type GlCustomPrimitiveTopology = 'line-list' | 'line-strip' | 'point-list' | 'triangle-list' | 'triangle-strip';

export type GlCustomTextureDimension = '2d' | '2d-array' | '3d' | 'cube';

export type GlCustomTextureFormat =
  | 'r8unorm'
  | 'rg8unorm'
  | 'rgba16float'
  | 'rgba32float'
  | 'rgba8unorm'
  | 'rgba8unorm-srgb';

export type GlCustomVertexFormat =
  | 'float16'
  | 'float16x2'
  | 'float16x4'
  | 'float32'
  | 'float32x2'
  | 'float32x3'
  | 'float32x4'
  | 'sint16'
  | 'sint16x2'
  | 'sint16x4'
  | 'sint32'
  | 'sint32x2'
  | 'sint32x3'
  | 'sint32x4'
  | 'sint8'
  | 'sint8x2'
  | 'sint8x4'
  | 'snorm16'
  | 'snorm16x2'
  | 'snorm16x4'
  | 'snorm8'
  | 'snorm8x2'
  | 'snorm8x4'
  | 'uint16'
  | 'uint16x2'
  | 'uint16x4'
  | 'uint32'
  | 'uint32x2'
  | 'uint32x3'
  | 'uint32x4'
  | 'uint8'
  | 'uint8x2'
  | 'uint8x4'
  | 'unorm16'
  | 'unorm16x2'
  | 'unorm16x4'
  | 'unorm8'
  | 'unorm8x2'
  | 'unorm8x4';

export type GlCustomVertexStepMode = 'instance' | 'vertex';

// A caller-owned GL buffer. An index buffer keeps a copy of its contents so every indexed draw can be
// checked against the vertex buffers it reads.
export interface GlCustomBuffer {
  readonly gl: GlContext;
  readonly native: WebGLBuffer;
  readonly shadow: Uint8Array | null;
  readonly size: number;
  readonly usage: number;
}

// A caller-owned GL program linked from GLSL vertex and fragment sources.
export interface GlCustomShaderProgram {
  readonly gl: GlContext;
  readonly native: WebGLProgram;
}

// A caller-owned GL sampler object.
export interface GlCustomSampler {
  readonly gl: GlContext;
  readonly native: WebGLSampler;
}

export interface GlCustomTextureDescriptor {
  // Array layers of a 2D array, depth of a 3D texture, 6 for a cube, 1 for a 2D texture.
  depthOrArrayLayers: number;
  dimension: GlCustomTextureDimension;
  format: GlCustomTextureFormat;
  height: number;
  mipLevelCount: number;
  width: number;
}

// A caller-owned GL texture with immutable storage.
export interface GlCustomTexture {
  readonly descriptor: Readonly<GlCustomTextureDescriptor>;
  readonly gl: GlContext;
  readonly native: WebGLTexture;
}

// A range of mip levels of a caller texture, sampled with the texture's own dimension. WebGL 2 has no
// view objects, so the range is applied to the texture when the view is bound; two views of one
// texture bound at once sample the last bound range.
export interface GlCustomTextureView {
  readonly baseMipLevel: number;
  readonly mipLevelCount: number;
  readonly texture: GlCustomTexture;
}

export interface GlCustomSamplerDescriptor {
  addressModeU: GlCustomAddressMode;
  addressModeV: GlCustomAddressMode;
  addressModeW: GlCustomAddressMode;
  lodBias: number;
  lodMaxClamp: number;
  lodMinClamp: number;
  magFilter: GlCustomFilterMode;
  // 1 samples without anisotropy; larger values need the anisotropic filtering extension.
  maxAnisotropy: number;
  minFilter: GlCustomFilterMode;
  mipmapFilter: GlCustomFilterMode;
}

export interface GlCustomVertexAttribute {
  format: GlCustomVertexFormat;
  offset: number;
  shaderLocation: number;
}

// One vertex buffer slot of a caller pipeline; a stride of 0 reads every vertex or instance from the
// same bytes.
export interface GlCustomVertexBufferLayout {
  attributes: GlCustomVertexAttribute[];
  stepMode: GlCustomVertexStepMode;
  stride: number;
}

export interface GlCustomBlendComponent {
  dstFactor: GlCustomBlendFactor;
  operation: GlCustomBlendOperation;
  srcFactor: GlCustomBlendFactor;
}

export interface GlCustomBlendState {
  alpha: GlCustomBlendComponent;
  color: GlCustomBlendComponent;
}

// The description of one caller pipeline. Uniform blocks and sampler uniforms are named as the GLSL
// declares them and bound to the binding or texture unit the draw supplies.
export interface GlCustomRenderPipelineDescriptor {
  blend: GlCustomBlendState | null;
  // GlCustomColorWrite bits.
  colorWriteMask: number;
  cullMode: GlCustomCullMode;
  depthCompare: GlCustomCompareFunction;
  depthWrite: boolean;
  frontFace: GlCustomFrontFace;
  program: GlCustomShaderProgram;
  textureUnits: [name: string, unit: number][];
  topology: GlCustomPrimitiveTopology;
  uniformBlocks: [name: string, binding: number][];
  vertexBuffers: GlCustomVertexBufferLayout[];
}

// A program with its vertex input layout, resource bind points and fixed-function state, resolved
// against the program when the pipeline was created.
export interface GlCustomRenderPipeline {
  readonly descriptor: Readonly<GlCustomRenderPipelineDescriptor>;
  readonly samplerLocations: readonly (readonly [location: WebGLUniformLocation, unit: number])[];
  readonly uniformBlockIndices: readonly (readonly [index: number, binding: number])[];
}

// What a custom draw's commands bound, so the draw can check each draw call and restore the bindings
// Flight's tracked bracket does not cover when it ends.
export interface GlCustomDrawBindings {
  indexBuffer: { buffer: GlCustomBuffer; format: GlCustomIndexFormat; offset: number } | null;
  pipeline: GlCustomRenderPipeline | null;
  savedArrayBuffer: WebGLBuffer | null | undefined;
  savedTextureBindings: [unit: number, target: number, texture: WebGLTexture | null][];
  touchedBlendConstant: boolean;
  touchedDepthRange: boolean;
  touchedSamplerUnits: number[];
  touchedUniformBindings: number[];
  vertexArray: WebGLVertexArrayObject | null;
  vertexBuffers: ({ buffer: GlCustomBuffer; offset: number } | null)[];
}
