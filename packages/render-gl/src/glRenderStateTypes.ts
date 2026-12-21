import type { ColorScaleBias } from '@flighthq/adjustments/contract';
import type { Kind } from '@flighthq/entity/contract';
import type { BlendMode, Material, TintMaterialData } from '@flighthq/materials/contract';
import type { GlCompressedTextureDecoder } from '@flighthq/render-gl/compressed-texture-decoder-contract';
import type {
  RenderProxy2D,
  RenderRegistries,
  RenderState,
  RenderStateRuntime,
  ShapeRasterizer,
} from '@flighthq/render/contract';
import type { SamplerLike } from '@flighthq/texture/contract';

import type { GlCompressedTextureUploader } from './glCompressedTextureUploaderTypes.ts';
import type { GlContextRuntime } from './glContextRuntimeTypes.ts';
import type { GlContextState } from './glContextStateTypes.ts';
import type { GlCubeRenderTarget } from './glCubeRenderTargetTypes.ts';
import type { GlCustomBatchShaderSource } from './glCustomBatchShaderSourceTypes.ts';
import type { GlCustomMaterialShaderSource } from './glCustomMaterialShaderSourceTypes.ts';
import type { GlMeshMaterialRenderer } from './glMeshMaterialRendererTypes.ts';
import type { GlModifierSnippet } from './glModifierSnippetTypes.ts';
import type {
  GlBitmapShader,
  GlEffectRegistration,
  GlScene3DPass,
  GlShaderLocations,
  GlShapeMesh,
  GlVelocityWriter,
} from './glOwnerTypes.ts';
import type { GlPbrExtensionRegistration } from './glPbrExtensionRegistrationTypes.ts';
import type { GlQuadMaterialRenderer } from './glQuadMaterialRendererTypes.ts';
import type { GlRenderPass } from './glRenderPassTypes.ts';
import type { GlRenderTarget, GlTextureRenderTarget } from './glRenderTargetTypes.ts';
import type { GlRenderTextureGuard } from './glRenderTextureTypes.ts';
import type { GlTextureResolver } from './glTextureResolverTypes.ts';
import type { GlContext } from './types.ts';

export interface GlRenderState extends RenderState {
  applyBlendMode: ((state: GlRenderState, blendMode: BlendMode | null) => void) | null;
  readonly contextState: GlContextState;
  readonly gl: GlContext;
  readonly registries: Readonly<GlRenderRegistries>;
}

// Pure registration policy owned by one WebGL render pipeline. Tables are persistent: a derived
// pipeline may initially share them, while either aggregate can later replace a member independently.
export interface GlRenderRegistries extends RenderRegistries {
  blendRealizations: ReadonlyMap<Kind, GlBlendRealization>;
  colorAdjustmentFeature?: GlColorAdjustmentMaterialFeature | null;
  // Optional diagnostic policy stays separate from the rendering feature: binding this callback
  // reports an unwired feature but never enables color-adjustment rendering behavior.
  colorAdjustmentFeatureGuard?: GlColorAdjustmentMaterialFeatureGuard | null;
  // Optional compressed-container policy. Both slots are empty until explicitly registered so
  // ordinary bitmap bundles retain neither the format table nor a fallback decoder.
  compressedTextureDecoder: GlCompressedTextureDecoder | null;
  compressedTextureUpload: GlCompressedTextureUploader | null;
  // Batch-pipeline hook source by shader key, set by registerGlCustomBatchShader. Absent until the
  // first registration, so a state that never draws a custom-shaded batch carries nothing.
  customBatchShaders?: ReadonlyMap<Kind, GlCustomBatchShaderSource> | null;
  // Optional diagnostic hook for a custom-shaded batch that draws nothing, bound by
  // enableGlCustomShaderBatchGuards; the draw path only calls it.
  customBatchShaderGuard?: ((shaderKey: string, status: string) => void) | null;
  customEffectShaders: ReadonlyMap<Kind, string>;
  customMaterialShaders: ReadonlyMap<Kind, GlCustomMaterialShaderSource>;
  materialRenderers: ReadonlyMap<Kind, GlMeshMaterialRenderer | GlQuadMaterialRenderer>;
  modifierSnippets: ReadonlyMap<Kind, GlModifierSnippet>;
  pbrExtensions: ReadonlyMap<Kind, GlPbrExtensionRegistration>;
  effects: ReadonlyMap<Kind, GlEffectRegistration>;
  passes: readonly GlScene3DPass[] | null;
  shapeRasterizer: ShapeRasterizer | null;
  textureResolvers: ReadonlyMap<Kind, GlTextureResolver>;
  velocityWriters: ReadonlyMap<Kind, GlVelocityWriter>;
}

