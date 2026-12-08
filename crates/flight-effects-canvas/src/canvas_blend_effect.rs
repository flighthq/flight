//! flight-compiler: target-native

// flight-lint: allow-file(contract-vocabulary) D17 the recipe draws scene2d-canvas targets through the host Canvas 2D context
// flight-lint: allow-file(f64) D1: target extents are the TS Number device-pixel lane the Canvas 2D context carries

//! Advanced blend: lay down a registered backdrop, then draw the incoming layer over it with the
//! Canvas 2D compositing operation the effect's `mode` names — the escape hatch for the advanced
//! modes the fixed-function blend modes cannot express. Canvas 2D is the one backend where this is
//! native: its blend operations implement the same W3C formula the GL pass spells out, so there is
//! no shader and no readback. `opacity` maps to global alpha, which scales the layer's alpha before
//! compositing exactly as the GL pass does. An absent or unregistered backdrop composites over an
//! implicit transparent backdrop, which is a source-over passthrough, as on GL.

use std::collections::HashMap;
use std::sync::PoisonError;

use flight_effects::{
    ADVANCED_BLEND_MODE_COLOR, ADVANCED_BLEND_MODE_COLOR_BURN, ADVANCED_BLEND_MODE_COLOR_DODGE,
    ADVANCED_BLEND_MODE_DARKEN, ADVANCED_BLEND_MODE_DIFFERENCE, ADVANCED_BLEND_MODE_EXCLUSION,
    ADVANCED_BLEND_MODE_HARD_LIGHT, ADVANCED_BLEND_MODE_HUE, ADVANCED_BLEND_MODE_LIGHTEN,
    ADVANCED_BLEND_MODE_LUMINOSITY, ADVANCED_BLEND_MODE_OVERLAY, ADVANCED_BLEND_MODE_SATURATION,
    ADVANCED_BLEND_MODE_SOFT_LIGHT, BlendEffect, Effect,
};
use flight_entity::Ref;
use flight_scene2d_canvas::{CanvasRenderState, CanvasRenderTarget};

use crate::canvas_effect_compositing::{draw_canvas_effect_pass, get_canvas_effect_target_image};
use crate::canvas_effect_registry::register_canvas_effect;
use crate::types::CanvasEffectContext;

/// Writes `source` blended over the effect's backdrop into `dest` (TS `applyBlendEffectToCanvas`).
pub fn apply_blend_effect_to_canvas(
    state: &CanvasRenderState,
    source: &CanvasRenderTarget,
    dest: &CanvasRenderTarget,
    effect: &BlendEffect,
) {
    let Some(backdrop) = get_canvas_blend_effect_backdrop(state, effect.backdrop_key.as_deref())
    else {
        draw_canvas_effect_pass(dest, source, "none", None);
        return;
    };
    let backdrop = backdrop.read().unwrap_or_else(PoisonError::into_inner);
    let ctx = &*dest.context.handle;
    ctx.save();
    ctx.set_transform(1.0, 0.0, 0.0, 1.0, 0.0, 0.0);
    ctx.set_global_alpha(1.0);
    ctx.set_global_composite_operation("source-over");
    ctx.set_filter("none");
    ctx.clear_rect(0.0, 0.0, f64::from(dest.width), f64::from(dest.height));
    // The backdrop goes down first and unblended: it is the destination the mode reads. Drawing it
    // second would blend the other way round, a different image for every non-commutative mode.
    if let Some(image) = get_canvas_effect_target_image(&backdrop) {
        ctx.draw_image(&image, 0.0, 0.0);
    }
    ctx.set_global_alpha(effect.opacity.unwrap_or(1.0));
    ctx.set_global_composite_operation(get_canvas_blend_effect_composite_operation(&effect.mode));
    if let Some(image) = get_canvas_effect_target_image(source) {
        ctx.draw_image(&image, 0.0, 0.0);
    }
    ctx.restore();
}

