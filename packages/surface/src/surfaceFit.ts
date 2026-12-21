import type { SurfaceFit, SurfaceFitMode } from './types.ts';

// Fits content of contentWidth x contentHeight into a container of containerWidth x containerHeight,
// keeping its aspect ratio and centring it, and writes where it lands into out (see SurfaceFit). Pure
// arithmetic: nothing is measured or resized, so the caller runs it again whenever the container
// changes. Content or a container with no area fits at scale 0, collapsed onto the container's centre.
export function computeSurfaceFit(
  out: SurfaceFit,
  contentWidth: number,
  contentHeight: number,
  containerWidth: number,
  containerHeight: number,
  mode: SurfaceFitMode,
): void {
  let scale = 0;
  if (contentWidth > 0 && contentHeight > 0 && containerWidth > 0 && containerHeight > 0) {
    const scaleX = containerWidth / contentWidth;
    const scaleY = containerHeight / contentHeight;
    scale = mode === 'cover' ? Math.max(scaleX, scaleY) : Math.min(scaleX, scaleY);
  }
  const width = contentWidth * scale;
  const height = contentHeight * scale;
  out.height = height;
  out.scale = scale;
  out.width = width;
  out.x = (containerWidth - width) / 2;
  out.y = (containerHeight - height) / 2;
}

// A fit record to fill with computeSurfaceFit: no area, at scale 1.
export function createSurfaceFit(): SurfaceFit {
  return { height: 0, scale: 1, width: 0, x: 0, y: 0 };
}
