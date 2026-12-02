//! Focused reachability proofs for scene2d-formats carrier families.

use std::fs;
use std::path::Path;

fn generated(name: &str) -> String {
    return fs::read_to_string(Path::new(env!("OUT_DIR")).join(name)).unwrap();
}

#[test]
fn json_value_unlocks_lottie_document_creation() {
    let wrappers = generated("ffi_generated.rs");
    let header = generated("flight_ffi.h");
    let graph = generated("ffi_reachability_graph.tsv");
    let census = generated("ffi_root_census.tsv");

    assert!(wrappers.contains("fn flight_create_json_value("));
    assert!(wrappers.contains(
        "fn flight_create_scene2d_from_lottie_document(source: *const serde_json::Value"
    ));
    assert!(wrappers.contains(
        "fn flight_create_scene2d_from_lottie_document_with_registry(source: *const serde_json::Value"
    ));
    assert!(header.contains("flight_create_json_value"));
    assert!(header.contains("flight_free_json_value"));

    for row in [
        "function|flight_create_json_value|support|reachable|-",
        "produce|flight_create_json_value|Box<serde_json::Value>",
        "function|flight_create_scene2d_from_lottie_document|surface|reachable|-",
        "function|flight_create_scene2d_from_lottie_document_with_registry|surface|reachable|-",
        "function|flight_free_json_value|support|reachable|-",
        "function|flight_free_lottie_document_import_result|support|reachable|-",
    ] {
        assert!(graph.lines().any(|actual| actual == row), "missing {row}");
    }

    for root in [
        "createScene2DFromLottieDocument",
        "createScene2DFromLottieDocumentWithRegistry",
    ] {
        let row = format!("scene2d-formats\t{root}\tgenerated\t");
        assert!(census.lines().any(|actual| actual == row), "missing {row}");
    }
}

#[test]
fn synthetic_rive_linear_animation_unlocks_clip_creation() {
    let wrappers = generated("ffi_generated.rs");
    let header = generated("flight_ffi.h");
    let graph = generated("ffi_reachability_graph.tsv");
    let census = generated("ffi_root_census.tsv");

    assert!(wrappers.contains("fn flight_create_synthetic_rive_linear_animation_object("));
    assert!(wrappers.contains("fn flight_create_rive_object_range("));
    assert!(wrappers.contains("fn flight_create_empty_rive_rebuild_map("));
    assert!(wrappers.contains(
        "fn flight_create_rive_animation_clips(objects_ptr: *const flight_sdk::RiveCoreObject"
    ));
    assert!(header.contains("flight_create_synthetic_rive_linear_animation_object"));
    assert!(header.contains("flight_free_rive_object_range"));
    assert!(header.contains("flight_free_rive_rebuild_map"));

    for row in [
        "function|flight_create_synthetic_rive_linear_animation_object|support|reachable|-",
        "produce|flight_create_synthetic_rive_linear_animation_object|Box<flight_sdk::RiveCoreObject>",
        "function|flight_create_rive_object_range|support|reachable|-",
        "produce|flight_create_rive_object_range|Box<flight_sdk::RiveObjectRange>",
        "function|flight_create_empty_rive_rebuild_map|support|reachable|-",
        "produce|flight_create_empty_rive_rebuild_map|Box<std::collections::HashMap<usize,flight_sdk::RiveRebuild>>",
        "function|flight_create_rive_animation_clips|surface|reachable|-",
        "function|flight_free_rive_object_range|support|reachable|-",
        "function|flight_free_rive_rebuild_map|support|reachable|-",
    ] {
        assert!(graph.lines().any(|actual| actual == row), "missing {row}");
    }

    assert!(
        census
            .lines()
            .any(|actual| actual == "scene2d-formats\tcreateRiveAnimationClips\tgenerated\t")
    );
}

#[test]
fn rive_path_record_unlocks_shape_consumers() {
    let wrappers = generated("ffi_generated.rs");
    let header = generated("flight_ffi.h");
    let graph = generated("ffi_reachability_graph.tsv");
    let census = generated("ffi_root_census.tsv");

    assert!(wrappers.contains("fn flight_create_rive_path_record_from_commands("));
    assert!(wrappers.contains(
        "fn flight_append_rive_shape_geometry(shape: *const FlightNode, paths: *const FfiVecHandle<flight_sdk::RivePathRecord>)"
    ));
    assert!(wrappers.contains(
        "fn flight_append_rive_shape_paint(shape: *const FlightNode, artboard: *const flight_sdk::RiveArtboardGraph, shape_index: usize, paths: *const FfiVecHandle<flight_sdk::RivePathRecord>"
    ));
    assert!(header.contains("flight_create_rive_path_record_from_commands"));
    assert!(header.contains("flight_vec_rive_path_record_create"));
    assert!(header.contains("flight_free_rive_path_record"));

    for row in [
        "function|flight_create_rive_path_record_from_commands|support|reachable|-",
        "produce|flight_create_rive_path_record_from_commands|Box<flight_sdk::RivePathRecord>",
        "function|flight_vec_rive_path_record_create|support|reachable|-",
        "produce|flight_vec_rive_path_record_create|Box<FfiVecHandle<flight_sdk::RivePathRecord>>",
        "function|flight_append_rive_shape_geometry|surface|reachable|-",
        "function|flight_append_rive_shape_paint|surface|reachable|-",
        "function|flight_free_rive_path_record|support|reachable|-",
    ] {
        assert!(graph.lines().any(|actual| actual == row), "missing {row}");
    }

    for root in ["appendRiveShapeGeometry", "appendRiveShapePaint"] {
        let row = format!("scene2d-formats\t{root}\tgenerated\t");
        assert!(census.lines().any(|actual| actual == row), "missing {row}");
    }
}

