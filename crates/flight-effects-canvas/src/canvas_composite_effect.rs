//! flight-compiler: target-native

// flight-lint: allow-file(contract-vocabulary) D17 the recipe draws scene2d-canvas targets through the host Canvas 2D context
// flight-lint: allow-file(f64) D1: target extents are the TS Number device-pixel lane the Canvas 2D context carries

//! Porter-Duff composite: lay down a registered backdrop, then draw the incoming layer over it under
//! the Canvas 2D operation the effect's `operator` names. Canvas 2D owns this vocabulary outright —
//! its composite operations are the Porter-Duff set the operator names were taken from — so ten of
//! the eleven operators are a direct rename. `Clear` has no Canvas operation and is realized by
//! clearing the target and drawing neither input. The backdrop table is the blend effect's, as on
//! GL. A missing backdrop composites against transparency, which is what keeps every operator
//! meaningful with nothing registered: `SourceOver` passes through and the masking operators clear.

use std::sync::PoisonError;

use flight_effects::{
    COMPOSITE_OPERATOR_CLEAR, COMPOSITE_OPERATOR_COPY, COMPOSITE_OPERATOR_DESTINATION_ATOP,
    COMPOSITE_OPERATOR_DESTINATION_IN, COMPOSITE_OPERATOR_DESTINATION_OUT,
    COMPOSITE_OPERATOR_DESTINATION_OVER, COMPOSITE_OPERATOR_SOURCE_ATOP,
    COMPOSITE_OPERATOR_SOURCE_IN, COMPOSITE_OPERATOR_SOURCE_OUT, COMPOSITE_OPERATOR_SOURCE_OVER,
    COMPOSITE_OPERATOR_XOR, CompositeEffect, Effect,
};
use flight_scene2d_canvas::{CanvasRenderState, CanvasRenderTarget};

use crate::canvas_blend_effect::get_canvas_blend_effect_backdrop;
use crate::canvas_effect_compositing::get_canvas_effect_target_image;
use crate::canvas_effect_registry::register_canvas_effect;
use crate::types::CanvasEffectContext;

/// Writes `source` composited against the effect's backdrop into `dest` (TS
/// `applyCompositeEffectToCanvas`).
pub fn apply_composite_effect_to_canvas(
    state: &CanvasRenderState,
    source: &CanvasRenderTarget,
    dest: &CanvasRenderTarget,
    effect: &CompositeEffect,
) {
    let ctx = &*dest.context.handle;
    ctx.save();
    ctx.set_transform(1.0, 0.0, 0.0, 1.0, 0.0, 0.0);
    ctx.set_global_alpha(1.0);
    ctx.set_global_composite_operation("source-over");
    ctx.set_filter("none");
    ctx.clear_rect(0.0, 0.0, f64::from(dest.width), f64::from(dest.height));
    // Clear discards both inputs, so the cleared target is the whole result.
    if effect.operator != COMPOSITE_OPERATOR_CLEAR {
        // The backdrop is the destination every operator is defined against, so it goes down
        // first; its absence is a transparent destination, not a skipped composite.
        if let Some(backdrop) =
            get_canvas_blend_effect_backdrop(state, effect.backdrop_key.as_deref())
        {
            let backdrop = backdrop.read().unwrap_or_else(PoisonError::into_inner);
            if let Some(image) = get_canvas_effect_target_image(&backdrop) {
                ctx.draw_image(&image, 0.0, 0.0);
            }
        }
        ctx.set_global_composite_operation(get_canvas_composite_effect_operation(&effect.operator));
        if let Some(image) = get_canvas_effect_target_image(source) {
            ctx.draw_image(&image, 0.0, 0.0);
        }
    }
    ctx.restore();
}

pub fn canvas_composite_effect_runner(ctx: &mut CanvasEffectContext<'_>, effect: &dyn Effect) {
    let Some(effect) = effect.as_any().downcast_ref::<CompositeEffect>() else {
        return;
    };
    apply_composite_effect_to_canvas(
        ctx.state,
        &ctx.source.read().unwrap_or_else(PoisonError::into_inner),
        &ctx.dest.read().unwrap_or_else(PoisonError::into_inner),
        effect,
    );
}

/// The Canvas 2D composite operation that realizes a composite operator (TS
/// `getCanvasCompositeEffectOperation`). An unknown operator falls back to `source-over`, as GL
/// maps an unknown operator to its SourceOver branch. `Clear` has no operation and also returns the
/// fallback, which is why the composite pass handles it before asking.
pub fn get_canvas_composite_effect_operation(operator: &str) -> &'static str {
    return COMPOSITE_OPERATOR_OPERATIONS
        .iter()
        .find(|(name, _)| *name == operator)
        .map_or("source-over", |(_, operation)| operation);
}

pub fn register_canvas_composite_effect(state: &mut CanvasRenderState) {
    register_canvas_effect(state, "CompositeEffect", canvas_composite_effect_runner);
}

// Composite operator to Canvas 2D composite operation: the same Porter-Duff term renamed.
const COMPOSITE_OPERATOR_OPERATIONS: [(&str, &str); 10] = [
    (COMPOSITE_OPERATOR_COPY, "copy"),
    (COMPOSITE_OPERATOR_DESTINATION_ATOP, "destination-atop"),
    (COMPOSITE_OPERATOR_DESTINATION_IN, "destination-in"),
    (COMPOSITE_OPERATOR_DESTINATION_OUT, "destination-out"),
    (COMPOSITE_OPERATOR_DESTINATION_OVER, "destination-over"),
    (COMPOSITE_OPERATOR_SOURCE_ATOP, "source-atop"),
    (COMPOSITE_OPERATOR_SOURCE_IN, "source-in"),
    (COMPOSITE_OPERATOR_SOURCE_OUT, "source-out"),
    (COMPOSITE_OPERATOR_SOURCE_OVER, "source-over"),
    (COMPOSITE_OPERATOR_XOR, "xor"),
];
