//! Focused reachability proofs for scene3d-resources carrier families.

use std::fs;
use std::path::Path;

fn generated(name: &str) -> String {
    return fs::read_to_string(Path::new(env!("OUT_DIR")).join(name)).unwrap();
}

#[test]
fn empty_scene_coverage_catalog_unlocks_wgpu_scene3d_coverage() {
    let wrappers = generated("ffi_generated.rs");
    let header = generated("flight_ffi.h");
    let graph = generated("ffi_reachability_graph.tsv");
    let census = generated("ffi_root_census.tsv");

    assert!(wrappers.contains("fn flight_create_empty_scene_coverage_catalog("));
    assert!(wrappers.contains("Box::into_raw(Box::new(Vec::new()))"));
    assert!(wrappers.contains("fn flight_create_scene_coverage_entry_list("));
    assert!(wrappers.contains("Box::into_raw(Box::new(entry.clone()))"));
    assert!(header.contains("flight_create_empty_scene_coverage_catalog"));
    assert!(header.contains("flight_free_scene_coverage_catalog"));
    assert!(header.contains("flight_create_scene_coverage_entry_list"));
    assert!(header.contains("flight_get_scene_coverage_entry_list_item"));
    assert!(header.contains("flight_free_scene_coverage_entry_list"));

    for row in [
        "function|flight_create_empty_scene_coverage_catalog|support|reachable|-",
        "produce|flight_create_empty_scene_coverage_catalog|Box<flight_sdk::SceneCoverageCatalog>",
        "function|flight_create_scene_coverage_entry_list|support|reachable|-",
        "produce|flight_create_scene_coverage_entry_list|Box<Vec<flight_sdk::SceneCoverageEntry>>",
        "function|flight_explain_wgpu_scene3d_coverage|surface|policy-exempt|provisional_wgpu_host",
        "function|flight_get_scene_coverage_entry_list_item|support|reachable|-",
        "produce|flight_get_scene_coverage_entry_list_item|Box<flight_sdk::SceneCoverageEntry>",
        "function|flight_get_scene_coverage_entry_module|surface|reachable|-",
        "function|flight_free_scene_coverage_entry|support|reachable|-",
        "function|flight_free_scene_coverage_entry_list|support|reachable|-",
        "function|flight_free_scene_coverage_catalog|support|reachable|-",
    ] {
        assert!(graph.lines().any(|actual| actual == row), "missing {row}");
    }

    assert!(
        census
            .lines()
            .any(|actual| actual == "scene3d-wgpu\texplainWgpuScene3DCoverage\tgenerated\t")
    );
}