pub fn canvas_blend_effect_runner(ctx: &mut CanvasEffectContext<'_>, effect: &dyn Effect) {
    let Some(effect) = effect.as_any().downcast_ref::<BlendEffect>() else {
        return;
    };
    apply_blend_effect_to_canvas(
        ctx.state,
        &ctx.source.read().unwrap_or_else(PoisonError::into_inner),
        &ctx.dest.read().unwrap_or_else(PoisonError::into_inner),
        effect,
    );
}

/// The backdrop registered under `backdrop_key` on this state, or `None` for no key or nothing
/// registered (TS `getCanvasBlendEffectBackdrop`). It is also how a caller asks whether a blend will
/// actually blend.
pub fn get_canvas_blend_effect_backdrop(
    state: &CanvasRenderState,
    backdrop_key: Option<&str>,
) -> Option<Ref<CanvasRenderTarget>> {
    let backdrops = state
        .canvas_runtime
        .canvas_blend_effect_backdrops
        .as_ref()?;
    return backdrops.get(backdrop_key?).cloned();
}

/// The Canvas 2D composite operation that realizes an advanced blend mode (TS
/// `getCanvasBlendEffectCompositeOperation`). Every mode has a native operation, the four
/// non-separable HSL modes included. An unknown mode — a vendor kind Canvas has never heard of —
/// falls back to `source-over`, the normal passthrough GL gives an unknown mode.
pub fn get_canvas_blend_effect_composite_operation(mode: &str) -> &'static str {
    return BLEND_MODE_OPERATIONS
        .iter()
        .find(|(name, _)| *name == mode)
        .map_or("source-over", |(_, operation)| operation);
}

pub fn register_canvas_blend_effect(state: &mut CanvasRenderState) {
    register_canvas_effect(state, "BlendEffect", canvas_blend_effect_runner);
}

/// Registers `target` as the backdrop a blend effect naming `backdrop_key` blends over (TS
/// `registerCanvasBlendEffectBackdrop`). Last write wins. The table holds the target and never
/// frees it; the caller keeps ownership.
pub fn register_canvas_blend_effect_backdrop(
    state: &mut CanvasRenderState,
    backdrop_key: &str,
    target: &Ref<CanvasRenderTarget>,
) {
    state
        .canvas_runtime
        .canvas_blend_effect_backdrops
        .get_or_insert_with(HashMap::new)
        .insert(backdrop_key.to_string(), target.clone());
}

/// Drops the backdrop registered under `backdrop_key`, returning whether one was present (TS
/// `unregisterCanvasBlendEffectBackdrop`). The target itself stays the caller's.
pub fn unregister_canvas_blend_effect_backdrop(
    state: &mut CanvasRenderState,
    backdrop_key: &str,
) -> bool {
    return state
        .canvas_runtime
        .canvas_blend_effect_backdrops
        .as_mut()
        .is_some_and(|backdrops| backdrops.remove(backdrop_key).is_some());
}

// Advanced blend mode to Canvas 2D composite operation, alphabetical by mode.
const BLEND_MODE_OPERATIONS: [(&str, &str); 13] = [
    (ADVANCED_BLEND_MODE_COLOR, "color"),
    (ADVANCED_BLEND_MODE_COLOR_BURN, "color-burn"),
    (ADVANCED_BLEND_MODE_COLOR_DODGE, "color-dodge"),
    (ADVANCED_BLEND_MODE_DARKEN, "darken"),
    (ADVANCED_BLEND_MODE_DIFFERENCE, "difference"),
    (ADVANCED_BLEND_MODE_EXCLUSION, "exclusion"),
    (ADVANCED_BLEND_MODE_HARD_LIGHT, "hard-light"),
    (ADVANCED_BLEND_MODE_HUE, "hue"),
    (ADVANCED_BLEND_MODE_LIGHTEN, "lighten"),
    (ADVANCED_BLEND_MODE_LUMINOSITY, "luminosity"),
    (ADVANCED_BLEND_MODE_OVERLAY, "overlay"),
    (ADVANCED_BLEND_MODE_SATURATION, "saturation"),
    (ADVANCED_BLEND_MODE_SOFT_LIGHT, "soft-light"),
];
