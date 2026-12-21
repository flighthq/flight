//! flight-compiler: target-native

//! Fitting content into a container (TS `surfaceFit.ts`).

use crate::types::*;

/// A fit record to fill with [`compute_surface_fit`]: no area, at scale 1 (TS `createSurfaceFit`).
pub fn create_surface_fit() -> SurfaceFit {
    return SurfaceFit {
        height: 0.0,
        scale: 1.0,
        width: 0.0,
        x: 0.0,
        y: 0.0,
    };
}

/// Fits content of `content_width` x `content_height` into a container of `container_width` x
/// `container_height`, keeping its aspect ratio and centring it, and writes where it lands into
/// `out` (TS `computeSurfaceFit`). Pure arithmetic: nothing is measured or resized, so the caller
/// runs it again whenever the container changes. Content or a container with no area fits at scale
/// 0, collapsed onto the container's centre.
pub fn compute_surface_fit(
    out: &mut SurfaceFit,
    content_width: f32,
    content_height: f32,
    container_width: f32,
    container_height: f32,
    mode: SurfaceFitMode,
) {
    let mut scale = 0.0_f32;
    if content_width > 0.0
        && content_height > 0.0
        && container_width > 0.0
        && container_height > 0.0
    {
        let scale_x = container_width / content_width;
        let scale_y = container_height / content_height;
        scale = match mode {
            SurfaceFitMode::Contain => scale_x.min(scale_y),
            SurfaceFitMode::Cover => scale_x.max(scale_y),
        };
    }
    let width = content_width * scale;
    let height = content_height * scale;
    out.height = height;
    out.scale = scale;
    out.width = width;
    out.x = (container_width - width) / 2.0;
    out.y = (container_height - height) / 2.0;
}
