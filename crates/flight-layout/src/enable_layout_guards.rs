//! flight-compiler: target-native

use crate::types::*;

pub fn enable_layout_guards(state: &mut LayoutState, warning_sink: LayoutResolutionGuard) {
    state.guard = Some(warning_sink);
    state.guard_callback = None;
}

/// `enable_layout_guards` with a guard that carries its own context, such as a native caller's
/// callback. It replaces the state's installed guard of either form, dropping a prior callback.
// flight-lint: allow(conform-extra) native callers warn through a closure that carries a context, which a TypeScript function value already does
pub fn enable_layout_guards_with(state: &mut LayoutState, warning_sink: LayoutResolutionCallback) {
    state.guard = None;
    state.guard_callback = Some(warning_sink);
}
