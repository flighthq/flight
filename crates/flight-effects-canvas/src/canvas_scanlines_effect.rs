//! flight-compiler: target-native

// flight-lint: allow-file(contract-vocabulary) D17 the recipe draws scene2d-canvas targets through the host Canvas 2D context
// flight-lint: allow-file(f64) D1: per-pixel arithmetic, sample positions and extents are the TS Number lane the Canvas 2D context carries

//! Scanlines: draw the scene, then darken `count` evenly spaced horizontal bands across the frame
//! by `intensity` through a `multiply` fill.

use std::sync::PoisonError;

use flight_effects::{Effect, ScanlinesEffect};
use flight_scene2d_canvas::{CanvasRenderState, CanvasRenderTarget};

use crate::canvas_effect_compositing::draw_canvas_effect_pass;
use crate::canvas_effect_registry::register_canvas_effect;
use crate::types::CanvasEffectContext;

/// Writes `source` with `effect`'s scanlines into `dest` (TS `applyScanlinesEffectToCanvas`).
pub fn apply_scanlines_effect_to_canvas(
    source: &CanvasRenderTarget,
    dest: &CanvasRenderTarget,
    effect: &ScanlinesEffect,
) {
    let count = (f64::from(effect.count.unwrap_or(240.0)) + 0.5)
        .floor()
        .max(1.0);
    let intensity = f64::from(effect.intensity.unwrap_or(0.3)).clamp(0.0, 1.0);

    draw_canvas_effect_pass(dest, source, "none", None);

    let ctx = &*dest.context.handle;
    let width = f64::from(dest.width);
    let height = f64::from(dest.height);
    let spacing = height / count;
    let line_height = (spacing * 0.5).max(1.0);
    ctx.save();
    ctx.set_transform(1.0, 0.0, 0.0, 1.0, 0.0, 0.0);
    ctx.set_global_composite_operation("multiply");
    ctx.set_filter("none");
    let channel = ((1.0 - intensity) * 255.0 + 0.5).floor();
    ctx.set_fill_style(&format!("rgb({channel},{channel},{channel})"));
    let mut y = 0.0;
    while y < height {
        ctx.fill_rect(0.0, (y + 0.5).floor(), width, line_height);
        y += spacing;
    }
    ctx.restore();
}

pub fn canvas_scanlines_effect_runner(ctx: &mut CanvasEffectContext<'_>, effect: &dyn Effect) {
    let Some(effect) = effect.as_any().downcast_ref::<ScanlinesEffect>() else {
        return;
    };
    apply_scanlines_effect_to_canvas(
        &ctx.source.read().unwrap_or_else(PoisonError::into_inner),
        &ctx.dest.read().unwrap_or_else(PoisonError::into_inner),
        effect,
    );
}

pub fn register_canvas_scanlines_effect(state: &mut CanvasRenderState) {
    register_canvas_effect(state, "ScanlinesEffect", canvas_scanlines_effect_runner);
}
