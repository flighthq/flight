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
    assert!(wrappers.contains("fn flight_vec_scene_coverage_entry_create("));
    assert!(wrappers.contains("fn flight_vec_scene_coverage_entry_get("));
    assert!(header.contains("flight_create_empty_scene_coverage_catalog"));
    assert!(header.contains("flight_free_scene_coverage_catalog"));
    assert!(header.contains("flight_vec_scene_coverage_entry_create"));
    assert!(header.contains("flight_vec_scene_coverage_entry_get"));
    assert!(header.contains("flight_vec_scene_coverage_entry_free"));

    for row in [
        "function|flight_create_empty_scene_coverage_catalog|support|reachable|-",
        "produce|flight_create_empty_scene_coverage_catalog|Box<flight_sdk::SceneCoverageCatalog>",
        "function|flight_vec_scene_coverage_entry_create|support|reachable|-",
        "produce|flight_vec_scene_coverage_entry_create|Box<FfiVecHandle<flight_sdk::SceneCoverageEntry>>",
        "function|flight_explain_wgpu_scene3d_coverage|surface|policy-exempt|provisional_wgpu_host",
        "function|flight_vec_scene_coverage_entry_get|support|reachable|-",
        "produce|flight_vec_scene_coverage_entry_get|*const flight_sdk::SceneCoverageEntry",
        "function|flight_get_scene_coverage_entry_module|surface|reachable|-",
        "function|flight_vec_scene_coverage_entry_free|support|reachable|-",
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
