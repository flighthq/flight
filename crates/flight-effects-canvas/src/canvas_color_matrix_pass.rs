//! flight-compiler: target-native

//! The generic pointwise color-matrix pass — the single realization of the whole matrix-tier
//! adjustment family on Canvas 2D. A run of consecutive matrix-tier adjustments fuses to one 4x5
//! matrix (linear RGBA coefficients and a normalized bias column) and runs through this one
//! per-pixel pass instead of one pass per operation.

// flight-lint: allow-file(contract-vocabulary) D17 the pass reads and writes scene2d-canvas targets through the host Canvas 2D context
// flight-lint: allow-file(f64) D1: image-data arithmetic is the TS Number lane the per-pixel pass computes in before its clamped byte store

use flight_scene2d_canvas::CanvasRenderTarget;

use crate::canvas_effect_compositing::draw_canvas_image_data_pass;

/// Writes `source` under `matrix` into `dest` (TS `applyColorMatrixPassToCanvas`).
pub fn apply_color_matrix_pass_to_canvas(
    source: &CanvasRenderTarget,
    dest: &CanvasRenderTarget,
    matrix: &[f32; 20],
) {
    draw_canvas_image_data_pass(dest, source, &mut |data, pixel_count| {
        apply_color_matrix_to_image_data_bytes(data, pixel_count, matrix);
    });
}

// flight-lint: allow(conform-array) D0 Rust has no clamped byte array; the clamped, half-to-even store a TS Uint8ClampedArray performs is done explicitly by clamp_canvas_image_byte
/// The pure per-pixel kernel of the color-matrix pass, over straight RGBA bytes (TS
/// `applyColorMatrixToImageDataBytes`). Channels are byte-domain, so only the normalized bias
/// column scales by 255 before the clamped, rounded store.
pub fn apply_color_matrix_to_image_data_bytes(
    data: &mut [u8],
    pixel_count: usize,
    matrix: &[f32; 20],
) {
    let m = matrix.map(f64::from);
    for pixel in 0..pixel_count {
        let p = pixel * 4;
        let r = f64::from(data[p]);
        let g = f64::from(data[p + 1]);
        let b = f64::from(data[p + 2]);
        let a = f64::from(data[p + 3]);
        data[p] = clamp_canvas_image_byte(m[0] * r + m[1] * g + m[2] * b + m[3] * a + m[4] * 255.0);
        data[p + 1] =
            clamp_canvas_image_byte(m[5] * r + m[6] * g + m[7] * b + m[8] * a + m[9] * 255.0);
        data[p + 2] =
            clamp_canvas_image_byte(m[10] * r + m[11] * g + m[12] * b + m[13] * a + m[14] * 255.0);
        data[p + 3] =
            clamp_canvas_image_byte(m[15] * r + m[16] * g + m[17] * b + m[18] * a + m[19] * 255.0);
    }
}

// A store into image data: clamped to 0..=255 and rounded half to even, as a clamped byte array
// stores a number, with NaN storing 0.
pub(crate) fn clamp_canvas_image_byte(value: f64) -> u8 {
    if value.is_nan() || value <= 0.0 {
        return 0;
    }
    if value >= 255.0 {
        return 255;
    }
    return value.round_ties_even() as u8;
}