// A WebGL fixed-function realization of a blend-mode intent, registered per render state against a
// BlendMode string. `src`/`dst` are the premultiplied-alpha blendFunc factors and `equation` is the
// blend equation (defaulting to additive FUNC_ADD when omitted). The factor/equation members are
// WebGL constant names resolved against the live context, keeping the descriptor plain data.
export interface GlBlendRealization {
  readonly src: GlBlendFactor;
  readonly dst: GlBlendFactor;
  readonly equation?: GlBlendEquation;
}

// Numeric WebGL state resolved from a semantic blend mode. Null in the runtime is reserved for an
// invalid shadow; normal blending is a real signature and can never collide with invalidation.
export interface GlBlendSignature {
  readonly dst: number;
  readonly equation: number;
  readonly src: number;
}

// The physically bound program and the bitmap locations that are valid for it. Programs such as
// fullscreen, clip, and mesh shaders carry null locations. This binding fact is deliberately not an
// ownership record: merely binding a caller-provided program never makes render-gl responsible for it.
export interface GlBoundShader {
  readonly locations: GlShaderLocations | null;
  readonly program: WebGLProgram;
}

// A GL blendFunc factor. The set covers the source and destination color and alpha factors, so a
// registered blend mode can multiply the destination by the source's alpha ('ZERO', 'SRC_ALPHA') or
// erase it ('ZERO', 'ONE_MINUS_SRC_ALPHA').
export type GlBlendFactor =
  | 'DST_ALPHA'
  | 'DST_COLOR'
  | 'ONE'
  | 'ONE_MINUS_DST_ALPHA'
  | 'ONE_MINUS_DST_COLOR'
  | 'ONE_MINUS_SRC_ALPHA'
  | 'ONE_MINUS_SRC_COLOR'
  | 'SRC_ALPHA'
  | 'SRC_COLOR'
  | 'ZERO';

export type GlBlendEquation = 'FUNC_ADD' | 'FUNC_REVERSE_SUBTRACT' | 'MAX' | 'MIN';

// The opt-in inline color-adjustment fold for the WebGL sprite/quad batch. Registered as persistent
// per-state policy by registerGlColorAdjustmentMaterialFeature; absent on a state that never opted in,
// so the base batch — which only ever reaches this through the optional registry slot — carries none of the fold's shader code
// and tree-shakes it out. `record` folds one instance's color adjustment into the active batch's
// promote-not-split state machine; `flush` uploads that state, selects the color-adjustment program,
// and binds it, returning true when it drew a folded batch (false when the batch had no adjustment, so
// the caller runs the lean material path). This is the generic capability seam — color adjustment is
// its first consumer; later pointwise adjustments (brightness/hue/…) realize through the same fold.
// `drawShapeMeshes` is the shape substrate's hook: the GPU-tessellated solid-fill path reaches it only
// through this optional registration when a node carries a color adjustment, so the base flat-color mesh shader
// stays free of any tint branch and the tinted mesh program tree-shakes out with the rest of the fold.
export interface GlColorAdjustmentMaterialFeature {
  // The one backend-authored pointwise color-remap implementation. Material-family compilers splice
  // this function into a promoted shader variant only when resolved adjustment data is present.
  // Keeping the source on the registered feature (rather than importing it from the base compiler)
  // preserves compile-time shake-out for applications that never register color adjustment.
  readonly fragmentShaderChunk: string;
  readonly matrixFragmentShaderChunk: string;
  drawShapeMeshes(state: GlRenderState, renderProxy: RenderProxy2D, meshes: readonly GlShapeMesh[]): void;
  // The render-cache composite's hook: an adjusted node composites its baked target through here, so
  // the plain composite stays a lean textured quad and the adjusted draw shakes out with the fold.
  drawTextureRenderTargetResult(
    state: GlRenderState,
    renderProxy: RenderProxy2D,
    target: Readonly<GlTextureRenderTarget>,
  ): void;
  flush(state: GlRenderState, count: number): boolean;
  record(
    runtime: GlRenderStateRuntime,
    colorScaleBias: ColorScaleBias | TintMaterialData | Readonly<Float32Array> | null | undefined,
    instanceIndex: number,
  ): void;
}

