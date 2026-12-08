//! flight-compiler: target-native

//! Per-state registry mapping an effect `kind` to its Canvas 2D runner — the material-renderer
//! pattern one tier up, and the canvas parallel of `register_gl_effect`. Registration is opt-in and
//! dispatch is a map lookup, so there is no monolithic switch and unused recipes stay out of the
//! build. Register an alternative runner under the same key to swap algorithms. A built-in
//! `register_canvas_<kind>_effect` wrapper is pure ergonomics: it calls `register_canvas_effect`
//! with the literal kind and the public default runner.

// flight-lint: allow-file(contract-vocabulary) D17 the canvas effect registry lives on the scene2d-canvas render state runtime

use flight_registry::with_kind_map_entry;
use flight_scene2d_canvas::CanvasRenderState;

use crate::types::CanvasEffectRunner;

pub fn get_canvas_effect_runner(
    state: &CanvasRenderState,
    kind: &str,
) -> Option<CanvasEffectRunner> {
    return state.canvas_runtime.effects.entries.get(kind).copied();
}

/// Whether a runner is registered for `kind` on this state. Use it to validate an effect chain
/// before dispatching: the pipeline passes an unregistered operation through unchanged, so check
/// up front to apply your own policy (warn, filter) instead.
pub fn has_canvas_effect_runner(state: &CanvasRenderState, kind: &str) -> bool {
    return state.canvas_runtime.effects.entries.contains_key(kind);
}

/// Registers `runner` under `kind`. The table is replaced, never mutated in place.
pub fn register_canvas_effect(
    state: &mut CanvasRenderState,
    kind: &str,
    runner: CanvasEffectRunner,
) {
    let runtime = &mut state.canvas_runtime;
    runtime.effects = with_kind_map_entry(&runtime.effects, kind.to_string(), runner);
}
