//! Focused reachability proofs for scene-document carrier families.

use std::fs;
use std::path::Path;

const REACHABILITY_BASELINE: &str = include_str!("ffi_reachability_baseline.tsv");

fn generated(name: &str) -> String {
    return fs::read_to_string(Path::new(env!("OUT_DIR")).join(name)).unwrap();
}

#[test]
fn field_schema_and_fields_carriers_unlock_field_validation() {
    let wrappers = generated("ffi_generated.rs");
    let header = generated("flight_ffi.h");
    let shim = generated("flight_hl.c");
    let graph = generated("ffi_reachability_graph.tsv");
    let census = generated("ffi_root_census.tsv");
    let residual = generated("ffi_root_census_residual.tsv");

    for symbol in [
        "flight_create_flight_document_fields",
        "flight_free_flight_document_fields",
        "flight_set_flight_document_fields_string",
        "flight_create_flight_document_field_schema",
        "flight_free_flight_document_field_schema",
    ] {
        assert!(wrappers.contains(symbol), "missing Rust wrapper {symbol}");
        assert!(header.contains(symbol), "missing C declaration {symbol}");
        assert!(shim.contains(symbol), "missing HashLink primitive {symbol}");
    }
    for row in [
        "function|flight_create_flight_document_fields|surface|reachable|-",
        "produce|flight_create_flight_document_fields|Box<flight_sdk::FlightDocumentFields>",
        "function|flight_create_flight_document_field_schema|surface|reachable|-",
        "produce|flight_create_flight_document_field_schema|Box<flight_sdk::FlightDocumentFieldSchema>",
        "function|flight_check_flight_document_fields|surface|reachable|-",
        "function|flight_get_flight_document_field_schema_default_value_kind|surface|reachable|-",
        "function|flight_get_flight_document_field_schema_default_value_string|surface|reachable|-",
        "function|flight_get_flight_document_field_schema_name|surface|reachable|-",
        "function|flight_get_flight_document_field_schema_required|surface|reachable|-",
        "function|flight_has_flight_document_field_schema_default_value|surface|reachable|-",
        "function|flight_set_flight_document_field_schema_name|surface|reachable|-",
        "function|flight_set_flight_document_field_schema_required|surface|reachable|-",
    ] {
        assert!(graph.lines().any(|actual| actual == row), "missing {row}");
    }
    assert!(
        census
            .lines()
            .any(|actual| actual == "scene-document\tcheckFlightDocumentFields\tgenerated\t")
    );
    assert!(
        !residual
            .lines()
            .any(|actual| actual.starts_with("scene-document\tcheckFlightDocumentFields\t"))
    );
    for carrier in [
        "carrier|6|*const flight_sdk::FlightDocumentFieldSchema",
        "carrier|2|*mut flight_sdk::FlightDocumentFieldSchema",
    ] {
        assert!(
            !REACHABILITY_BASELINE.lines().any(|line| line == carrier),
            "stale blocking carrier {carrier}"
        );
    }
    for function in [
        "flight_check_flight_document_fields",
        "flight_get_flight_document_field_schema_default_value_kind",
        "flight_get_flight_document_field_schema_default_value_string",
        "flight_get_flight_document_field_schema_name",
        "flight_get_flight_document_field_schema_required",
        "flight_has_flight_document_field_schema_default_value",
        "flight_set_flight_document_field_schema_name",
        "flight_set_flight_document_field_schema_required",
    ] {
        assert!(
            !REACHABILITY_BASELINE
                .lines()
                .any(|line| line.starts_with(&format!("unreachable|{function}|"))),
            "stale unreachable ceiling for {function}"
        );
    }
}

