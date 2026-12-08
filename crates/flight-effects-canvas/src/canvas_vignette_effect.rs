//! flight-compiler: target-native

// flight-lint: allow-file(contract-vocabulary) D17 the recipe draws scene2d-canvas targets through the host Canvas 2D context
// flight-lint: allow-file(f64) D1: per-pixel arithmetic, sample positions and extents are the TS Number lane the Canvas 2D context carries

//! Vignette: draw the scene, then overlay a radial gradient through the `multiply` composite
//! operation so the edges darken toward the vignette color, scaled by `intensity` and the color's
//! alpha. Full darkness lands at `radius` and the ramp is `softness` wide, so both parameters stay
//! independently observable; the gradient's clamp keeps everything beyond `radius` dark.

use std::sync::PoisonError;

use flight_effects::{Effect, VignetteEffect};
use flight_scene2d_canvas::{CanvasRenderState, CanvasRenderTarget};

use crate::canvas_effect_compositing::draw_canvas_effect_pass;
use crate::canvas_effect_registry::register_canvas_effect;
use crate::canvas_source_mode_compositing::format_canvas_css_fixed;
use crate::types::CanvasEffectContext;

/// Writes `source` with `effect`'s vignette into `dest` (TS `applyVignetteEffectToCanvas`).
pub fn apply_vignette_effect_to_canvas(
    source: &CanvasRenderTarget,
    dest: &CanvasRenderTarget,
    effect: &VignetteEffect,
) {
    let intensity = f64::from(effect.intensity.unwrap_or(1.0));
    let radius = f64::from(effect.radius.unwrap_or(0.75));
    let softness = f64::from(effect.softness.unwrap_or(0.45));
    let color = effect.color.unwrap_or(0x000000ff);
    let color_alpha = f64::from(color & 0xff) / 255.0;
    let darken = (intensity * color_alpha).clamp(0.0, 1.0);

    draw_canvas_effect_pass(dest, source, "none", None);

    let ctx = &*dest.context.handle;
    let red = (color >> 24) & 0xff;
    let green = (color >> 16) & 0xff;
    let blue = (color >> 8) & 0xff;
    // GL measures distance in normalized uv, `length(uv - 0.5) * sqrt(2)`, so its contours are
    // ellipses on a non-square frame. Drawing in a unit square the transform stretches reproduces
    // that geometry; a unit-space radius of 1/sqrt(2) is the corner.
    let to_unit_radius = std::f64::consts::FRAC_1_SQRT_2;
    let outer_radius = radius.clamp(0.0, 1.0) * to_unit_radius;
    // A zero-width ramp is a hard edge, and the gradient needs r0 < r1, so keep a hair of width.
    let inner_radius = (outer_radius - softness * to_unit_radius)
        .min(outer_radius - 1e-4)
        .max(0.0);
    let gradient = ctx.create_radial_gradient(0.5, 0.5, inner_radius, 0.5, 0.5, outer_radius);
    // GL eases with smoothstep and a gradient interpolates its stops linearly, so the curve is
    // sampled into stops; a straight ramp would put the midpoint about 9% off.
    for stop in 0..=VIGNETTE_RAMP_STOPS {
        let t = f64::from(stop) / f64::from(VIGNETTE_RAMP_STOPS);
        let eased = t * t * (3.0 - 2.0 * t);
        let alpha = format_canvas_css_fixed(darken * eased, 4);
        gradient
            .handle
            .add_color_stop(t, &format!("rgba({red},{green},{blue},{alpha})"));
    }
    ctx.save();
    ctx.set_transform(
        f64::from(dest.width),
        0.0,
        0.0,
        f64::from(dest.height),
        0.0,
        0.0,
    );
    ctx.set_global_composite_operation("multiply");
    ctx.set_filter("none");
    ctx.set_fill_style_gradient(&gradient);
    ctx.fill_rect(0.0, 0.0, 1.0, 1.0);
    ctx.restore();
}

pub fn canvas_vignette_effect_runner(ctx: &mut CanvasEffectContext<'_>, effect: &dyn Effect) {
    let Some(effect) = effect.as_any().downcast_ref::<VignetteEffect>() else {
        return;
    };
    apply_vignette_effect_to_canvas(
        &ctx.source.read().unwrap_or_else(PoisonError::into_inner),
        &ctx.dest.read().unwrap_or_else(PoisonError::into_inner),
        effect,
    );
}

pub fn register_canvas_vignette_effect(state: &mut CanvasRenderState) {
    register_canvas_effect(state, "VignetteEffect", canvas_vignette_effect_runner);
}

const VIGNETTE_RAMP_STOPS: u32 = 16;
