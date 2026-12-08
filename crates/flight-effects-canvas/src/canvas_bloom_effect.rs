//! flight-compiler: target-native

// flight-lint: allow-file(contract-vocabulary) D17 the recipe draws scene2d-canvas targets through the host Canvas 2D context
// flight-lint: allow-file(f64) D1: per-pixel arithmetic, sample positions and extents are the TS Number lane the Canvas 2D context carries

//! Bloom: bright pass, blur the bright branch, add it back — the GL and WGPU recipe term for term.
//! The bright pass gates on luminance, `step(threshold, dot(rgb, (0.2126, 0.7152, 0.0722)))`, so a
//! color with a dim channel survives whole rather than losing that channel, which a per-channel CSS
//! filter cannot do. The composite is `scene + bloom * intensity`, computed per pixel, because global
//! alpha is clamped to 1 and could not express an intensity above it. The blur between them stays a
//! CSS blur: a blur is spatial and per-channel, where the filter and the shader already agree.

use std::sync::PoisonError;

use flight_effects::{BloomEffect, Effect, compute_bloom_blur_radius};
use flight_scene2d_canvas::{CanvasRenderState, CanvasRenderTarget, CanvasRenderTargetPool};

use crate::canvas_color_matrix_pass::clamp_canvas_image_byte;
use crate::canvas_effect_compositing::{
    draw_canvas_effect_pass, draw_canvas_image_data_pass, get_canvas_blur_filter,
};
use crate::canvas_effect_registry::register_canvas_effect;
use crate::canvas_effect_state::{acquire_canvas_render_target, release_canvas_render_target};
use crate::types::CanvasEffectContext;

/// Writes `source` with `effect`'s bloom into `dest`, borrowing two scratch targets from `pool` (TS
/// `applyBloomEffectToCanvas`).
pub fn apply_bloom_effect_to_canvas(
    source: &CanvasRenderTarget,
    dest: &CanvasRenderTarget,
    pool: &mut CanvasRenderTargetPool,
    effect: &BloomEffect,
) {
    let threshold = f64::from(effect.threshold.unwrap_or(0.8));
    let intensity = f64::from(effect.intensity.unwrap_or(1.0));
    let radius = compute_bloom_blur_radius(effect);
    let width = f64::from(source.width);
    let height = f64::from(source.height);
    let bright = acquire_canvas_render_target(pool, width, height);
    let blurred = acquire_canvas_render_target(pool, width, height);
    {
        let bright = bright.read().unwrap_or_else(PoisonError::into_inner);
        let blurred = blurred.read().unwrap_or_else(PoisonError::into_inner);
        // Keep a pixel whole when its luminance clears the threshold, and zero its color otherwise.
        draw_canvas_image_data_pass(&bright, source, &mut |data, pixel_count| {
            for pixel in 0..pixel_count {
                let at = pixel * 4;
                let luminance = (0.2126 * f64::from(data[at])
                    + 0.7152 * f64::from(data[at + 1])
                    + 0.0722 * f64::from(data[at + 2]))
                    / 255.0;
                if luminance >= threshold {
                    continue;
                }
                data[at] = 0;
                data[at + 1] = 0;
                data[at + 2] = 0;
            }
        });
        draw_canvas_effect_pass(&blurred, &bright, &get_canvas_blur_filter(radius), None);

        // `scene + bloom * intensity`; alpha stays the scene's, as the shader writes `scene.a`.
        draw_canvas_effect_pass(dest, source, "none", None);
        let mut bloom = Vec::new();
        if !blurred
            .context
            .handle
            .get_image_data(&mut bloom, 0, 0, blurred.width, blurred.height)
        {
            bloom.clear();
        }
        draw_canvas_image_data_pass(dest, dest, &mut |data, pixel_count| {
            if bloom.len() < pixel_count * 4 {
                return;
            }
            for pixel in 0..pixel_count {
                let at = pixel * 4;
                for channel in at..at + 3 {
                    data[channel] = clamp_canvas_image_byte(
                        f64::from(data[channel]) + f64::from(bloom[channel]) * intensity,
                    );
                }
            }
        });
    }
    release_canvas_render_target(pool, &bright);
    release_canvas_render_target(pool, &blurred);
}

pub fn canvas_bloom_effect_runner(ctx: &mut CanvasEffectContext<'_>, effect: &dyn Effect) {
    let Some(effect) = effect.as_any().downcast_ref::<BloomEffect>() else {
        return;
    };
    apply_bloom_effect_to_canvas(
        &ctx.source.read().unwrap_or_else(PoisonError::into_inner),
        &ctx.dest.read().unwrap_or_else(PoisonError::into_inner),
        ctx.pool,
        effect,
    );
}

pub fn register_canvas_bloom_effect(state: &mut CanvasRenderState) {
    register_canvas_effect(state, "BloomEffect", canvas_bloom_effect_runner);
}
