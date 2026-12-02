//! MorphShape paint endpoints have complete owned producer/free families, making their generated
//! field accessors, appenders and diagnostic records reachable without exposing struct layout to C.

use std::fs;
use std::path::Path;

fn generated(name: &str) -> String {
    return fs::read_to_string(Path::new(env!("OUT_DIR")).join(name)).unwrap();
}

#[test]
fn morph_shape_paint_endpoints_have_owned_carriers() {
    let header = generated("flight_ffi.h");
    let graph = generated("ffi_reachability_graph.tsv");
    let census = generated("ffi_root_census.tsv");

    for endpoint in ["color", "gradient", "line"] {
        assert!(
            header.contains(&format!(
                "flight_create_empty_morph_shape_{endpoint}_endpoint"
            )),
            "missing {endpoint} endpoint producer"
        );
        assert!(
            header.contains(&format!("flight_free_morph_shape_{endpoint}_endpoint")),
            "missing {endpoint} endpoint free"
        );
        for row in [
            format!(
                "function|flight_create_empty_morph_shape_{endpoint}_endpoint|support|reachable|-"
            ),
            format!(
                "function|flight_free_morph_shape_{endpoint}_endpoint|support|reachable|-"
            ),
        ] {
            assert!(graph.lines().any(|actual| actual == row), "missing {row}");
        }
    }

    for function in [
        "flight_append_morph_shape_begin_fill",
        "flight_append_morph_shape_begin_gradient_fill",
        "flight_append_morph_shape_line_gradient_style",
        "flight_append_morph_shape_line_style",
        "flight_explain_morph_shape_gradient_endpoints",
        "flight_get_morph_shape_gradient_endpoint_issue",
    ] {
        let row = format!("function|{function}|surface|reachable|-");
        assert!(graph.lines().any(|actual| actual == row), "missing {row}");
    }

    for row in [
        "shape\tappendMorphShapeBeginFill\tgenerated\t",
        "shape\tappendMorphShapeBeginGradientFill\tgenerated\t",
        "shape\tappendMorphShapeLineGradientStyle\tgenerated\t",
        "shape\tappendMorphShapeLineStyle\tgenerated\t",
        "shape\texplainMorphShapeGradientEndpoints\tgenerated\t",
        "shape\tgetMorphShapeGradientEndpointIssue\tgenerated\t",
    ] {
        assert!(census.lines().any(|actual| actual == row), "missing {row}");
    }
}
