//! flight-compiler: target-native

//! Posterize: floor each channel to `levels` steps with the GL and WGPU expression
//! `floor(c * levels) / (levels - 1)` exactly, per pixel, since no CSS filter expresses a step
//! function. The byte converts to the float domain, quantizes there and rounds back once, with the
//! shader's clamp: quantizing bytes directly would round twice, and a step function amplifies a
//! half-level difference into a whole band moving.

// flight-lint: allow-file(contract-vocabulary) D17 the recipe reads and writes scene2d-canvas targets through the host Canvas 2D context
// flight-lint: allow-file(f64) D1: image-data arithmetic is the TS Number lane the per-pixel pass computes in before its clamped byte store

use std::sync::PoisonError;

use flight_effects::{Effect, PosterizeEffect};
use flight_scene2d_canvas::{CanvasRenderState, CanvasRenderTarget};

use crate::canvas_effect_compositing::draw_canvas_image_data_pass;
use crate::canvas_effect_registry::register_canvas_effect;
use crate::types::CanvasEffectContext;

/// Writes `source` posterized by `effect` into `dest` (TS `applyPosterizeEffectToCanvas`).
pub fn apply_posterize_effect_to_canvas(
    source: &CanvasRenderTarget,
    dest: &CanvasRenderTarget,
    effect: &PosterizeEffect,
) {
    let levels = f64::from(effect.levels.unwrap_or(8.0).max(2.0));
    draw_canvas_image_data_pass(dest, source, &mut |data, pixel_count| {
        for pixel in 0..pixel_count {
            let at = pixel * 4;
            for channel in 0..3 {
                let value = f64::from(data[at + channel]) / 255.0;
                let quantised = (value * levels).floor() / (levels - 1.0);
                data[at + channel] = (quantised.clamp(0.0, 1.0) * 255.0).round() as u8;
            }
        }
    });
}

pub fn canvas_posterize_effect_runner(ctx: &mut CanvasEffectContext<'_>, effect: &dyn Effect) {
    let Some(effect) = effect.as_any().downcast_ref::<PosterizeEffect>() else {
        return;
    };
    apply_posterize_effect_to_canvas(
        &ctx.source.read().unwrap_or_else(PoisonError::into_inner),
        &ctx.dest.read().unwrap_or_else(PoisonError::into_inner),
        effect,
    );
}

pub fn register_canvas_posterize_effect(state: &mut CanvasRenderState) {
    register_canvas_effect(state, "PosterizeEffect", canvas_posterize_effect_runner);
}
