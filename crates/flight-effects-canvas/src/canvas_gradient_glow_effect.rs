//! flight-compiler: target-native

// flight-lint: allow-file(contract-vocabulary) D17 the recipe draws scene2d-canvas targets through the host Canvas 2D context and borrows pooled scratch targets
// flight-lint: allow-file(f64) D1: blur radii, offsets and ramp positions are the TS Number lane the Canvas 2D context carries

//! Gradient glow: blur the silhouette, color every pixel by looking its blurred alpha up in a
//! colors/alphas/ratios ramp, and composite the result under the source. Indexing by the blurred
//! alpha is what makes it a gradient glow rather than a tinted one: the color sweeps along the ramp
//! as the glow falls off, the low end painting the faint fringe and the high end the bright rim.

use std::sync::PoisonError;

use flight_effects::{Effect, EffectSourceMode, GradientGlowEffect};
use flight_scene2d_canvas::{CanvasRenderState, CanvasRenderTarget, CanvasRenderTargetPool};

use crate::canvas_effect_compositing::{draw_canvas_effect_pass, get_canvas_blur_filter};
use crate::canvas_effect_registry::register_canvas_effect;
use crate::canvas_effect_state::{
    acquire_canvas_render_target, get_canvas_effect_source_pool, release_canvas_render_target,
};
use crate::canvas_gradient_ramp::{apply_canvas_gradient_ramp_lookup, build_canvas_gradient_ramp};
use crate::canvas_source_mode_compositing::{clear_canvas_target, composite_canvas_image};
use crate::types::CanvasEffectContext;

/// Writes `source` with `effect`'s gradient glow into `dest` (TS
/// `applyGradientGlowEffectToCanvas`), borrowing scratch targets from `pool`, or from a pool over
/// the host that lent `source` when `pool` is `None`.
pub fn apply_gradient_glow_effect_to_canvas(
    source: &CanvasRenderTarget,
    dest: &CanvasRenderTarget,
    pool: Option<&mut CanvasRenderTargetPool>,
    effect: &GradientGlowEffect,
) {
    let mut owned = None;
    let pool = get_canvas_effect_source_pool(pool, source, &mut owned);
    let width = f64::from(source.width);
    let height = f64::from(source.height);
    let blurred = acquire_canvas_render_target(pool, width, height);
    let glow = acquire_canvas_render_target(pool, width, height);
    {
        let blurred = blurred.read().unwrap_or_else(PoisonError::into_inner);
        let glow = glow.read().unwrap_or_else(PoisonError::into_inner);
        let strength = effect.strength.unwrap_or(1.0);
        let glow_passes = strength.floor().max(1.0) as u32;
        let blur = ((effect.blur_x.unwrap_or(6.0) + effect.blur_y.unwrap_or(6.0)) / 2.0).max(0.0);
        let ramp = build_canvas_gradient_ramp(&effect.colors, &effect.alphas, &effect.ratios);

        draw_canvas_effect_pass(&blurred, source, &get_canvas_blur_filter(blur), None);
        apply_canvas_gradient_ramp_lookup(&glow, &blurred, &ramp, None, None);

        clear_canvas_target(dest);
        // An outer effect: the glow goes down first so the shape occludes what falls under it.
        for _ in 0..glow_passes {
            composite_canvas_image(dest, &glow, 0.0, 0.0, None);
        }
        if effect.source_mode.unwrap_or_default() != EffectSourceMode::Hide {
            composite_canvas_image(dest, source, 0.0, 0.0, None);
        }
    }
    release_canvas_render_target(pool, &glow);
    release_canvas_render_target(pool, &blurred);
}

pub fn canvas_gradient_glow_effect_runner(ctx: &mut CanvasEffectContext<'_>, effect: &dyn Effect) {
    let Some(effect) = effect.as_any().downcast_ref::<GradientGlowEffect>() else {
        return;
    };
    apply_gradient_glow_effect_to_canvas(
        &ctx.source.read().unwrap_or_else(PoisonError::into_inner),
        &ctx.dest.read().unwrap_or_else(PoisonError::into_inner),
        Some(ctx.pool),
        effect,
    );
}

pub fn register_canvas_gradient_glow_effect(state: &mut CanvasRenderState) {
    register_canvas_effect(
        state,
        "GradientGlowEffect",
        canvas_gradient_glow_effect_runner,
    );
}
