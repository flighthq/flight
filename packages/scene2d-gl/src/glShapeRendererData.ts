import type { ImageResource } from '@flighthq/image/contract';
import type { RendererData } from '@flighthq/node/contract';
import type { CanvasSurface } from '@flighthq/surface/contract';

import type { GlShapeMesh } from './types.ts';

// NodeRenderer-private scratch for a Shape node on the WebGL backend, held in the opaque RendererData slot.
// The mesh and raster strategies share this cache while remaining separately registerable.
export interface GlShapeRendererData extends RendererData {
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
  // The device's largest texture side (MAX_TEXTURE_SIZE), read once when the data is created.
  maxTextureSize: number;
  meshVersion: number;
  meshes: GlShapeMesh[] | null;
  surface: CanvasSurface | null;
}
