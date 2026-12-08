//! flight-compiler: target-native

//! The generic pointwise color-LUT pass — the single realization of the whole LUT-tier adjustment
//! family on Canvas 2D. A run of consecutive pointwise adjustments with any nonlinear member bakes
//! to one color LUT (matrices folded in) and runs through this one per-pixel pass.

// flight-lint: allow-file(contract-vocabulary) D17 the pass reads and writes scene2d-canvas targets through the host Canvas 2D context
// flight-lint: allow-file(f64) D1: image-data arithmetic is the TS Number lane the per-pixel pass computes in before its clamped byte store

use flight_adjustments::{ColorLut, sample_color_lut};
use flight_scene2d_canvas::CanvasRenderTarget;

use crate::canvas_color_matrix_pass::clamp_canvas_image_byte;
use crate::canvas_effect_compositing::draw_canvas_image_data_pass;

/// Writes `source` through `lut` into `dest` (TS `applyColorLutPassToCanvas`): each pixel is
/// normalized, sampled trilinearly from the LUT — the CPU counterpart of the GPU's filtered 3D
/// tap — and written back. Alpha is preserved.
pub fn apply_color_lut_pass_to_canvas(
    source: &CanvasRenderTarget,
    dest: &CanvasRenderTarget,
    lut: &ColorLut,
) {
    let mut rgb = [0.0_f32; 3];
    draw_canvas_image_data_pass(dest, source, &mut |data, pixel_count| {
        for pixel in 0..pixel_count {
            let p = pixel * 4;
            sample_color_lut(
                lut,
                &mut rgb,
                f32::from(data[p]) / 255.0,
                f32::from(data[p + 1]) / 255.0,
                f32::from(data[p + 2]) / 255.0,
            );
            data[p] = clamp_canvas_image_byte(f64::from(rgb[0]) * 255.0);
            data[p + 1] = clamp_canvas_image_byte(f64::from(rgb[1]) * 255.0);
            data[p + 2] = clamp_canvas_image_byte(f64::from(rgb[2]) * 255.0);
        }
    });
}
