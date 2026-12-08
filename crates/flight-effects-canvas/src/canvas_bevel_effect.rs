//! flight-compiler: target-native

// flight-lint: allow-file(contract-vocabulary) D17 the recipe draws scene2d-canvas targets through the host Canvas 2D context and borrows pooled scratch targets
// flight-lint: allow-file(f64) D1: blur radii, offsets and ramp positions are the TS Number lane the Canvas 2D context carries

//! Bevel: light the edge from one direction by differencing two offset copies of the blurred
//! silhouette, tint the lit side with the highlight color and the unlit side with the shadow color,
//! clip the band by `bevel_type`, and draw it over the source.
//!
//! This differs from the GL pass on purpose. GL computes a signed gradient per pixel and picks the
//! color by its sign; Canvas 2D has no per-fragment subtraction, since `destination-out` is a
//! multiplicative knockout. So each side is "the copy shifted toward the light, with the copy
//! shifted away knocked out of it": the same band in the same place with a slightly softer falloff
//! where the copies overlap. Matching GL exactly would need a per-frame image-data round trip.
//! `strength` scales the band's alpha, as it scales the gradient magnitude on GL.

use std::sync::PoisonError;

use flight_effects::{BevelEffect, BevelType, Effect, EffectSourceMode};
use flight_scene2d_canvas::{CanvasRenderState, CanvasRenderTarget, CanvasRenderTargetPool};

use crate::canvas_effect_compositing::{draw_canvas_effect_pass, get_canvas_blur_filter};
use crate::canvas_effect_registry::register_canvas_effect;
use crate::canvas_effect_state::{
    acquire_canvas_render_target, get_canvas_effect_source_pool, release_canvas_render_target,
};
use crate::canvas_source_mode_compositing::{
    clear_canvas_target, composite_canvas_image, draw_canvas_tinted_alpha_mask,
};
use crate::types::CanvasEffectContext;

/// Writes `source` with `effect`'s bevel into `dest` (TS `applyBevelEffectToCanvas`), borrowing
/// scratch targets from `pool`, or from a pool over the host that lent `source` when `pool` is
/// `None`.
pub fn apply_bevel_effect_to_canvas(
    source: &CanvasRenderTarget,
    dest: &CanvasRenderTarget,
    pool: Option<&mut CanvasRenderTargetPool>,
    effect: &BevelEffect,
) {
    let mut owned = None;
    let pool = get_canvas_effect_source_pool(pool, source, &mut owned);
    let width = f64::from(source.width);
    let height = f64::from(source.height);
    let blurred = acquire_canvas_render_target(pool, width, height);
    let lit = acquire_canvas_render_target(pool, width, height);
    let shade = acquire_canvas_render_target(pool, width, height);
    let side = acquire_canvas_render_target(pool, width, height);
    let tinted = acquire_canvas_render_target(pool, width, height);
    let band = acquire_canvas_render_target(pool, width, height);
    {
        let blurred = blurred.read().unwrap_or_else(PoisonError::into_inner);
        let lit = lit.read().unwrap_or_else(PoisonError::into_inner);
        let shade = shade.read().unwrap_or_else(PoisonError::into_inner);
        let side = side.read().unwrap_or_else(PoisonError::into_inner);
        let tinted = tinted.read().unwrap_or_else(PoisonError::into_inner);
        let band = band.read().unwrap_or_else(PoisonError::into_inner);
        let strength = effect.strength.unwrap_or(1.0).min(1.0);
        let blur = ((effect.blur_x.unwrap_or(4.0) + effect.blur_y.unwrap_or(4.0)) / 2.0).max(0.0);
        let angle = effect.angle.unwrap_or(45.0) * std::f64::consts::PI / 180.0;
        let distance = effect.distance.unwrap_or(4.0);
        let offset_x = angle.cos() * distance;
        let offset_y = angle.sin() * distance;

        draw_canvas_effect_pass(&blurred, source, &get_canvas_blur_filter(blur), None);
        // `lit` shifts toward the light and `shade` away from it, so the region one covers and the
        // other does not is the edge band facing that direction.
        clear_canvas_target(&lit);
        composite_canvas_image(&lit, &blurred, -offset_x, -offset_y, None);
        clear_canvas_target(&shade);
        composite_canvas_image(&shade, &blurred, offset_x, offset_y, None);

        clear_canvas_target(&band);
        // Each side is built in `side` and tinted into `tinted`, so neither offset copy is written
        // over while the other side still reads it. The knockout precedes the tint, or the band
        // would cover the whole offset silhouette rather than its edge.
        clear_canvas_target(&side);
        composite_canvas_image(&side, &lit, 0.0, 0.0, None);
        composite_canvas_image(&side, &shade, 0.0, 0.0, Some("destination-out"));
        draw_canvas_tinted_alpha_mask(
            &tinted,
            &side,
            effect.highlight_color.unwrap_or(0xffffffff),
            effect.highlight_alpha.unwrap_or(1.0),
            strength,
        );
        composite_canvas_image(&band, &tinted, 0.0, 0.0, None);

        clear_canvas_target(&side);
        composite_canvas_image(&side, &shade, 0.0, 0.0, None);
        composite_canvas_image(&side, &lit, 0.0, 0.0, Some("destination-out"));
        draw_canvas_tinted_alpha_mask(
            &tinted,
            &side,
            effect.shadow_color.unwrap_or(0x000000ff),
            effect.shadow_alpha.unwrap_or(1.0),
            strength,
        );
        composite_canvas_image(&band, &tinted, 0.0, 0.0, None);

        clip_canvas_bevel_band(&band, source, effect.bevel_type);

        clear_canvas_target(dest);
        if effect.source_mode.unwrap_or_default() != EffectSourceMode::Hide {
            composite_canvas_image(dest, source, 0.0, 0.0, None);
        }
        composite_canvas_image(dest, &band, 0.0, 0.0, None);
    }
    release_canvas_render_target(pool, &band);
    release_canvas_render_target(pool, &tinted);
    release_canvas_render_target(pool, &side);
    release_canvas_render_target(pool, &shade);
    release_canvas_render_target(pool, &lit);
    release_canvas_render_target(pool, &blurred);
}

pub fn canvas_bevel_effect_runner(ctx: &mut CanvasEffectContext<'_>, effect: &dyn Effect) {
    let Some(effect) = effect.as_any().downcast_ref::<BevelEffect>() else {
        return;
    };
    apply_bevel_effect_to_canvas(
        &ctx.source.read().unwrap_or_else(PoisonError::into_inner),
        &ctx.dest.read().unwrap_or_else(PoisonError::into_inner),
        Some(ctx.pool),
        effect,
    );
}

/// Clips an assembled band to the region `bevel_type` keeps (TS `clipCanvasBevelBand`): inside the
/// shape for `Inner`, the default as on GL; outside it for `Outer`; nothing for `Full`. The
/// gradient bevel applies the same rule to its ramp-tinted band.
pub fn clip_canvas_bevel_band(
    band: &CanvasRenderTarget,
    source: &CanvasRenderTarget,
    bevel_type: Option<BevelType>,
) {
    match bevel_type.unwrap_or(BevelType::Inner) {
        BevelType::Outer => {
            composite_canvas_image(band, source, 0.0, 0.0, Some("destination-out"));
        }
        BevelType::Full => {}
        BevelType::Inner => {
            composite_canvas_image(band, source, 0.0, 0.0, Some("destination-in"));
        }
    }
}

pub fn register_canvas_bevel_effect(state: &mut CanvasRenderState) {
    register_canvas_effect(state, "BevelEffect", canvas_bevel_effect_runner);
}
