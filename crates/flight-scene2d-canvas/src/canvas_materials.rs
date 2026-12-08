//! flight-compiler: target-native

//! Blend modes as Canvas 2D composite operations.

use crate::types::CanvasRenderState;

/// Composites the state's context for `blend_mode` unless it already is (TS
/// `applyCanvasBlendMode`): a fixed-function `BlendMode` or an `AdvancedBlendMode` name maps to its
/// composite operation, and `None` or a mode a canvas cannot realize composites source-over.
pub fn apply_canvas_blend_mode(state: &mut CanvasRenderState, blend_mode: Option<&str>) {
    let runtime = &mut state.canvas_runtime;
    if runtime.current_blend_mode.as_deref() == blend_mode {
        return;
    }
    runtime.current_blend_mode = blend_mode.map(str::to_string);
    let operation = blend_mode
        .and_then(get_canvas_blend_mode_composite_operation)
        .unwrap_or("source-over");
    if let Some(context) = &state.context {
        context.handle.set_global_composite_operation(operation);
    }
}

/// Makes the state composite blend modes through `apply_canvas_blend_mode` (TS
/// `enableCanvasBlendMode`).
pub fn enable_canvas_blend_mode(state: &mut CanvasRenderState) {
    state.apply_blend_mode = Some(apply_canvas_blend_mode);
}

/// The composite operation that realizes `blend_mode`, or `None` when a canvas has no faithful
/// one: the fixed-function `BlendMode` set and the destination-reading `AdvancedBlendMode` set.
pub fn get_canvas_blend_mode_composite_operation(blend_mode: &str) -> Option<&'static str> {
    return CANVAS_BLEND_MODES
        .iter()
        .find(|(mode, _)| *mode == blend_mode)
        .map(|(_, operation)| *operation);
}

const CANVAS_BLEND_MODES: &[(&str, &str)] = &[
    ("Add", "lighter"),
    ("Color", "color"),
    ("ColorBurn", "color-burn"),
    ("ColorDodge", "color-dodge"),
    ("Darken", "darken"),
    ("Difference", "difference"),
    ("Exclusion", "exclusion"),
    ("HardLight", "hard-light"),
    ("Hue", "hue"),
    ("Lighten", "lighten"),
    ("Luminosity", "luminosity"),
    ("Multiply", "multiply"),
    ("Normal", "source-over"),
    ("Overlay", "overlay"),
    ("Saturation", "saturation"),
    ("Screen", "screen"),
    ("SoftLight", "soft-light"),
];
