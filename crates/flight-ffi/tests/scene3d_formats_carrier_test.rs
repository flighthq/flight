//! Focused reachability proofs for scene3d-formats carrier families.

use std::fs;
use std::path::Path;

fn generated(name: &str) -> String {
    return fs::read_to_string(Path::new(env!("OUT_DIR")).join(name)).unwrap();
}

#[test]
fn gltf_draco_registry_unlocks_decoder_slot_consumers() {
    let wrappers = generated("ffi_generated.rs");
    let header = generated("flight_ffi.h");
    let graph = generated("ffi_reachability_graph.tsv");
    let census = generated("ffi_root_census.tsv");

    assert!(wrappers.contains("fn flight_create_gltf_draco_registry("));
    assert!(wrappers.contains("GltfDracoRegistry { decoder: None }"));
    assert!(header.contains("flight_create_gltf_draco_registry"));
    assert!(header.contains("flight_free_gltf_draco_registry"));

    for row in [
        "function|flight_create_gltf_draco_registry|support|reachable|-",
        "produce|flight_create_gltf_draco_registry|Box<flight_sdk::GltfDracoRegistry>",
        "function|flight_get_gltf_draco_decoder|surface|reachable|-",
        "function|flight_has_gltf_draco_decoder|surface|reachable|-",
        "function|flight_unregister_gltf_draco_decoder|surface|reachable|-",
        "function|flight_free_gltf_draco_registry|support|reachable|-",
    ] {
        assert!(graph.lines().any(|actual| actual == row), "missing {row}");
    }

    for root in [
        "getGltfDracoDecoder",
        "hasGltfDracoDecoder",
        "unregisterGltfDracoDecoder",
    ] {
        let row = format!("scene3d-formats\t{root}\tgenerated\t");
        assert!(census.lines().any(|actual| actual == row), "missing {row}");
    }
}
