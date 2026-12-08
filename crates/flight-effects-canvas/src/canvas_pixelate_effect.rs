//! flight-compiler: target-native

//! Pixelate: downscale the scene by `size` on a scratch target with smoothing on, then upscale it
//! back with smoothing off so the blocks stay hard-edged — the canonical 2D mosaic.

// flight-lint: allow-file(contract-vocabulary) D17 the recipe draws scene2d-canvas targets through the host Canvas 2D context
// flight-lint: allow-file(f64) D1: block extents are the TS Number device-pixel lane the Canvas 2D context carries

use std::sync::PoisonError;

use flight_effects::{Effect, PixelateEffect};
use flight_scene2d_canvas::{CanvasRenderState, CanvasRenderTarget, CanvasRenderTargetPool};

use crate::canvas_effect_compositing::get_canvas_effect_target_image;
use crate::canvas_effect_registry::register_canvas_effect;
use crate::canvas_effect_state::{acquire_canvas_render_target, release_canvas_render_target};
use crate::types::CanvasEffectContext;

/// Writes `source` pixelated by `effect` into `dest`, borrowing one scratch target from `pool` (TS
/// `applyPixelateEffectToCanvas`).
pub fn apply_pixelate_effect_to_canvas(
    source: &CanvasRenderTarget,
    dest: &CanvasRenderTarget,
    pool: &mut CanvasRenderTargetPool,
    effect: &PixelateEffect,
) {
    let size = effect.size.unwrap_or(8.0).round().max(1.0);
    let source_width = f64::from(source.width);
    let source_height = f64::from(source.height);
    let small_width = (source_width / size).floor().max(1.0);
    let small_height = (source_height / size).floor().max(1.0);

    let small = acquire_canvas_render_target(pool, small_width, small_height);
    {
        let small = small.read().unwrap_or_else(PoisonError::into_inner);
        let sctx = &*small.context.handle;
        sctx.save();
        sctx.set_transform(1.0, 0.0, 0.0, 1.0, 0.0, 0.0);
        sctx.set_global_composite_operation("source-over");
        sctx.set_global_alpha(1.0);
        sctx.set_filter("none");
        sctx.set_image_smoothing_enabled(true);
        sctx.clear_rect(0.0, 0.0, small_width, small_height);
        if let Some(image) = get_canvas_effect_target_image(source) {
            sctx.draw_image_region(
                &image,
                0.0,
                0.0,
                source_width,
                source_height,
                0.0,
                0.0,
                small_width,
                small_height,
            );
        }
        sctx.restore();

        let ctx = &*dest.context.handle;
        let dest_width = f64::from(dest.width);
        let dest_height = f64::from(dest.height);
        ctx.save();
        ctx.set_transform(1.0, 0.0, 0.0, 1.0, 0.0, 0.0);
        ctx.set_global_composite_operation("source-over");
        ctx.set_global_alpha(1.0);
        ctx.set_filter("none");
        ctx.set_image_smoothing_enabled(false);
        ctx.clear_rect(0.0, 0.0, dest_width, dest_height);
        if let Some(image) = get_canvas_effect_target_image(&small) {
            ctx.draw_image_region(
                &image,
                0.0,
                0.0,
                small_width,
                small_height,
                0.0,
                0.0,
                dest_width,
                dest_height,
            );
        }
        ctx.set_image_smoothing_enabled(true);
        ctx.restore();
    }
    release_canvas_render_target(pool, &small);
}

pub fn canvas_pixelate_effect_runner(ctx: &mut CanvasEffectContext<'_>, effect: &dyn Effect) {
    let Some(effect) = effect.as_any().downcast_ref::<PixelateEffect>() else {
        return;
    };
    apply_pixelate_effect_to_canvas(
        &ctx.source.read().unwrap_or_else(PoisonError::into_inner),
        &ctx.dest.read().unwrap_or_else(PoisonError::into_inner),
        ctx.pool,
        effect,
    );
}

pub fn register_canvas_pixelate_effect(state: &mut CanvasRenderState) {
    register_canvas_effect(state, "PixelateEffect", canvas_pixelate_effect_runner);
}
