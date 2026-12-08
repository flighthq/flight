//! flight-compiler: target-native

// flight-lint: allow-file(contract-vocabulary) D17 the recipe draws scene2d-canvas targets through the host Canvas 2D context and borrows pooled scratch targets
// flight-lint: allow-file(f64) D1: blur radii and offsets are the TS Number device-pixel lane the Canvas 2D context carries

//! Inner glow: tint the inverted silhouette, blur it inward across the boundary, clip it back to
//! the source alpha, then draw it over the source — the GL pass step for step. The inversion is the
//! whole idea: the glow starts outside the shape, so the blur carries it inward from the edge and the
//! clip discards whatever never made it inside. There is no CSS fast path: `drop-shadow()` blurs the
//! silhouette outward, which is this effect's complement. An inner glow sits on the shape, so the
//! source goes down first and the glow over it.

use std::sync::PoisonError;

use flight_effects::{Effect, InnerEffectSourceMode, InnerGlowEffect};
use flight_scene2d_canvas::{CanvasRenderState, CanvasRenderTarget, CanvasRenderTargetPool};

use crate::canvas_effect_compositing::{draw_canvas_effect_pass, get_canvas_blur_filter};
use crate::canvas_effect_registry::register_canvas_effect;
use crate::canvas_effect_state::{
    acquire_canvas_render_target, get_canvas_effect_source_pool, release_canvas_render_target,
};
use crate::canvas_source_mode_compositing::{
    clear_canvas_target, composite_canvas_image, draw_canvas_inverted_tinted_alpha_mask,
};
use crate::types::CanvasEffectContext;

/// Writes `source` with `effect`'s inner glow into `dest` (TS `applyInnerGlowEffectToCanvas`),
/// borrowing scratch targets from `pool`, or from a pool over the host that lent `source` when
/// `pool` is `None`.
pub fn apply_inner_glow_effect_to_canvas(
    source: &CanvasRenderTarget,
    dest: &CanvasRenderTarget,
    pool: Option<&mut CanvasRenderTargetPool>,
    effect: &InnerGlowEffect,
) {
    let mut owned = None;
    let pool = get_canvas_effect_source_pool(pool, source, &mut owned);
    let width = f64::from(source.width);
    let height = f64::from(source.height);
    let mask = acquire_canvas_render_target(pool, width, height);
    let glow = acquire_canvas_render_target(pool, width, height);
    {
        let mask = mask.read().unwrap_or_else(PoisonError::into_inner);
        let glow = glow.read().unwrap_or_else(PoisonError::into_inner);
        let strength = effect.strength.unwrap_or(1.0);
        let glow_passes = strength.floor().max(1.0) as u32;
        let blur = ((effect.blur_x.unwrap_or(6.0) + effect.blur_y.unwrap_or(6.0)) / 2.0).max(0.0);

        draw_canvas_inverted_tinted_alpha_mask(
            &mask,
            source,
            effect.color.unwrap_or(0xffffffff),
            effect.alpha.unwrap_or(1.0),
            strength.min(1.0),
            0.0,
            0.0,
        );
        draw_canvas_effect_pass(&glow, &mask, &get_canvas_blur_filter(blur), None);
        // Clip to the source alpha; without it the blurred inversion still covers the exterior.
        composite_canvas_image(&glow, source, 0.0, 0.0, Some("destination-in"));

        clear_canvas_target(dest);
        // `Hide` keeps only the glow. Inner effects have no knockout: knocking the shape out of an
        // effect drawn inside it would erase the effect too.
        if effect.source_mode.unwrap_or_default() != InnerEffectSourceMode::Hide {
            composite_canvas_image(dest, source, 0.0, 0.0, None);
        }
        for _ in 0..glow_passes {
            composite_canvas_image(dest, &glow, 0.0, 0.0, None);
        }
    }
    release_canvas_render_target(pool, &mask);
    release_canvas_render_target(pool, &glow);
}

pub fn canvas_inner_glow_effect_runner(ctx: &mut CanvasEffectContext<'_>, effect: &dyn Effect) {
    let Some(effect) = effect.as_any().downcast_ref::<InnerGlowEffect>() else {
        return;
    };
    apply_inner_glow_effect_to_canvas(
        &ctx.source.read().unwrap_or_else(PoisonError::into_inner),
        &ctx.dest.read().unwrap_or_else(PoisonError::into_inner),
        Some(ctx.pool),
        effect,
    );
}

pub fn register_canvas_inner_glow_effect(state: &mut CanvasRenderState) {
    register_canvas_effect(state, "InnerGlowEffect", canvas_inner_glow_effect_runner);
}
