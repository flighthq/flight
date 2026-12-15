import type { ImageResource } from '@flighthq/image/contract';
import type { RendererData } from '@flighthq/node/contract';
import type { WgpuShapeMeshBuffers } from '@flighthq/render-wgpu/contract';
import type { CanvasSurface } from '@flighthq/surface/contract';

import type { WgpuShapeMesh } from './WgpuShapeMesh.ts';

// NodeRenderer-private scratch for a Shape node on the WebGPU backend, held in the opaque RendererData slot.
// It lives in the header layer because the three shape strategies — mesh-only, raster-only, and the
// hybrid that composes them — are separate modules so an app pays only for the one it registers, and all
// three read and write this same per-node cache. Mirrors GlShapeRendererData.
//
// The two halves are independent: `meshes` plus `meshBuffers` cache the tessellated form, and
// `surface`/`image` plus the last* fields cache the rasterized form. A strategy touches only its own half,
// and the surface is allocated on first rasterization rather than with the node, so a mesh-only scene
// carries none. `surface` provides the 2D drawing context; `image` is the uploadable texture source.
export interface WgpuShapeRendererData extends RendererData {
  // The raster surface's allocated size in device pixels. It only grows: a smaller raster draws into its
  // top-left corner and samples that part, so a shape whose scale animates does not reallocate.
  allocH: number;
  allocW: number;
  image: ImageResource | null;
  lastContentId: number;
  lastH: number;
  lastPixelRatioX: number;
  lastPixelRatioY: number;
  lastW: number;
  meshBuffers: WgpuShapeMeshBuffers;
  meshVersion: number;
  meshes: WgpuShapeMesh[] | null;
  surface: CanvasSurface | null;
}