export type GlColorAdjustmentMaterialFeatureGuard = (
  state: GlRenderState,
  colorScaleBias: Readonly<ColorScaleBias | TintMaterialData | Float32Array>,
) => void;

// Package-private GPU state for a GlRenderState entity. Lives in the runtime tier (not on the
// entity) so the public GlRenderState surface stays minimal; the render path resolves it each
// frame via getGlRenderStateRuntime. Defined in the render-gl contract owner lane so
// out-of-package custom renderers can reach the same state without the aggregate Types package.
export interface GlRenderStateRuntime extends RenderStateRuntime {
  context: GlContextRuntime;
  registries: GlRenderRegistries;
  modifierSnippetRevision: number;
  pbrExtensionRevision: number;
  teardowns: ((state: GlRenderState) => void)[];
  // GlRenderOptions.commitCanvasBeforeUpload, read by every canvas upload this state makes.
  commitCanvasBeforeUpload: boolean;
  // Opt-in dev guard: called where a draw path is about to TRUST a cached binding slot and skip the
  // rebind. Null in production, so the check costs nothing and the message lives in the guard module.
  bindingCacheGuard: ((state: GlRenderState, expectedProgram: WebGLProgram) => void) | null;
  // Optional owner-installed seam that drains queued draws before render-gl hands the context to a
  // foreign renderer. scene2d-gl installs its quad-batch writer flush lazily when a batch is first prepared;
  // render-gl reaches it only through this contract slot and therefore does not depend on scene2d-gl.
  flushPendingDraws?: ((state: GlRenderState) => void) | null;

  defaultBitmapShader: GlBitmapShader | null;
  particleInstanceData?: Float32Array;
  // Per-material-kind bitmap shader for the immediate (display-object) path. resolveGlShader
  // looks a node's shader up here by its material kind — the render path has no color-adjustment (or
  // any material-specific) knowledge; the material's shader and its registration own that.
  materialBitmapShaderMap?: Map<Kind, GlBitmapShader>;
  // Optional per-node shader-binding resolver. Installed by setGlShader; absent (and tree-shaken
  // with the binding map) until a custom shader is bound to a node.
  webglShaderBindingResolver?: (renderProxy: RenderProxy2D) => GlBitmapShader | undefined;
  quadBatchWriterBlendMode: BlendMode | null;
  // The active quad-batch writer material (flush key, compared by reference) and its resolved
  // renderer + per-instance float stride.
  quadBatchWriterMaterial: Material | null;
  quadBatchWriterMaterialRenderer: GlQuadMaterialRenderer | null;
  quadBatchWriterMaterialFloats: number;
  quadBatchWriterMaterialData: Float32Array;
  quadBatchWriterCount: number;
  quadBatchWriterInstanceData: Float32Array;
  // Resolved backend handle plus the sampling/alpha metadata needed to restore its binding when the
  // deferred batch flushes. High-level Texture resolution stays in texture-using callers.
  quadBatchWriterTexture: WebGLTexture | null;
  quadBatchWriterSampler: SamplerLike | null;
  quadBatchWriterStraightAlpha: boolean;
  // Transitional sampling key for legacy atlas/image writers. A Texture carries its sampler directly.
  quadBatchWriterSmoothing: boolean | null;
  // Color-transform fold state for the active quad-batch writer. Mode 0 = no tint, 1 = one uniform
  // tint for the whole batch, 2 = per-instance tints. A batch promotes upward, never splits.
  quadBatchWriterColorScaleBiasMode?: number;
  quadBatchWriterUniformColorScaleBias?: ColorScaleBias | TintMaterialData | Readonly<Float32Array> | null;
  quadBatchWriterColorScaleBiasData?: Float32Array;
  quadBatchWriterColorMatrixData?: Float32Array;
  quadBatchWriterColorTintData?: Uint32Array;
  // Per-clip unwind stack: the form of each pushed clip (scissor vs stencil contour) so popClip
  // un-installs the right gate.
  clipForms: ('rect' | 'contour')[];
  currentMaskDepth?: number;
  currentScissorRect?: GlScissorRect | null;
  currentFramebuffer: WebGLFramebuffer | null;
  currentPass: GlRenderPass | null;
  // The context serial of currentPass, set when it began.
  currentPassSerial?: number;
  currentRenderTarget?: GlCubeRenderTarget | GlRenderTarget | null;
  renderTargetViewport: GlViewportRect | null;
  glRenderTextureGuard?: GlRenderTextureGuard | null;
  quadVertexData: Float32Array;
  matrixArray: Float32Array;
  scissorStack?: GlScissorRect[];
}