#[test]
fn borrowed_scene_document_returns_unlock_selection_and_dependencies() {
    let wrappers = generated("ffi_generated.rs");
    let header = generated("flight_ffi.h");
    let shim = generated("flight_hl.c");
    let graph = generated("ffi_reachability_graph.tsv");
    let census = generated("ffi_root_census.tsv");
    let residual = generated("ffi_root_census_residual.tsv");

    for symbol in [
        "flight_get_flight_document_resource_dependencies",
        "flight_select_flight_document_scene",
        "flight_flight_document_scene_selection_has_refusal",
        "flight_flight_document_scene_selection_take_refusal",
        "flight_flight_document_scene_selection_get_scene",
        "flight_flight_document_scene_selection_get_scene_index",
        "flight_flight_document_scene_selection_free",
    ] {
        assert!(wrappers.contains(symbol), "missing Rust wrapper {symbol}");
        assert!(header.contains(symbol), "missing C declaration {symbol}");
        assert!(shim.contains(symbol), "missing HashLink primitive {symbol}");
    }

    let dependencies = wrappers
        .split_once("fn flight_get_flight_document_resource_dependencies(")
        .unwrap()
        .1
        .split_once("\n}")
        .unwrap()
        .0;
    assert!(dependencies.contains("out_len: *mut usize"));
    assert!(dependencies.contains("Some(slice)"));
    assert!(dependencies.contains("slice.as_ptr()"));
    assert!(dependencies.contains("None =>"));
    assert!(!dependencies.contains("Box::into_raw"));

    let selection = wrappers
        .split_once("fn flight_select_flight_document_scene(")
        .unwrap()
        .1
        .split_once("\n}")
        .unwrap()
        .0;
    assert!(selection.contains("requested_scene_index != i64::MIN"));
    assert!(selection.contains("selection.refusal"));
    assert!(selection.contains("selection.scene_index"));

    for row in [
        "function|flight_get_flight_document_resource_dependencies|surface|reachable|-",
        "produce|flight_get_flight_document_resource_dependencies|*const flight_sdk::FlightDocumentResourceDescriptor",
        "function|flight_select_flight_document_scene|surface|reachable|-",
        "produce|flight_select_flight_document_scene|Box<FfiFlightDocumentSceneSelection>",
        "consume|flight_flight_document_scene_selection_get_scene|Box<FfiFlightDocumentSceneSelection>",
        "produce|flight_flight_document_scene_selection_take_refusal|Box<flight_sdk::FlightDocumentRefusalExplanation>",
    ] {
        assert!(graph.lines().any(|actual| actual == row), "missing {row}");
    }
    for root in [
        "getFlightDocumentResourceDependencies",
        "selectFlightDocumentScene",
    ] {
        let row = format!("scene-document\t{root}\tgenerated\t");
        assert!(census.lines().any(|actual| actual == row), "missing {row}");
        assert!(
            !residual
                .lines()
                .any(|actual| actual.starts_with(&format!("scene-document\t{root}\t"))),
            "{root} remained residual"
        );
    }
}

#[test]
fn scene3d_document_records_unlock_scene_export() {
    let wrappers = generated("ffi_generated.rs");
    let header = generated("flight_ffi.h");
    let graph = generated("ffi_reachability_graph.tsv");
    let census = generated("ffi_root_census.tsv");

    assert!(wrappers.contains("fn flight_create_scene3d_document_camera("));
    assert!(wrappers.contains("fn flight_create_scene3d_document_light("));
    assert!(wrappers.contains("fn flight_create_flight_document_from_scene3d("));
    assert!(header.contains("flight_free_scene3d_document_camera"));
    assert!(header.contains("flight_free_scene3d_document_light"));

    for row in [
        "function|flight_create_scene3d_document_camera|support|reachable|-",
        "produce|flight_create_scene3d_document_camera|Box<flight_sdk::Scene3DDocumentCamera>",
        "function|flight_create_scene3d_document_light|support|reachable|-",
        "produce|flight_create_scene3d_document_light|Box<flight_sdk::Scene3DDocumentLight>",
        "function|flight_create_flight_document_from_scene3d|surface|reachable|-",
        "function|flight_free_scene3d_document_camera|support|reachable|-",
        "function|flight_free_scene3d_document_light|support|reachable|-",
    ] {
        assert!(graph.lines().any(|actual| actual == row), "missing {row}");
    }

    assert!(
        census
            .lines()
            .any(|actual| actual == "scene-document\tcreateFlightDocumentFromScene3D\tgenerated\t")
    );
}

