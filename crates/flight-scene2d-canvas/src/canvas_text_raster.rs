//! flight-compiler: target-native

//! A text node's glyph raster on the canvas renderer. The renderer fills text as vectors straight
//! onto its target, so the target's own canvas host rasterizes the glyphs and no bitmap of the text
//! is ever sampled or stretched.

use flight_entity::Ref;
use flight_surface::{
    CanvasTextRaster, CanvasTextRasterExplanation, CanvasTextRasterExplanationReason, SurfaceRef,
    explain_canvas_text_raster, set_canvas_text_raster,
};
use flight_text::contract::TextRasterScaleMode;

use crate::canvas_render_pass::get_canvas_active_render_target;
use crate::types::{CanvasRenderState, CanvasRenderTarget};

/// Asks the active target's canvas host to fill later text with `raster`; nothing outside a pass or
/// on a host without the seam. The host keeps it in the context's saved state, so a `save`/`restore`
/// bracket scopes it to one node.
pub fn apply_canvas_text_raster(state: &CanvasRenderState, raster: &CanvasTextRaster) {
    let Some(target) = get_canvas_active_render_target(state) else {
        return;
    };
    let target: std::sync::RwLockReadGuard<'_, CanvasRenderTarget> = target.read().unwrap();
    if let Some(host) = &target.canvas_host {
        let surface: SurfaceRef = target.surface.clone();
        set_canvas_text_raster(host, &surface, raster);
    }
}

/// Explains which of a text node's raster controls the canvas renderer leaves unapplied. Glyph
/// antialiasing, hinting and positioning are the active target's canvas host's to apply (see
/// `explain_canvas_text_raster`); a browser canvas applies none. A fixed raster scale is always
/// unapplied here: text is filled at the target's own resolution, never rasterized once and
/// stretched, and it is reported as `rasterScale` rather than approximated. Smoothing samples a
/// rasterized bitmap, which this renderer does not make, so it is never listed.
pub fn explain_canvas_scene2d_text_raster(
    out: &mut CanvasTextRasterExplanation,
    state: &CanvasRenderState,
    raster: &CanvasTextRaster,
    raster_scale_mode: TextRasterScaleMode,
) {
    let target = get_canvas_active_render_target(state).map(Ref::clone);
    let host = target
        .as_ref()
        .and_then(|target| target.read().unwrap().canvas_host.clone())
        .or_else(|| state.canvas_runtime.canvas_host.clone());
    match host {
        Some(host) => explain_canvas_text_raster(out, &host, raster),
        None => {
            out.reason = CanvasTextRasterExplanationReason::PlatformRasterizesText;
            out.unsupported.clear();
            out.unsupported.push("antialiasing".to_string());
            out.unsupported.push("fractionalPositioning".to_string());
            out.unsupported.push("hinting".to_string());
        }
    }
    if raster_scale_mode == TextRasterScaleMode::Fixed {
        out.unsupported.push("rasterScale".to_string());
    }
}
