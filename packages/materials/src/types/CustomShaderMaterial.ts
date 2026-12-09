import type { Texture } from '@flighthq/texture/contract';

import type { BlendMode } from './BlendMode.ts';
import type { Material } from './Material.ts';
import type { MaterialAlphaMode } from './Material3D.ts';

// User-authored shader material: the caller registers backend-native shader source under
// `shaderKey`, plus a flat `uniforms` bag of scalar/vector values and optional named texture
// bindings. The key may hold source for the 3D mesh pipeline (a GLSL vertex/fragment pair on GL or a
// complete fixed-ABI WGSL module on WGPU) and for the 2D batch pipeline (hook source that the
// QuadBatch and TriangleBatch renderers compose into their stock shader). This is the material analog
// of CustomShaderEffect (the post-process custom shader): both are keyed by a string into a
// per-state source registry.
//
// One type serves both dimensions, so it carries no dimension brand: it is structurally a Material3D
// (it declares the same trailer) and, having no brand, also widens into a 2D material slot. In 2D the
// trailer reads as: `alphaMode`/`alphaCutoff` as in 3D (the hook implements the mask discard),
// `blendMode` deferring to the node's own blend mode, and `doubleSided` deferring to the batch's
// culling.
export interface CustomShaderMaterial extends Material {
  kind: 'CustomShaderMaterial';
  alphaCutoff: number;
  alphaMode: MaterialAlphaMode;
  blendMode: BlendMode;
  doubleSided: boolean;
  shaderKey: string;
  textures: Record<string, Texture> | null;
  uniforms: Record<string, number | number[]> | null;
}

export const CustomShaderMaterialKind = 'CustomShaderMaterial';
