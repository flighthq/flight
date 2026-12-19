import type { HostImageCapability } from '@flighthq/image/contract';
import type { Scene3DGraphSyncPolicy } from '@flighthq/render/contract';
import type { HostCanvasCapability } from '@flighthq/surface/contract';

export interface GlRenderOptions {
  allowSmoothing?: boolean;
  canvasHost?: Readonly<HostCanvasCapability>;
  // Reads one pixel of each 2D canvas before it is uploaded as a texture, so draws issued to the canvas
  // just before the upload are in it (see commitGlTextureElement). Off by default: each canvas upload
  // then pays a synchronous one-pixel GPU readback, which stalls that canvas's pipeline until its
  // pending draws finish. Turn it on where a canvas texture shows content from before its latest draws.
  commitCanvasBeforeUpload?: boolean;
  imageHost?: Readonly<HostImageCapability>;
  imageSmoothingEnabled?: boolean;
  // Pixel ratio is render configuration: createGlRenderState consumes it while the caller owns and
  // sizes the surface independently.
  pixelRatio?: number;
  roundPixels?: boolean;
  sceneGraphSyncPolicy?: Scene3DGraphSyncPolicy;
}
