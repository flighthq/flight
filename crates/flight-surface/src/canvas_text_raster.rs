//! flight-compiler: target-native

use crate::types::*;
use flight_font::{GlyphAntialiasing, GlyphHinting};

/// The default text raster: greyscale antialiasing, light hinting and fractional positioning.
pub fn create_canvas_text_raster() -> CanvasTextRaster {
    return CanvasTextRaster {
        antialiasing: GlyphAntialiasing::Greyscale,
        fractional_positioning: true,
        hinting: GlyphHinting::Light,
    };
}

/// An explanation record to fill with [`explain_canvas_text_raster`].
pub fn create_canvas_text_raster_explanation() -> CanvasTextRasterExplanation {
    return CanvasTextRasterExplanation {
        reason: CanvasTextRasterExplanationReason::Applied,
        unsupported: Vec::new(),
    };
}

/// Explains whether `host_canvas` rasterizes text as `raster` asks. A host without a text raster
/// seam rasterizes by the platform's rules, so every setting is unsupported there: the request is
/// reported, not mapped to the nearest platform option.
pub fn explain_canvas_text_raster(
    out: &mut CanvasTextRasterExplanation,
    host_canvas: &HostCanvasCapability,
    _raster: &CanvasTextRaster,
) {
    out.unsupported.clear();
    if host_canvas.set_text_raster.is_some() {
        out.reason = CanvasTextRasterExplanationReason::Applied;
        return;
    }
    out.reason = CanvasTextRasterExplanationReason::PlatformRasterizesText;
    out.unsupported.push("antialiasing".to_string());
    out.unsupported.push("fractionalPositioning".to_string());
    out.unsupported.push("hinting".to_string());
}

/// Sets how the context of `surface` rasterizes glyphs in its later `fill_text` calls. Returns
/// `false` when the host rasterizes text by the platform's rules or did not create `surface`; the
/// context then draws as before. [`explain_canvas_text_raster`] says which settings such a host
/// leaves unapplied.
pub fn set_canvas_text_raster(
    host_canvas: &HostCanvasCapability,
    surface: &SurfaceRef,
    raster: &CanvasTextRaster,
) -> bool {
    return host_canvas
        .set_text_raster
        .as_ref()
        .is_some_and(|set_text_raster| set_text_raster(surface, raster));
}
