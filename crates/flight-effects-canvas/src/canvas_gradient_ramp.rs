//! flight-compiler: target-native

// flight-lint: allow-file(contract-vocabulary) D17 the recipe draws scene2d-canvas targets through the host Canvas 2D context and borrows pooled scratch targets
// flight-lint: allow-file(f64) D1: blur radii, offsets and ramp positions are the TS Number lane the Canvas 2D context carries

//! The 256-entry color ramp the gradient effects index, and the pass that indexes it. This is a
//! per-pixel lookup, not a spatial gradient: the GL passes read the ramp at a per-pixel scalar (a
//! blurred alpha for the glow, an encoded bevel depth for the bevel), so where a color lands depends
//! on the value at that pixel rather than on where the pixel is — which a CSS gradient, painting by
//! position, cannot express for an arbitrary silhouette. The cost is one table read per pixel.

use flight_scene2d_canvas::CanvasRenderTarget;

use crate::canvas_color_matrix_pass::clamp_canvas_image_byte;
use crate::canvas_effect_compositing::draw_canvas_image_data_pass;

/// Replaces every pixel of `source` with the ramp entry its alpha indexes, writing to `dest` (TS
/// `applyCanvasGradientRampLookup`). `bias` and `scale` (0 and 1 when `None`) map the alpha into
/// the ramp first: the glow indexes directly, while the bevel passes 0.5 and ±0.5 so each side of
/// the band reads its own half of one ramp. Output alpha is the ramp's own, as on GL, so a ramp
/// that starts transparent leaves the untouched exterior transparent.
// flight-lint: allow(conform-array) D0 the ramp is the byte table buildCanvasGradientRamp returns; Rust has no clamped byte array and stores into it through clamp_canvas_image_byte
pub fn apply_canvas_gradient_ramp_lookup(
    dest: &CanvasRenderTarget,
    source: &CanvasRenderTarget,
    ramp: &[u8],
    bias: Option<f64>,
    scale: Option<f64>,
) {
    let bias = bias.unwrap_or(0.0);
    let scale = scale.unwrap_or(1.0);
    draw_canvas_image_data_pass(dest, source, &mut |data, pixel_count| {
        for pixel in 0..pixel_count {
            let at = pixel * 4;
            let t = bias + (f64::from(data[at + 3]) / 255.0) * scale;
            let index = ((t * 255.0 + 0.5).floor().clamp(0.0, 255.0) as usize) * 4;
            data[at..at + 4].copy_from_slice(&ramp[index..index + 4]);
        }
    });
}

/// The ramp as 256 RGBA entries, like the GL ramp texture (TS `buildCanvasGradientRamp`): stops sit
/// at `ratios` (0..=255) and interpolate linearly between, with the first and last stop held to the
/// ends. `colors` are 24-bit `0xRRGGBB` values with their alpha in the parallel `alphas` (0..1,
/// missing is 1), not packed `0xRRGGBBAA`; `get_color_rgb` and `get_color_alpha` from
/// `flight_color` split a packed color into the two. No colors gives a transparent ramp.
// flight-lint: allow(conform-array) D0 the ramp is a 256x4 byte table; Rust has no clamped byte array and stores into it through clamp_canvas_image_byte
pub fn build_canvas_gradient_ramp(colors: &[u32], alphas: &[f32], ratios: &[f32]) -> Vec<u8> {
    let mut ramp = vec![0_u8; 256 * 4];
    if colors.is_empty() {
        return ramp;
    }
    let alpha_at = |index: usize| alphas.get(index).map_or(1.0, |alpha| f64::from(*alpha));
    for i in 0..256_usize {
        let position = i as f64;
        let mut upper = 0;
        while upper < ratios.len() && f64::from(ratios[upper]) < position {
            upper += 1;
        }
        let (color, alpha) = if upper == 0 {
            (colors[0] as i32, alpha_at(0))
        } else if upper >= colors.len() {
            (colors[colors.len() - 1] as i32, alpha_at(colors.len() - 1))
        } else {
            let low_ratio = ratios.get(upper - 1).map_or(0.0, |ratio| f64::from(*ratio));
            let high_ratio = ratios.get(upper).map_or(255.0, |ratio| f64::from(*ratio));
            let span = high_ratio - low_ratio;
            // Two stops on one ratio take the later stop rather than dividing by zero.
            let t = if span > 0.0 {
                (position - low_ratio) / span
            } else {
                1.0
            };
            let low = colors[upper - 1] as i32;
            let high = colors[upper] as i32;
            let channel = |shift: u32| {
                let from = f64::from((low >> shift) & 0xff);
                let to = f64::from((high >> shift) & 0xff);
                return round_canvas_ramp_channel(from + (to - from) * t);
            };
            let color = (channel(16) << 16) | (channel(8) << 8) | channel(0);
            let alpha = alpha_at(upper - 1) + (alpha_at(upper) - alpha_at(upper - 1)) * t;
            (color, alpha)
        };
        let at = i * 4;
        ramp[at] = ((color >> 16) & 0xff) as u8;
        ramp[at + 1] = ((color >> 8) & 0xff) as u8;
        ramp[at + 2] = (color & 0xff) as u8;
        ramp[at + 3] = clamp_canvas_image_byte(alpha.clamp(0.0, 1.0) * 255.0);
    }
    return ramp;
}

// `Math.round` to a 32-bit integer: halves toward positive infinity.
fn round_canvas_ramp_channel(value: f64) -> i32 {
    return (value + 0.5).floor() as i32;
}
