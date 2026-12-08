//! flight-compiler: target-native

// flight-lint: allow-file(contract-vocabulary) D17 the recipe draws scene2d-canvas targets through the host Canvas 2D context and borrows pooled scratch targets
// flight-lint: allow-file(f64) D1: blur radii, offsets and ramp positions are the TS Number lane the Canvas 2D context carries

//! Gradient bevel: the plain bevel's lit and unlit edge band, colored from a colors/alphas/ratios
//! ramp instead of two flat colors. The ramp is signed: GL encodes the bevel gradient into 0..1
//! with 0.5 neutral, so the shadow edge reads the ramp's low half and the highlight edge its high
//! half. Here the highlight side indexes from the midpoint up (bias 0.5, scale +0.5) and the shadow
//! side from the midpoint down (bias 0.5, scale -0.5). The band carries the plain bevel's knockout
//! departure from GL.

use std::sync::PoisonError;

use flight_effects::{Effect, EffectSourceMode, GradientBevelEffect};
use flight_scene2d_canvas::{CanvasRenderState, CanvasRenderTarget, CanvasRenderTargetPool};

use crate::canvas_bevel_effect::clip_canvas_bevel_band;
use crate::canvas_effect_compositing::{draw_canvas_effect_pass, get_canvas_blur_filter};
use crate::canvas_effect_registry::register_canvas_effect;
use crate::canvas_effect_state::{
    acquire_canvas_render_target, get_canvas_effect_source_pool, release_canvas_render_target,
};
use crate::canvas_gradient_ramp::{apply_canvas_gradient_ramp_lookup, build_canvas_gradient_ramp};
use crate::canvas_source_mode_compositing::{clear_canvas_target, composite_canvas_image};
use crate::types::CanvasEffectContext;

/// Writes `source` with `effect`'s gradient bevel into `dest` (TS
/// `applyGradientBevelEffectToCanvas`), borrowing scratch targets from `pool`, or from a pool over
/// the host that lent `source` when `pool` is `None`.
pub fn apply_gradient_bevel_effect_to_canvas(
    source: &CanvasRenderTarget,
    dest: &CanvasRenderTarget,
    pool: Option<&mut CanvasRenderTargetPool>,
    effect: &GradientBevelEffect,
) {
    let mut owned = None;
    let pool = get_canvas_effect_source_pool(pool, source, &mut owned);
    let width = f64::from(source.width);
    let height = f64::from(source.height);
    let blurred = acquire_canvas_render_target(pool, width, height);
    let lit = acquire_canvas_render_target(pool, width, height);
    let shade = acquire_canvas_render_target(pool, width, height);
    let side = acquire_canvas_render_target(pool, width, height);
    let ramped = acquire_canvas_render_target(pool, width, height);
    let band = acquire_canvas_render_target(pool, width, height);
    {
        let blurred = blurred.read().unwrap_or_else(PoisonError::into_inner);
        let lit = lit.read().unwrap_or_else(PoisonError::into_inner);
        let shade = shade.read().unwrap_or_else(PoisonError::into_inner);
        let side = side.read().unwrap_or_else(PoisonError::into_inner);
        let ramped = ramped.read().unwrap_or_else(PoisonError::into_inner);
        let band = band.read().unwrap_or_else(PoisonError::into_inner);
        let blur = ((effect.blur_x.unwrap_or(4.0) + effect.blur_y.unwrap_or(4.0)) / 2.0).max(0.0);
        let angle = effect.angle.unwrap_or(45.0) * std::f64::consts::PI / 180.0;
        let distance = effect.distance.unwrap_or(4.0);
        let offset_x = angle.cos() * distance;
        let offset_y = angle.sin() * distance;
        let strength = f64::from(effect.strength.unwrap_or(1.0).min(1.0));
        let ramp = build_canvas_gradient_ramp(&effect.colors, &effect.alphas, &effect.ratios);

        draw_canvas_effect_pass(&blurred, source, &get_canvas_blur_filter(blur), None);
        clear_canvas_target(&lit);
        composite_canvas_image(&lit, &blurred, -offset_x, -offset_y, None);
        clear_canvas_target(&shade);
        composite_canvas_image(&shade, &blurred, offset_x, offset_y, None);

        clear_canvas_target(&band);
        clear_canvas_target(&side);
        composite_canvas_image(&side, &lit, 0.0, 0.0, None);
        composite_canvas_image(&side, &shade, 0.0, 0.0, Some("destination-out"));
        apply_canvas_gradient_ramp_lookup(&ramped, &side, &ramp, Some(0.5), Some(0.5 * strength));
        composite_canvas_image(&band, &ramped, 0.0, 0.0, None);

        clear_canvas_target(&side);
        composite_canvas_image(&side, &shade, 0.0, 0.0, None);
        composite_canvas_image(&side, &lit, 0.0, 0.0, Some("destination-out"));
        apply_canvas_gradient_ramp_lookup(&ramped, &side, &ramp, Some(0.5), Some(-0.5 * strength));
        composite_canvas_image(&band, &ramped, 0.0, 0.0, None);

        clip_canvas_bevel_band(&band, source, effect.bevel_type);

        clear_canvas_target(dest);
        if effect.source_mode.unwrap_or_default() != EffectSourceMode::Hide {
            composite_canvas_image(dest, source, 0.0, 0.0, None);
        }
        composite_canvas_image(dest, &band, 0.0, 0.0, None);
    }
    release_canvas_render_target(pool, &band);
    release_canvas_render_target(pool, &ramped);
    release_canvas_render_target(pool, &side);
    release_canvas_render_target(pool, &shade);
    release_canvas_render_target(pool, &lit);
    release_canvas_render_target(pool, &blurred);
}

pub fn canvas_gradient_bevel_effect_runner(ctx: &mut CanvasEffectContext<'_>, effect: &dyn Effect) {
    let Some(effect) = effect.as_any().downcast_ref::<GradientBevelEffect>() else {
        return;
    };
    apply_gradient_bevel_effect_to_canvas(
        &ctx.source.read().unwrap_or_else(PoisonError::into_inner),
        &ctx.dest.read().unwrap_or_else(PoisonError::into_inner),
        Some(ctx.pool),
        effect,
    );
}

pub fn register_canvas_gradient_bevel_effect(state: &mut CanvasRenderState) {
    register_canvas_effect(
        state,
        "GradientBevelEffect",
        canvas_gradient_bevel_effect_runner,
    );
}