#[test]
fn synthetic_rive_document_unlocks_object_graph() {
    let wrappers = generated("ffi_generated.rs");
    let header = generated("flight_ffi.h");
    let graph = generated("ffi_reachability_graph.tsv");
    let census = generated("ffi_root_census.tsv");

    assert!(wrappers.contains("fn flight_create_synthetic_rive_document("));
    assert!(wrappers.contains("parse_rive_document(&source, None)"));
    assert!(header.contains("flight_create_synthetic_rive_document"));
    assert!(header.contains("flight_free_rive_document"));
    assert!(header.contains("flight_free_rive_object_graph"));

    for row in [
        "function|flight_create_synthetic_rive_document|support|reachable|-",
        "produce|flight_create_synthetic_rive_document|Box<flight_sdk::RiveDocument>",
        "function|flight_create_rive_object_graph|surface|reachable|-",
        "function|flight_free_rive_document|support|reachable|-",
        "function|flight_free_rive_object_graph|support|reachable|-",
    ] {
        assert!(graph.lines().any(|actual| actual == row), "missing {row}");
    }

    assert!(
        census
            .lines()
            .any(|actual| actual == "scene2d-formats\tcreateRiveObjectGraph\tgenerated\t")
    );
}

#[test]
fn synthetic_rive_parametric_object_unlocks_path_creation() {
    let wrappers = generated("ffi_generated.rs");
    let header = generated("flight_ffi.h");
    let graph = generated("ffi_reachability_graph.tsv");
    let census = generated("ffi_root_census.tsv");

    assert!(wrappers.contains("fn flight_create_synthetic_rive_parametric_path_object("));
    assert!(wrappers.contains("fn flight_create_rive_artboard_graph("));
    assert!(wrappers.contains("type_key: 15"));
    assert!(header.contains("flight_create_rive_artboard_graph"));
    assert!(header.contains("flight_create_synthetic_rive_parametric_path_object"));
    assert!(header.contains("flight_free_rive_core_object"));

    for row in [
        "function|flight_create_synthetic_rive_parametric_path_object|support|reachable|-",
        "produce|flight_create_synthetic_rive_parametric_path_object|Box<flight_sdk::RiveCoreObject>",
        "function|flight_create_rive_artboard_graph|support|reachable|-",
        "produce|flight_create_rive_artboard_graph|Box<flight_sdk::RiveArtboardGraph>",
        "function|flight_create_rive_path|surface|reachable|-",
        "function|flight_free_rive_core_object|support|reachable|-",
    ] {
        assert!(graph.lines().any(|actual| actual == row), "missing {row}");
    }

    assert!(
        census
            .lines()
            .any(|actual| actual == "scene2d-formats\tcreateRivePath\tgenerated\t")
    );
}

#[test]
fn rive_weighted_point_unlocks_skin_creation() {
    let wrappers = generated("ffi_generated.rs");
    let header = generated("flight_ffi.h");
    let graph = generated("ffi_reachability_graph.tsv");
    let census = generated("ffi_root_census.tsv");

    assert!(wrappers.contains("fn flight_create_rive_weighted_point("));
    assert!(wrappers.contains("fn flight_create_synthetic_rive_skin_artboard_graph("));
    assert!(wrappers.contains(
        "fn flight_create_rive_skin_2d(artboard: *const flight_sdk::RiveArtboardGraph, skinnable_index: usize, bone_indices_ptr: *const i32, bone_indices_len: usize, points: *const FfiVecHandle<flight_sdk::RiveWeightedPoint>"
    ));
    assert!(header.contains("flight_vec_rive_weighted_point_create"));
    assert!(header.contains("flight_free_rive_weighted_point"));

    for row in [
        "function|flight_create_rive_weighted_point|support|reachable|-",
        "produce|flight_create_rive_weighted_point|Box<flight_sdk::RiveWeightedPoint>",
        "function|flight_create_synthetic_rive_skin_artboard_graph|support|reachable|-",
        "function|flight_vec_rive_weighted_point_create|support|reachable|-",
        "produce|flight_vec_rive_weighted_point_create|Box<FfiVecHandle<flight_sdk::RiveWeightedPoint>>",
        "function|flight_create_rive_skin_2d|surface|reachable|-",
        "function|flight_free_rive_weighted_point|support|reachable|-",
    ] {
        assert!(graph.lines().any(|actual| actual == row), "missing {row}");
    }

    assert!(
        census
            .lines()
            .any(|actual| actual == "scene2d-formats\tcreateRiveSkin2D\tgenerated\t")
    );
}
