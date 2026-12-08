//! flight-compiler: target-native

// flight-lint: allow-file(contract-vocabulary) D17 the recipe draws scene2d-canvas targets through the host Canvas 2D context
// flight-lint: allow-file(f64) D1: per-pixel arithmetic, sample positions and extents are the TS Number lane the Canvas 2D context carries

//! Tilt shift: keep a horizontal focus band sharp and blur above and below it, matching the GL and
//! WGPU recipe tap for tap — seven equally weighted vertical samples spaced `radius` pixels apart,
//! with `radius = smoothstep(width / 2, width / 2 + width, |y - center|) * blur`. The tap count and
//! weighting are part of the picture: a Gaussian of the same radius would be a different image.
//! `center` is measured down from the top edge; image data is already top-down, so it passes
//! straight through where the GL runner flips it.

use std::sync::PoisonError;

use flight_effects::{Effect, TiltShiftEffect};
use flight_scene2d_canvas::{CanvasRenderState, CanvasRenderTarget};

use crate::canvas_effect_compositing::draw_canvas_image_data_pass;
use crate::canvas_effect_registry::register_canvas_effect;
use crate::types::CanvasEffectContext;

/// Writes `source` with `effect`'s tilt shift into `dest` (TS `applyTiltShiftEffectToCanvas`).
pub fn apply_tilt_shift_effect_to_canvas(
    source: &CanvasRenderTarget,
    dest: &CanvasRenderTarget,
    effect: &TiltShiftEffect,
) {
    let center = f64::from(effect.center.unwrap_or(0.5));
    let band_width = f64::from(effect.width.unwrap_or(0.3));
    let blur = effect.blur.unwrap_or(4.0);
    let width = source.width as usize;
    draw_canvas_image_data_pass(dest, source, &mut |data, pixel_count| {
        let height = ((pixel_count as f64 / width.max(1) as f64) + 0.5)
            .floor()
            .max(1.0) as usize;
        // The taps read the original image; blurring in place would feed each row's result into
        // the next row's taps, a different and direction-dependent operator.
        let snapshot = data.to_vec();
        let edge = band_width * 0.5;
        let last = (height - 1) as f64;
        for y in 0..height {
            let distance = ((y as f64 + 0.5) / height as f64 - center).abs();
            let ramp = ((distance - edge) / band_width.max(1e-6)).clamp(0.0, 1.0);
            let radius = ramp * ramp * (3.0 - 2.0 * ramp) * blur;
            for x in 0..width {
                let mut sum = [0.0_f64; 4];
                for tap in -TILT_SHIFT_TAP_REACH..=TILT_SHIFT_TAP_REACH {
                    // A fractional row, interpolated as the GPU's linear sampler does; rounding to a
                    // row would band the ramp wherever the radius crosses a half pixel.
                    let sample_y = y as f64 + f64::from(tap) * radius;
                    let low = sample_y.floor().clamp(0.0, last);
                    let high = (low + 1.0).clamp(0.0, last);
                    let blend = (sample_y - sample_y.floor()).clamp(0.0, 1.0);
                    let low_at = (low as usize * width + x) * 4;
                    let high_at = (high as usize * width + x) * 4;
                    for channel in 0..4 {
                        sum[channel] += f64::from(snapshot[low_at + channel]) * (1.0 - blend)
                            + f64::from(snapshot[high_at + channel]) * blend;
                    }
                }
                let out = (y * width + x) * 4;
                for channel in 0..4 {
                    data[out + channel] = (sum[channel] / TILT_SHIFT_TAP_COUNT + 0.5).floor() as u8;
                }
            }
        }
    });
}

pub fn canvas_tilt_shift_effect_runner(ctx: &mut CanvasEffectContext<'_>, effect: &dyn Effect) {
    let Some(effect) = effect.as_any().downcast_ref::<TiltShiftEffect>() else {
        return;
    };
    apply_tilt_shift_effect_to_canvas(
        &ctx.source.read().unwrap_or_else(PoisonError::into_inner),
        &ctx.dest.read().unwrap_or_else(PoisonError::into_inner),
        effect,
    );
}

pub fn register_canvas_tilt_shift_effect(state: &mut CanvasRenderState) {
    register_canvas_effect(state, "TiltShiftEffect", canvas_tilt_shift_effect_runner);
}

const TILT_SHIFT_TAP_COUNT: f64 = (TILT_SHIFT_TAP_REACH * 2 + 1) as f64;

const TILT_SHIFT_TAP_REACH: i32 = 3;
