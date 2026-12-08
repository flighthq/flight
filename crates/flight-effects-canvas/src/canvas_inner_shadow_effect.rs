//! flight-compiler: target-native

// flight-lint: allow-file(contract-vocabulary) D17 the recipe draws scene2d-canvas targets through the host Canvas 2D context and borrows pooled scratch targets
// flight-lint: allow-file(f64) D1: blur radii and offsets are the TS Number device-pixel lane the Canvas 2D context carries

//! Inner shadow: tint the inverted silhouette, blur it, shift it by angle and distance, clip it back
//! to the source alpha, then draw it over the source. It is the inner glow plus the shift, which
//! gives the shadow its direction: more of the blurred inversion survives the clip on one side. As
//! on GL the blur comes first and the offset second; offsetting before blurring would smear the
//! shadow symmetrically around the shifted edge. `angle` is in degrees, converted here.

use std::sync::PoisonError;

use flight_effects::{Effect, InnerEffectSourceMode, InnerShadowEffect};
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

/// Writes `source` with `effect`'s inner shadow into `dest` (TS `applyInnerShadowEffectToCanvas`),
/// borrowing scratch targets from `pool`, or from a pool over the host that lent `source` when
/// `pool` is `None`.
pub fn apply_inner_shadow_effect_to_canvas(
    source: &CanvasRenderTarget,
    dest: &CanvasRenderTarget,
    pool: Option<&mut CanvasRenderTargetPool>,
    effect: &InnerShadowEffect,
) {
    let mut owned = None;
    let pool = get_canvas_effect_source_pool(pool, source, &mut owned);
    let width = f64::from(source.width);
    let height = f64::from(source.height);
    let mask = acquire_canvas_render_target(pool, width, height);
    let blurred = acquire_canvas_render_target(pool, width, height);
    let shadow = acquire_canvas_render_target(pool, width, height);
    {
        let mask = mask.read().unwrap_or_else(PoisonError::into_inner);
        let blurred = blurred.read().unwrap_or_else(PoisonError::into_inner);
        let shadow = shadow.read().unwrap_or_else(PoisonError::into_inner);
        let strength = effect.strength.unwrap_or(1.0);
        let shadow_passes = strength.floor().max(1.0) as u32;
        let blur = ((effect.blur_x.unwrap_or(4.0) + effect.blur_y.unwrap_or(4.0)) / 2.0).max(0.0);
        let angle = effect.angle.unwrap_or(45.0) * std::f64::consts::PI / 180.0;
        let distance = effect.distance.unwrap_or(4.0);
        let offset_x = angle.cos() * distance;
        let offset_y = angle.sin() * distance;

        draw_canvas_inverted_tinted_alpha_mask(
            &mask,
            source,
            effect.color.unwrap_or(0x000000ff),
            effect.alpha.unwrap_or(1.0),
            strength.min(1.0),
            0.0,
            0.0,
        );
        draw_canvas_effect_pass(&blurred, &mask, &get_canvas_blur_filter(blur), None);
        // The offset is its own pass into a cleared target: drawing a target onto itself at an
        // offset would read pixels it is writing.
        clear_canvas_target(&shadow);
        composite_canvas_image(&shadow, &blurred, offset_x, offset_y, None);
        composite_canvas_image(&shadow, source, 0.0, 0.0, Some("destination-in"));

        clear_canvas_target(dest);
        if effect.source_mode.unwrap_or_default() != InnerEffectSourceMode::Hide {
            composite_canvas_image(dest, source, 0.0, 0.0, None);
        }
        for _ in 0..shadow_passes {
            composite_canvas_image(dest, &shadow, 0.0, 0.0, None);
        }
    }
    release_canvas_render_target(pool, &mask);
    release_canvas_render_target(pool, &blurred);
    release_canvas_render_target(pool, &shadow);
}

pub fn canvas_inner_shadow_effect_runner(ctx: &mut CanvasEffectContext<'_>, effect: &dyn Effect) {
    let Some(effect) = effect.as_any().downcast_ref::<InnerShadowEffect>() else {
        return;
    };
    apply_inner_shadow_effect_to_canvas(
        &ctx.source.read().unwrap_or_else(PoisonError::into_inner),
        &ctx.dest.read().unwrap_or_else(PoisonError::into_inner),
        Some(ctx.pool),
        effect,
    );
}

pub fn register_canvas_inner_shadow_effect(state: &mut CanvasRenderState) {
    register_canvas_effect(
        state,
        "InnerShadowEffect",
        canvas_inner_shadow_effect_runner,
    );
}
