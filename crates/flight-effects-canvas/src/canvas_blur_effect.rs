//! flight-compiler: target-native

//! Plain Gaussian blur through the Canvas 2D `blur()` CSS filter — the primitive the bloom branch
//! also uses. Canvas `blur()` is isotropic, so the per-axis `blur_x` and `blur_y` sigmas average
//! into one radius; a non-positive radius passes the image through unchanged.

// flight-lint: allow-file(contract-vocabulary) D17 the recipe draws scene2d-canvas targets through the host Canvas 2D context

use std::sync::PoisonError;

use flight_effects::{BlurEffect, Effect};
use flight_scene2d_canvas::{CanvasRenderState, CanvasRenderTarget};

use crate::canvas_effect_compositing::draw_canvas_effect_pass;
use crate::canvas_effect_registry::register_canvas_effect;
use crate::types::CanvasEffectContext;

/// Writes `source` blurred by `effect` into `dest` (TS `applyBlurEffectToCanvas`).
pub fn apply_blur_effect_to_canvas(
    source: &CanvasRenderTarget,
    dest: &CanvasRenderTarget,
    effect: &BlurEffect,
) {
    let blur_x = effect.blur_x.unwrap_or(4.0);
    let blur_y = effect.blur_y.unwrap_or(4.0);
    let radius = ((blur_x + blur_y) / 2.0).max(0.0);
    let filter = if radius > 0.0 {
        format!("blur({radius}px)")
    } else {
        "none".to_string()
    };
    draw_canvas_effect_pass(dest, source, &filter, None);
}

pub fn canvas_blur_effect_runner(ctx: &mut CanvasEffectContext<'_>, effect: &dyn Effect) {
    let Some(effect) = effect.as_any().downcast_ref::<BlurEffect>() else {
        return;
    };
    apply_blur_effect_to_canvas(
        &ctx.source.read().unwrap_or_else(PoisonError::into_inner),
        &ctx.dest.read().unwrap_or_else(PoisonError::into_inner),
        effect,
    );
}

pub fn register_canvas_blur_effect(state: &mut CanvasRenderState) {
    register_canvas_effect(state, "BlurEffect", canvas_blur_effect_runner);
}