#[test]
fn empty_layout_carriers_unlock_layout_consumers() {
    let wrappers = generated("ffi_generated.rs");
    let header = generated("flight_ffi.h");
    let graph = generated("ffi_reachability_graph.tsv");
    let census = generated("ffi_root_census.tsv");

    assert!(wrappers.contains("fn flight_create_empty_flight_document_layout_descriptor("));
    assert!(wrappers.contains("fn flight_create_empty_flight_document_layout_binding("));
    assert!(wrappers.contains("fn flight_create_empty_flight_document_materialized_nodes("));
    assert!(wrappers.contains("fn flight_create_empty_flight_document_written_nodes("));
    assert!(header.contains("flight_free_flight_document_layout_descriptor"));
    assert!(header.contains("flight_free_flight_document_layout_binding"));
    assert!(header.contains("flight_free_flight_document_materialized_nodes"));
    assert!(header.contains("flight_free_flight_document_written_nodes"));

    for row in [
        "function|flight_create_empty_flight_document_layout_descriptor|support|reachable|-",
        "produce|flight_create_empty_flight_document_layout_descriptor|Box<flight_sdk::FlightDocumentLayoutDescriptor>",
        "function|flight_create_empty_flight_document_layout_binding|support|reachable|-",
        "produce|flight_create_empty_flight_document_layout_binding|Box<flight_sdk::FlightDocumentLayoutBinding>",
        "function|flight_create_empty_flight_document_materialized_nodes|support|reachable|-",
        "produce|flight_create_empty_flight_document_materialized_nodes|Box<flight_sdk::FlightDocumentMaterializedNodes>",
        "function|flight_create_empty_flight_document_written_nodes|support|reachable|-",
        "produce|flight_create_empty_flight_document_written_nodes|Box<flight_sdk::FlightDocumentWrittenNodes>",
        "function|flight_check_flight_document_layout_targets|surface|reachable|-",
        "function|flight_create_flight_document_layout_bindings|surface|reachable|-",
        "function|flight_write_flight_document_layout_bindings|surface|reachable|-",
        "function|flight_free_flight_document_layout_descriptor|support|reachable|-",
        "function|flight_free_flight_document_layout_binding|support|reachable|-",
        "function|flight_free_flight_document_materialized_nodes|support|reachable|-",
        "function|flight_free_flight_document_written_nodes|support|reachable|-",
    ] {
        assert!(graph.lines().any(|actual| actual == row), "missing {row}");
    }

    for root in [
        "checkFlightDocumentLayoutTargets",
        "createFlightDocumentLayoutBindings",
        "writeFlightDocumentLayoutBindings",
    ] {
        let row = format!("scene-document\t{root}\tgenerated\t");
        assert!(census.lines().any(|actual| actual == row), "missing {row}");
    }
}

#[test]
fn interactive_state_binding_unlocks_metadata_consumers() {
    let wrappers = generated("ffi_generated.rs");
    let header = generated("flight_ffi.h");
    let graph = generated("ffi_reachability_graph.tsv");
    let census = generated("ffi_root_census.tsv");

    assert!(wrappers.contains("fn flight_create_flight_document_interactive_state_binding("));
    assert!(wrappers.contains("fn flight_create_flight_document_binding_key_set("));
    assert!(wrappers.contains("fn flight_create_interactive_state_binding_lookup("));
    assert!(header.contains("flight_free_flight_document_interactive_state_binding"));
    assert!(header.contains("flight_free_flight_document_binding_key_set"));

    for row in [
        "function|flight_create_flight_document_interactive_state_binding|support|reachable|-",
        "produce|flight_create_flight_document_interactive_state_binding|Box<flight_sdk::FlightDocumentInteractiveStateBinding>",
        "function|flight_create_flight_document_binding_key_set|support|reachable|-",
        "produce|flight_create_flight_document_binding_key_set|Box<std::collections::HashSet<String>>",
        "function|flight_create_interactive_state_binding_lookup|surface|reachable|-",
        "function|flight_read_interactive_state_binding_metadata|surface|reachable|-",
        "function|flight_assert_all_interactive_state_bindings_used|surface|reachable|-",
        "function|flight_free_flight_document_interactive_state_binding|support|reachable|-",
        "function|flight_free_flight_document_binding_key_set|support|reachable|-",
        "function|flight_free_flight_document_interactive_state_binding_lookup|support|reachable|-",
    ] {
        assert!(graph.lines().any(|actual| actual == row), "missing {row}");
    }

    for root in [
        "assertAllInteractiveStateBindingsUsed",
        "createInteractiveStateBindingLookup",
        "readInteractiveStateBindingMetadata",
    ] {
        let row = format!("scene-document\t{root}\tgenerated\t");
        assert!(census.lines().any(|actual| actual == row), "missing {row}");
    }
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
