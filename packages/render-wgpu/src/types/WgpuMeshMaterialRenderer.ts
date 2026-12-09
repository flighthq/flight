import type { Camera3D } from '@flighthq/camera/contract';
import type { Scene3DLightBlock } from '@flighthq/lighting/contract';
import type { Material } from '@flighthq/materials/contract';
import type { MeshGeometry } from '@flighthq/meshgeometry/contract';
import type { Scene3DRenderProxy } from '@flighthq/render/contract';

import type { WgpuRenderState } from './WgpuRenderState.ts';

// Per-backend 3D draw behavior for a material kind on Wgpu, registered against the kind via
// registerWgpuMeshMaterialRenderer. This is the scene (3D) analog of WgpuQuadMaterialRenderer (the 2D
// quad-batch material seam): both share registries.materialRenderers, and each reader takes only
// its own family's entries, so a kind both scenes use (CustomShaderMaterial) never crosses over.
//
// The renderer owns its pipeline (the StandardPbr uber-shader variant for its define key) and is
// driven per draw in two steps. drawScene3D binds shared per-frame state once per material run, then
// draws each Mesh subset:
//
//   bind(state, material, lights, camera)   // pipeline + camera matrices + light block + material
//   draw(state, proxy, geometry)            // upload geometry lazily, set world/normal matrices,
//                                           // draw the proxy's subset index range
//
// This slice implements only the StandardPbr forward path with one directional + one ambient light;
// shadows, IBL, and transmission are later passes that extend the shader behind feature defines, not
// new interface methods.
export interface WgpuMeshMaterialRenderer {
  // Bind the pipeline and upload the per-run shared uniforms: the camera's view/projection matrices
  // and the packed light block. `material` carries this run's material uniforms and textures and is
  // null only for the default material renderer (a mesh subset whose material kind has no registered
  // 3D renderer falls back to StandardMaterialKind). Called once per contiguous run of subsets sharing
  // this material.
  bind(
    state: WgpuRenderState,
    material: Readonly<Material> | null,
    lights: Readonly<Scene3DLightBlock>,
    camera: Readonly<Camera3D>,
  ): void;

  // Draw one Mesh subset. Lazily uploads the geometry's GPU buffers into the device-owned cache
  // (keyed by geometry.version, mirrored in MeshGeometryRuntime.webgpuData), sets the
  // per-draw world and normal matrices from `proxy`, and issues the indexed draw over proxy.subset's
  // range with the material's cull/blend state. Called once per subset within a bind run.
  draw(state: WgpuRenderState, proxy: Readonly<Scene3DRenderProxy>, geometry: Readonly<MeshGeometry>): void;
}
