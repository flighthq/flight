//! Shape command streams use one tagged snapshot handle. The mixed token union remains opaque to C
//! while existing slice consumers read a validated handle and node setters clone its owned values.
//! C rebuilds a stream by pushing copies of borrowed or `flight_create_shape_command_token_from_*`
//! tokens, so a token can be replaced and the stream written back.

use std::fs;
use std::path::Path;

fn generated(name: &str) -> String {
    return fs::read_to_string(Path::new(env!("OUT_DIR")).join(name)).unwrap();
}

#[test]
fn shape_command_snapshots_are_owned_opaque_and_reusable() {
    let wrappers = generated("ffi_generated.rs");
    let header = generated("flight_ffi.h");
    let graph = generated("ffi_reachability_graph.tsv");
    let census = generated("ffi_root_census.tsv");

    for node in ["shape", "morph_shape", "scale9_shape"] {
        assert!(header.contains(&format!(
            "void * flight_get_{node}_commands(const FlightNode * arg0);"
        )));
        assert!(header.contains(&format!(
            "bool flight_set_{node}_commands(FlightNode * arg0, void * arg1);"
        )));
    }
    for function in ["create", "len", "get", "free"] {
        assert!(header.contains(&format!(" flight_vec_shape_command_token_{function}(")));
    }
    assert!(header.contains("bool flight_vec_shape_command_token_push(void * arg0, void * arg1);"));
    assert!(header.contains("bool flight_has_shape_fill(void * arg0);"));
    assert!(!header.contains("bool flight_has_shape_fill(void * arg0, size_t arg1);"));

    let setter = wrappers
        .split_once("pub unsafe extern \"C\" fn flight_set_shape_commands(")
        .unwrap()
        .1
        .split_once("\n}\n")
        .unwrap()
        .0;
    assert!(setter.contains("ffi_vec_shape_command_token_values_ref(values)"));
    assert!(setter.contains("flight_sdk::clear_shape_commands(&view);"));
    assert!(setter.contains("data.commands = values;"));

    for row in [
        "function|flight_vec_shape_command_token_create|support|reachable|-",
        "produce|flight_vec_shape_command_token_create|Box<FfiVecHandle<flight_sdk::ShapeCommandToken>>",
        "function|flight_get_shape_commands|surface|reachable|-",
        "produce|flight_get_shape_commands|Box<FfiVecHandle<flight_sdk::ShapeCommandToken>>",
        "function|flight_set_shape_commands|surface|reachable|-",
        "consume|flight_set_shape_commands|Box<FfiVecHandle<flight_sdk::ShapeCommandToken>>",
        "function|flight_append_shape_geometry_command|surface|reachable|-",
        "function|flight_has_shape_fill|surface|reachable|-",
        "function|flight_has_non_solid_shape_fill|surface|reachable|-",
        "function|flight_has_non_solid_shape_stroke|surface|reachable|-",
        "function|flight_get_shape_fill_regions|surface|reachable|-",
        "function|flight_get_shape_stroke_outline_regions|surface|reachable|-",
        "function|flight_get_shape_stroke_regions|surface|reachable|-",
        "function|flight_explain_shape_tessellation|surface|reachable|-",
    ] {
        assert!(graph.lines().any(|actual| actual == row), "missing {row}");
    }

    for row in [
        "shape\tMorphShape.data.commands\tgenerated\t",
        "shape\tScale9Shape.data.commands\tgenerated\t",
        "shape\tShape.data.commands\tgenerated\t",
        "shape\tappendShapeGeometryCommand\tgenerated\t",
        "shape\texplainShapeTessellation\tgenerated\t",
        "shape\tgetShapeFillRegions\tgenerated\t",
        "shape\tgetShapeStrokeOutlineRegions\tgenerated\t",
        "shape\tgetShapeStrokeRegions\tgenerated\t",
        "shape\thasNonSolidShapeFill\tgenerated\t",
        "shape\thasNonSolidShapeStroke\tgenerated\t",
        "shape\thasShapeFill\tgenerated\t",
    ] {
        assert!(census.lines().any(|actual| actual == row), "missing {row}");
    }
}