export interface GlParticleShader {
  program: WebGLProgram;
  locCorner: number;
  locPos: number;
  locCosScale: number;
  locSinScale: number;
  locColor: number;
  locUvRect: number;
  locSize: number;
  locWorldMatrix: WebGLUniformLocation;
  locTexture: WebGLUniformLocation;
  locStraightTextureAlpha: WebGLUniformLocation;
}

export interface GlQuadBatchShader {
  program: WebGLProgram;
  locCorner: number;
  locMatAB: number;
  locMatCD: number;
  locMatTXTY: number;
  locUvOriginAxisU: number;
  locUvAxisV: number;
  locAlpha: number;
  locWorldMatrix: WebGLUniformLocation;
  locTexture: WebGLUniformLocation;
  locStraightTextureAlpha: WebGLUniformLocation;
}

// Per-instance color adjustment shader: the quad-batch base layout (locations 0-6) plus two
// vec4 instance attributes (a_colorScale at location 7, a_colorBias at location 8) applied per-vertex.
export interface GlColorScaleBiasInstancedShader {
  program: WebGLProgram;
  locCorner: number;
  locWorldMatrix: WebGLUniformLocation;
  locTexture: WebGLUniformLocation;
  locStraightTextureAlpha: WebGLUniformLocation;
}

// Per-batch color adjustment shader — the base quad-batch layout plus color-adjustment uniforms
// applied in the fragment shader. A distinct program from the lean base shader, selected only when a
// whole batch shares one tint, so the default pipeline carries no color-adjustment record.
export interface GlUniformColorScaleBiasShader {
  program: WebGLProgram;
  locCorner: number;
  locWorldMatrix: WebGLUniformLocation;
  locTexture: WebGLUniformLocation;
  locStraightTextureAlpha: WebGLUniformLocation;
  locColorScale: WebGLUniformLocation;
  locColorBias: WebGLUniformLocation;
}

// Tinted solid-fill mesh shader — the flat-color mesh program plus color-adjustment uniforms
// (u_colorScale/u_colorBias) applied in the fragment scene2d, in unpremultiplied space, byte-for-byte with the
// quad-batch uniform path. A distinct program from the lean base mesh shader, compiled and reached
// only through the opt-in color-adjustment fold, so a shape that never tints carries none of it.
export interface GlShapeMeshColorScaleBiasShader {
  program: WebGLProgram;
  positionLocation: number;
  matrixLocation: WebGLUniformLocation | null;
  colorLocation: WebGLUniformLocation | null;
  colorScaleLocation: WebGLUniformLocation | null;
  colorBiasLocation: WebGLUniformLocation | null;
  colorMatrixLocations?: readonly (WebGLUniformLocation | null)[];
}

export interface GlScissorRect {
  height: number;
  width: number;
  x: number;
  y: number;
}

// Effective viewport after a top-left-origin Viewport input has been intersected with its target.
// Stored in WebGL's bottom-left-origin coordinate system so viewport/scissor restoration is exact.
export interface GlViewportRect {
  height: number;
  width: number;
  x: number;
  y: number;
}
