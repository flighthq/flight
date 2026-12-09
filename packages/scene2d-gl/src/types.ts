// Render GL owns these resource identities because GlRenderState embeds them. Re-exporting the owner
// contracts keeps the scene2d-gl entry convenient without duplicating structurally compatible shapes.
export type {
  GlColorAdjustmentResources,
  GlParticleResources,
  GlQuadBatchResources,
  GlShapeMesh,
  GlShapeMeshBinding,
  GlShapeMeshResources,
} from '@flighthq/render-gl/contract';

// Why a CustomShaderMaterial batch would or would not draw (explainGlCustomShaderBatch).
export interface GlCustomShaderBatchExplanation {
  status: GlCustomShaderBatchStatus;
}

// 'ready' draws. Every other status draws nothing: no shader key, no batch source registered for the
// key, a stream this pipeline cannot carry (more than 13, a name that is not a GLSL identifier,
// components outside 1-4, or too few values for the elements), more than 8 named textures or one not
// named as a GLSL identifier, or source that failed to compile.
export type GlCustomShaderBatchStatus =
  | 'compile-failed'
  | 'empty-key'
  | 'invalid-attribute'
  | 'invalid-texture'
  | 'missing-source'
  | 'ready'
  | 'too-many-attributes'
  | 'too-many-textures';
