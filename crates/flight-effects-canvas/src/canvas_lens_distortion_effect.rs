//! flight-compiler: target-native

// flight-lint: allow-file(contract-vocabulary) D17 the recipe draws scene2d-canvas targets through the host Canvas 2D context
// flight-lint: allow-file(f64) D1: per-pixel arithmetic, sample positions and extents are the TS Number lane the Canvas 2D context carries

//! Lens distortion: remap uv by the GL and WGPU radial polynomial — `centered = (uv - 0.5) /
//! scale; distorted = centered * (1 + amount * dot(centered, centered)) + 0.5` — sampling the
//! source at the distorted coordinate and writing opaque black where it leaves the frame. It is a
//! resample, so it reads a snapshot of the whole source and writes a fresh buffer: transforming in
//! place would feed distorted pixels back into later samples. Sampling is bilinear at pixel
//! centers, matching the GPU's linear filter, so edges agree rather than land within a pixel.

use std::sync::PoisonError;

use flight_effects::{Effect, LensDistortionEffect};
use flight_scene2d_canvas::{CanvasRenderState, CanvasRenderTarget};

use crate::canvas_effect_compositing::draw_canvas_image_data_pass;
use crate::canvas_effect_registry::register_canvas_effect;
use crate::types::CanvasEffectContext;

/// Writes `source` distorted by `effect` into `dest` (TS `applyLensDistortionEffectToCanvas`).
pub fn apply_lens_distortion_effect_to_canvas(
    source: &CanvasRenderTarget,
    dest: &CanvasRenderTarget,
    effect: &LensDistortionEffect,
) {
    let amount = f64::from(effect.amount.unwrap_or(0.2));
    let scale = f64::from(effect.scale.unwrap_or(1.0));
    let width = source.width as usize;
    draw_canvas_image_data_pass(dest, source, &mut |data, pixel_count| {
        let height = ((pixel_count as f64 / width.max(1) as f64) + 0.5)
            .floor()
            .max(1.0) as usize;
        let snapshot = data.to_vec();
        let (w, h) = (width as f64, height as f64);
        for y in 0..height {
            for x in 0..width {
                let out = (y * width + x) * 4;
                let centered_x = ((x as f64 + 0.5) / w - 0.5) / scale;
                let centered_y = ((y as f64 + 0.5) / h - 0.5) / scale;
                let factor = 1.0 + amount * (centered_x * centered_x + centered_y * centered_y);
                let u = centered_x * factor + 0.5;
                let v = centered_y * factor + 0.5;
                if !(0.0..=1.0).contains(&u) || !(0.0..=1.0).contains(&v) {
                    data[out..out + 4].copy_from_slice(&[0, 0, 0, 255]);
                    continue;
                }
                let sample_x = u * w - 0.5;
                let sample_y = v * h - 0.5;
                let x0 = sample_x.floor();
                let y0 = sample_y.floor();
                let fx = sample_x - x0;
                let fy = sample_y - y0;
                let clamp_x = |value: f64| value.clamp(0.0, w - 1.0) as usize;
                let clamp_y = |value: f64| value.clamp(0.0, h - 1.0) as usize;
                let (cx0, cx1) = (clamp_x(x0), clamp_x(x0 + 1.0));
                let (cy0, cy1) = (clamp_y(y0), clamp_y(y0 + 1.0));
                let top_left = (cy0 * width + cx0) * 4;
                let top_right = (cy0 * width + cx1) * 4;
                let bottom_left = (cy1 * width + cx0) * 4;
                let bottom_right = (cy1 * width + cx1) * 4;
                for channel in 0..4 {
                    let sample = |at: usize| f64::from(snapshot[at + channel]);
                    let top = sample(top_left) * (1.0 - fx) + sample(top_right) * fx;
                    let bottom = sample(bottom_left) * (1.0 - fx) + sample(bottom_right) * fx;
                    data[out + channel] = (top * (1.0 - fy) + bottom * fy + 0.5).floor() as u8;
                }
            }
        }
    });
}

pub fn canvas_lens_distortion_effect_runner(
    ctx: &mut CanvasEffectContext<'_>,
    effect: &dyn Effect,
) {
    let Some(effect) = effect.as_any().downcast_ref::<LensDistortionEffect>() else {
        return;
    };
    apply_lens_distortion_effect_to_canvas(
        &ctx.source.read().unwrap_or_else(PoisonError::into_inner),
        &ctx.dest.read().unwrap_or_else(PoisonError::into_inner),
        effect,
    );
}

pub fn register_canvas_lens_distortion_effect(state: &mut CanvasRenderState) {
    register_canvas_effect(
        state,
        "LensDistortionEffect",
        canvas_lens_distortion_effect_runner,
    );
}
