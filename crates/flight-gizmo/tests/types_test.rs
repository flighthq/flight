//! flight-compiler: rust-only
//! Rust parses and formats the TypeScript space literals.

use flight_gizmo::{GizmoSpace, get_gizmo_space_string, parse_gizmo_space};

#[test]
fn gizmo_space_round_trips_exact_typescript_literals() {
    for (space, expected) in [(GizmoSpace::Local, "local"), (GizmoSpace::World, "world")] {
        let encoded = get_gizmo_space_string(space);
        assert_eq!(encoded, expected);
        assert_eq!(parse_gizmo_space(encoded), Some(space));
    }
}

#[test]
fn gizmo_space_rejects_invalid_literals() {
    for invalid in ["", "Local", "World", "world ", "screen"] {
        assert_eq!(parse_gizmo_space(invalid), None);
    }
}
