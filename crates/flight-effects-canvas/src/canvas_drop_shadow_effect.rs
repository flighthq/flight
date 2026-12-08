//! flight-compiler: target-native

// flight-lint: allow-file(contract-vocabulary) D17 the recipe draws scene2d-canvas targets through the host Canvas 2D context and borrows pooled scratch targets
// flight-lint: allow-file(f64) D1: blur radii and offsets are the TS Number device-pixel lane the Canvas 2D context carries

//! Drop shadow: tint the source silhouette, blur it, offset it by angle and distance, then apply
//! the source mode. Source mode `Draw` with an isotropic blur keeps the CSS `drop-shadow()` fast
//! path; `Hide` and `Knockout` composite explicitly, since CSS `drop-shadow()` always draws the
//! source too.

use std::sync::PoisonError;

use flight_effects::{DropShadowEffect, Effect};
use flight_scene2d_canvas::{CanvasRenderState, CanvasRenderTarget, CanvasRenderTargetPool};

use crate::canvas_effect_compositing::{draw_canvas_effect_pass, get_canvas_blur_filter};
use crate::canvas_effect_drop_shadow_css::compute_drop_shadow_effect_css;
use crate::canvas_effect_registry::register_canvas_effect;
use crate::canvas_effect_state::{
    acquire_canvas_render_target, get_canvas_effect_source_pool, release_canvas_render_target,
};
use crate::canvas_source_mode_compositing::{
    clear_canvas_target, composite_canvas_image, composite_canvas_source_mode,
    draw_canvas_tinted_alpha_mask,
};
use crate::types::CanvasEffectContext;

/// Writes `source` with `effect`'s drop shadow into `dest` (TS `applyDropShadowEffectToCanvas`).
/// The explicit path borrows its scratch targets from `pool`, or from a pool over the host that
/// lent `source` when `pool` is `None`.
pub fn apply_drop_shadow_effect_to_canvas(
    source: &CanvasRenderTarget,
    dest: &CanvasRenderTarget,
    pool: Option<&mut CanvasRenderTargetPool>,
    effect: &DropShadowEffect,
) {
    if let Some(css) = compute_drop_shadow_effect_css(effect) {
        draw_canvas_effect_pass(dest, source, &css, None);
        return;
    }
    let mut owned = None;
    let pool = get_canvas_effect_source_pool(pool, source, &mut owned);
    let width = f64::from(source.width);
    let height = f64::from(source.height);
    let mask = acquire_canvas_render_target(pool, width, height);
    let blurred = acquire_canvas_render_target(pool, width, height);
    {
        let mask = mask.read().unwrap_or_else(PoisonError::into_inner);
        let blurred = blurred.read().unwrap_or_else(PoisonError::into_inner);
        let angle = effect.angle.unwrap_or(45.0) * std::f64::consts::PI / 180.0;
        let distance = effect.distance.unwrap_or(4.0);
        let dx = angle.cos() * distance;
        let dy = angle.sin() * distance;
        let strength = effect.strength.unwrap_or(1.0);
        let shadow_passes = strength.floor().max(1.0) as u32;
        let blur = ((effect.blur_x.unwrap_or(4.0) + effect.blur_y.unwrap_or(4.0)) / 2.0).max(0.0);

        draw_canvas_tinted_alpha_mask(
            &mask,
            source,
            effect.color.unwrap_or(0x000000ff),
            effect.alpha.unwrap_or(1.0),
            strength.min(1.0),
        );
        draw_canvas_effect_pass(&blurred, &mask, &get_canvas_blur_filter(blur), None);
        clear_canvas_target(dest);
        for _ in 0..shadow_passes {
            composite_canvas_image(dest, &blurred, dx, dy, None);
        }
        composite_canvas_source_mode(dest, source, effect.source_mode.unwrap_or_default());
    }
    release_canvas_render_target(pool, &mask);
    release_canvas_render_target(pool, &blurred);
}

pub fn canvas_drop_shadow_effect_runner(ctx: &mut CanvasEffectContext<'_>, effect: &dyn Effect) {
    let Some(effect) = effect.as_any().downcast_ref::<DropShadowEffect>() else {
        return;
    };
    apply_drop_shadow_effect_to_canvas(
        &ctx.source.read().unwrap_or_else(PoisonError::into_inner),
        &ctx.dest.read().unwrap_or_else(PoisonError::into_inner),
        Some(ctx.pool),
        effect,
    );
}

pub fn register_canvas_drop_shadow_effect(state: &mut CanvasRenderState) {
    register_canvas_effect(state, "DropShadowEffect", canvas_drop_shadow_effect_runner);
}
