// Acyclic build entry selected by contract-only projects through the `.surface-types` module suffix.
// The published @flighthq/surface/contract entry remains contract.ts, which also exposes runtime helpers.
export type {
  CanvasSurface,
  CanvasTextRaster,
  CanvasTextRasterExplanation,
  CanvasTextRasterExplanationReason,
  HostCanvasCapabilities,
  HostCanvasCapability,
  HostSurfaceCapabilities,
  HostSurfaceContextCapability,
  HostSurfaceDisplayCapability,
  HostSurfaceResizeCapability,
  HostWgpuSurfaceCapability,
  NativeSurfaceHandle,
  Surface,
  SurfaceFit,
  SurfaceFitMode,
  SurfaceWithContext,
  SurfaceRuntime,
  SurfaceWithAcquisition,
  WgpuPresentationSurface,
} from './types.ts';
