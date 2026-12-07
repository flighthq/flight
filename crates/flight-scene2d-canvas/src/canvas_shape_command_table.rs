//! flight-compiler: target-native

//! The vector shape commands as a kind table, for render state options that take one.

use std::sync::Arc;

use flight_entity::UnknownValue;
use flight_registry::{KindMap, with_kind_map_entry};

use crate::canvas_shape_commands::create_canvas_shape_commands;

/// The vector shape commands keyed by command key (TS `canvasShapeCommandTable`), in the untyped
/// form `RenderStateOptions::canvas_shape_commands` holds.
pub fn create_canvas_shape_command_table() -> KindMap<UnknownValue> {
    let mut table = KindMap {
        entries: Default::default(),
        key_order: Vec::new(),
    };
    for command in create_canvas_shape_commands() {
        let key = command.key.clone();
        let value: UnknownValue = Arc::new(command);
        table = with_kind_map_entry(&table, key, value);
    }
    return table;
}
