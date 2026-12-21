//! flight-compiler: rust-only
//! Rust parses and formats the TypeScript pivot literals.

use flight_gizmo::{GizmoPivot, get_gizmo_pivot_string, parse_gizmo_pivot};

#[test]
fn gizmo_pivot_round_trips_exact_typescript_literals() {
    for (pivot, expected) in [
        (GizmoPivot::Center, "center"),
        (GizmoPivot::Custom, "custom"),
        (GizmoPivot::Origin, "origin"),
    ] {
        let encoded = get_gizmo_pivot_string(pivot);
        assert_eq!(encoded, expected);
        assert_eq!(parse_gizmo_pivot(encoded), Some(pivot));
    }
}

#[test]
fn gizmo_pivot_rejects_invalid_literals() {
    for invalid in ["", "Center", "CUSTOM", "origin ", "local"] {
        assert_eq!(parse_gizmo_pivot(invalid), None);
    }
}
