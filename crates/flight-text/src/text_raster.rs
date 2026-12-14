//! flight-compiler: target-native

use crate::types::TextRasterScaleMode;

/// The device pixels per unit a text node rasterizes at: the display's `display_pixel_ratio` under
/// `TextRasterScaleMode::Display`, or the node's `raster_scale` under `Fixed`. A fixed scale that is
/// not a finite positive number falls back to the display ratio, as an unset one would.
// flight-lint: allow(f64) the pixel ratio and raster scale are f64 CPU values (Task Q)
pub fn compute_text_raster_pixel_ratio(
    mode: TextRasterScaleMode,
    raster_scale: f64,
    display_pixel_ratio: f64,
) -> f64 {
    if mode == TextRasterScaleMode::Fixed && raster_scale.is_finite() && raster_scale > 0.0 {
        return raster_scale;
    }
    return display_pixel_ratio;
}
