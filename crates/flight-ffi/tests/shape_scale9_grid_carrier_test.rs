//! Scale9Shape's grid field copies through the existing owned ShapeScale9Grid value carrier, and a
//! setter invalidates the node after replacing the grid without taking the caller's handle.

use std::fs;
use std::path::Path;

fn generated(name: &str) -> String {
    return fs::read_to_string(Path::new(env!("OUT_DIR")).join(name)).unwrap();
}

#[test]
fn scale9_shape_grid_has_owned_node_accessors() {
    let wrappers = generated("ffi_generated.rs");
    let header = generated("flight_ffi.h");
    let graph = generated("ffi_reachability_graph.tsv");
    let census = generated("ffi_root_census.tsv");

    assert!(
        header.contains("void * flight_get_scale9_shape_scale9_grid(const FlightNode * arg0);")
    );
    assert!(
        header
            .contains("bool flight_set_scale9_shape_scale9_grid(FlightNode * arg0, void * arg1);")
    );
    assert!(
        header.contains(
            "Caller owns the return value; call flight_free_shape_scale9_grid when done."
        )
    );

    let setter = wrappers
        .split_once("pub unsafe extern \"C\" fn flight_set_scale9_shape_scale9_grid(")
        .unwrap()
        .1
        .split_once("\n}\n")
        .unwrap()
        .0;
    assert!(setter.contains("let Some(value) = (unsafe { value.as_ref() }).copied()"));
    assert!(setter.contains("let target: flight_sdk::NodeRef = view.clone();"));
    assert!(setter.contains("flight_sdk::invalidate_content(&target);"));
    assert!(
        setter.find("ffi_node_handle(node)").unwrap() < setter.find("value.as_ref()").unwrap(),
        "wrong-kind nodes must be rejected before the grid pointer is read"
    );

    for row in [
        "function|flight_get_scale9_shape_scale9_grid|surface|reachable|-",
        "consume|flight_get_scale9_shape_scale9_grid|Box<FlightNode>",
        "produce|flight_get_scale9_shape_scale9_grid|Box<flight_sdk::ShapeScale9Grid>",
        "function|flight_set_scale9_shape_scale9_grid|surface|reachable|-",
        "consume|flight_set_scale9_shape_scale9_grid|Box<FlightNode>",
    ] {
        assert!(graph.lines().any(|actual| actual == row), "missing {row}");
    }
    assert!(
        census
            .lines()
            .any(|actual| actual == "shape\tScale9Shape.data.scale9_grid\tgenerated\t")
    );
}
