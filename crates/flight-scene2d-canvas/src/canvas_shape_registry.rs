//! flight-compiler: target-native

//! The per-render-state set of canvas shape commands. A GPU or DOM backend registers onto its own
//! state, and its shape rasterizer resolves commands through that same state.

// flight-lint: allow-file(contract-vocabulary) D17 canvas renderers are backend-typed dispatch over the host Canvas 2D API trait object and the generic render state they draw for

use std::sync::Arc;

use flight_entity::UnknownValue;
use flight_registry::{KindMap, with_kind_map_entry};
use flight_render::RenderState;

use crate::types::CanvasShapeCommand;

/// The command registered for `key` on `state`, or `None` when none is (the ordinary "not wired"
/// answer; callers report the miss through the state's registry-miss signal).
pub fn get_canvas_shape_command<S: RenderState>(
    state: &S,
    key: &str,
) -> Option<CanvasShapeCommand> {
    let table = state.render_registries().canvas_shape_commands.as_ref()?;
    let entry = table.entries.get(key)?;
    return entry.downcast_ref::<CanvasShapeCommand>().cloned();
}

/// Registers `command` on `state` under its key, replacing any command already there.
pub fn register_canvas_shape_command<S: RenderState>(state: &mut S, command: CanvasShapeCommand) {
    let registries = state.render_registries_mut();
    let empty = KindMap {
        entries: Default::default(),
        key_order: Vec::new(),
    };
    let table = registries
        .canvas_shape_commands
        .as_deref()
        .unwrap_or(&empty);
    let key = command.key.clone();
    let value: UnknownValue = Arc::new(command);
    let table = with_kind_map_entry(table, key, value);
    registries.canvas_shape_commands = Some(Arc::new(table));
}

/// Registers each command in order; a later command replaces an earlier one with the same key.
pub fn register_canvas_shape_commands<S: RenderState>(
    state: &mut S,
    commands: &[CanvasShapeCommand],
) {
    for command in commands {
        register_canvas_shape_command(state, command.clone());
    }
}
