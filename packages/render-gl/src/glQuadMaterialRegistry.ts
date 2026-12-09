import type { Kind } from '@flighthq/entity/contract';
import type { Material } from '@flighthq/materials/contract';
import { StandardMaterialKind } from '@flighthq/materials/contract';
import { withKindMapEntry } from '@flighthq/registry/contract';
import { RenderRegistryTable } from '@flighthq/render/contract';

import type { GlMeshMaterialRenderer, GlQuadMaterialRenderer, GlRenderState } from './contract.render-gl-types.ts';
import { getGlRenderStateRuntime } from './glRenderState.ts';

export function getGlQuadMaterialRenderer(state: GlRenderState, kind: Kind): GlQuadMaterialRenderer | null {
  const entry = getGlRenderStateRuntime(state).registries.materialRenderers.get(kind);
  return entry != null && isQuadMaterialRendererEntry(entry) ? entry : null;
}

export function registerGlQuadMaterialRenderer(
  state: GlRenderState,
  kind: Kind,
  renderer: GlQuadMaterialRenderer,
): void {
  const runtime = getGlRenderStateRuntime(state);
  runtime.registries.materialRenderers = withKindMapEntry(runtime.registries.materialRenderers, kind, renderer);
}

// Resolves a node's material to its registered renderer: by the material's kind, else the renderer
// registered for StandardMaterialKind, else null. The render path knows nothing about which materials
// exist — every material (including the default) enters only through user registration, and an
// unresolved material is a no-op (the node does not render), never a built-in fallback.
//
// The table is shared with the 3D mesh-material renderers, and a kind both scenes use (a
// CustomShaderMaterial) may hold a mesh renderer there. That entry is not a quad renderer: the kind
// resolves to null, the miss is reported, and StandardMaterialKind does not stand in, because the
// kind is registered — for the other scene.
export function resolveGlQuadMaterialRenderer(
  state: GlRenderState,
  material: Material | null,
): GlQuadMaterialRenderer | null {
  const runtime = getGlRenderStateRuntime(state);
  const table = runtime.registries.materialRenderers;
  const kind = material?.kind ?? StandardMaterialKind;
  const entry = table.get(kind);
  if (entry != null) {
    if (isQuadMaterialRendererEntry(entry)) return entry;
    runtime.registryMiss?.(RenderRegistryTable.MaterialRenderer, kind);
    return null;
  }

  // The requested kind is absent. StandardMaterialKind still stands in where it is registered, but the
  // miss is reported either way — substituting a different shading family is as much worth knowing as
  // drawing nothing, and the seam records one miss per kind, so neither case repeats.
  runtime.registryMiss?.(RenderRegistryTable.MaterialRenderer, kind);
  if (kind === StandardMaterialKind) return null;
  const fallback = table.get(StandardMaterialKind);
  return (fallback as GlQuadMaterialRenderer | undefined) ?? null;
}

// Quad-material renderers declare instanceFloatCount; mesh-material renderers sharing the table do not.
function isQuadMaterialRendererEntry(
  entry: GlMeshMaterialRenderer | GlQuadMaterialRenderer,
): entry is GlQuadMaterialRenderer {
  return 'instanceFloatCount' in entry;
}
