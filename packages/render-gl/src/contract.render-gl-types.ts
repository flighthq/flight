// Acyclic build entry selected by contract-only projects through the `.render-gl-types` module suffix.
// The published @flighthq/render-gl/contract entry remains contract.ts, which also exposes runtime helpers.
export type { GlCompressedTextureDecoder } from '@flighthq/render-gl/compressed-texture-decoder-contract';
export type {
  GlCapabilities,
  GlContext,
  GlContextOptions,
  GlSurface,
  HostGlCapabilities,
  HostGlCapability,
} from './types.ts';
export type { GlCompressedTextureUploader } from './glCompressedTextureUploaderTypes.ts';
export type { GlContextRuntime } from './glContextRuntimeTypes.ts';
export type { GlContextState } from './glContextStateTypes.ts';
export type { GlCustomBatchShaderSource } from './glCustomBatchShaderSourceTypes.ts';
export type { GlCustomMaterialShaderSource } from './glCustomMaterialShaderSourceTypes.ts';
export type {
  GlCustomAddressMode,
  GlCustomBlendComponent,
  GlCustomBlendFactor,
  GlCustomBlendOperation,
  GlCustomBlendState,
  GlCustomBuffer,
  GlCustomCompareFunction,
  GlCustomCullMode,
  GlCustomDrawBindings,
  GlCustomDrawRange,
  GlCustomDrawRecorder,
  GlCustomFilterMode,
  GlCustomFrontFace,
  GlCustomIndexFormat,
  GlCustomIndexedDrawRange,
  GlCustomPrimitiveTopology,
  GlCustomRenderPipeline,
  GlCustomRenderPipelineDescriptor,
  GlCustomSampler,
  GlCustomSamplerDescriptor,
  GlCustomShaderProgram,
  GlCustomStencilFace,
  GlCustomStencilFaceState,
  GlCustomStencilOperation,
  GlCustomTexture,
  GlCustomTextureCompression,
  GlCustomTextureDescriptor,
  GlCustomTextureDimension,
  GlCustomTextureExplanation,
  GlCustomTextureFormat,
  GlCustomTextureStatus,
  GlCustomTextureView,
  GlCustomVertexAttribute,
  GlCustomVertexBufferLayout,
  GlCustomVertexFormat,
  GlCustomVertexStepMode,
} from './glCustomDrawResourcesTypes.ts';
export type { GlCubeRenderTarget, GlCubeRenderTargetOptions } from './glCubeRenderTargetTypes.ts';
export type { GlMeshMaterialRenderer } from './glMeshMaterialRendererTypes.ts';
export type {
  GlBitmapShader,
  GlColorAdjustmentResources,
  GlCompressedTextureSupport,
  GlEffectContext,
  GlEffectRegistration,
  GlEffectResolver,
  GlEffectRunner,
  GlFullscreenProgram,
  GlParticleResources,
  GlPbrExtensionBindContext,
  GlPbrExtensionRegistration,
  GlPbrExtensionShaderContext,
  GlPbrExtensionShaderContribution,
  GlQuadBatchResources,
  GlRenderViewResources,
  GlScene3DPass,
  GlShader,
  GlShaderLocations,
  GlShapeMesh,
  GlShapeMeshBinding,
  GlShapeMeshResources,
  GlSkinPaletteTexture,
  GlTrianglesResources,
  GlVelocityContext,
  GlVelocityWriter,
} from './glOwnerTypes.ts';
export type { GlModifierBindContext, GlModifierSnippet } from './glModifierSnippetTypes.ts';
export type { GlQuadMaterialRenderer } from './glQuadMaterialRendererTypes.ts';
export type { GlRenderOptions } from './glRenderOptionsTypes.ts';
export type { GlRenderPass } from './glRenderPassTypes.ts';
export type { GlRenderStateOptions } from './glRenderStateOptionsTypes.ts';
export type {
  GlBlendEquation,
  GlBlendFactor,
  GlBlendRealization,
  GlBlendSignature,
  GlBoundShader,
  GlColorAdjustmentMaterialFeature,
  GlColorAdjustmentMaterialFeatureGuard,
  GlColorScaleBiasInstancedShader,
  GlParticleShader,
  GlQuadBatchShader,
  GlRenderRegistries,
  GlRenderState,
  GlRenderStateRuntime,
  GlScissorRect,
  GlShapeMeshColorScaleBiasShader,
  GlUniformColorScaleBiasShader,
  GlViewportRect,
} from './glRenderStateTypes.ts';
export type {
  GlRenderTarget,
  GlScreenRenderTarget,
  GlTextureRenderTarget,
  GlTextureRenderTargetPool,
} from './glRenderTargetTypes.ts';
export type {
  GlRenderTextureEntry,
  GlRenderTextureExplanation,
  GlRenderTextureGuard,
  GlRenderTexturePool,
  GlRenderTextureStatus,
} from './glRenderTextureTypes.ts';
export type { GlTextureRealization, GlTextureResolver } from './glTextureResolverTypes.ts';
export type { GlContextLossSignals } from './glContextLossTypes.ts';
export type {
  GlCullFaceKind,
  GlDepthFuncKind,
  GlFramebufferStatusKind,
  GlRenderStats,
  GlTextureDescriptor,
  GlTextureFilterKind,
  GlTextureInternalFormat,
  GlTextureWrapKind,
} from './glPipelineStateTypes.ts';
export type { GlAppRenderView, GlAppRenderViewOptions } from './glAppRenderViewTypes.ts';
