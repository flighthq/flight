import type { Kind } from '@flighthq/entity/contract';
import type { Material } from '@flighthq/materials/contract';
import { StandardMaterialKind } from '@flighthq/materials/contract';
import { withKindMapEntry } from '@flighthq/registry/contract';
import { getGlRenderStateRuntime } from '@flighthq/render-gl/contract';
import type { GlMeshMaterialRenderer } from '@flighthq/render-gl/contract';
import type { GlRenderState } from '@flighthq/render-gl/contract';

// Returns the 3D mesh-material renderer registered for a kind on this state, or null. The 3D scene
// analog of getGlQuadMaterialRenderer; reads the shared materialRenderers table and takes only a
// mesh-material entry, so a kind both scenes use (CustomShaderMaterial) never returns a quad renderer).
export function getGlMeshMaterialRenderer(state: GlRenderState, kind: Kind): GlMeshMaterialRenderer | null {
  const entry = getGlRenderStateRuntime(state).registries.materialRenderers.get(kind);
  return entry != null && 'draw' in entry ? entry : null;
}

// Registers a 3D mesh-material renderer against a material kind on this state. Opt-in: drawScene3D
// only draws subsets whose material kind (or StandardMaterialKind) has a renderer here. Call
// registerGlStandardPbrMaterial for the built-in StandardPbr path. Writes into the shared
// materialRenderers table alongside 2D quad-material entries.
export function registerGlMeshMaterialRenderer(
  state: GlRenderState,
  kind: Kind,
  renderer: GlMeshMaterialRenderer,
): void {
  const runtime = getGlRenderStateRuntime(state);
  runtime.registries.materialRenderers = withKindMapEntry(runtime.registries.materialRenderers, kind, renderer);
}

// Resolves a mesh subset's material to its registered 3D renderer: by the material's kind, else the
// renderer registered for StandardMaterialKind, else null. drawScene3D skips a subset whose material
// resolves to null (no built-in fallback — every material, including the default, enters only
// through registration). Reads the shared materialRenderers table with a typed narrowing cast.
export function resolveGlMeshMaterialRenderer(
  state: GlRenderState,
  material: Readonly<Material> | null,
): GlMeshMaterialRenderer | null {
  const table = getGlRenderStateRuntime(state).registries.materialRenderers;
  if (material !== null) {
    const entry = table.get(material.kind);
    if (entry != null) return entry as GlMeshMaterialRenderer;
  }
  const fallback = table.get(StandardMaterialKind);
  return (fallback as GlMeshMaterialRenderer | undefined) ?? null;
}
