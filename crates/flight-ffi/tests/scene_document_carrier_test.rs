//! Focused reachability proofs for scene-document carrier families.

use std::fs;
use std::path::Path;

fn generated(name: &str) -> String {
    return fs::read_to_string(Path::new(env!("OUT_DIR")).join(name)).unwrap();
}

#[test]
fn synthetic_flight_document_unlocks_document_consumers() {
    let wrappers = generated("ffi_generated.rs");
    let header = generated("flight_ffi.h");
    let graph = generated("ffi_reachability_graph.tsv");
    let census = generated("ffi_root_census.tsv");

    assert!(wrappers.contains("fn flight_create_synthetic_flight_document("));
    assert!(wrappers.contains(
        "fn flight_format_flight_document_text(document: *const flight_sdk::FlightDocument)"
    ));
    assert!(header.contains("flight_create_synthetic_flight_document"));
    assert!(header.contains("flight_free_flight_document"));

    for row in [
        "function|flight_create_synthetic_flight_document|support|reachable|-",
        "produce|flight_create_synthetic_flight_document|Box<flight_sdk::FlightDocument>",
        "function|flight_create_flight_document_scene2d_materialization|surface|reachable|-",
        "function|flight_create_flight_document_scene3d_materialization|surface|reachable|-",
        "function|flight_explain_flight_document_refusal|surface|reachable|-",
        "function|flight_explain_flight_document_scene3d_refusal|surface|reachable|-",
        "function|flight_format_flight_document_text|surface|reachable|-",
        "function|flight_free_flight_document|support|reachable|-",
        "function|flight_free_flight_document_text|support|reachable|-",
    ] {
        assert!(graph.lines().any(|actual| actual == row), "missing {row}");
    }

    for root in [
        "createFlightDocumentScene2DMaterialization",
        "createFlightDocumentScene3DMaterialization",
        "explainFlightDocumentRefusal",
        "explainFlightDocumentScene3DRefusal",
        "formatFlightDocumentText",
    ] {
        let row = format!("scene-document\t{root}\tgenerated\t");
        assert!(census.lines().any(|actual| actual == row), "missing {row}");
    }
}
