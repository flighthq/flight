//! Focused reachability proofs for skeleton3d carrier families.

use std::fs;
use std::path::Path;

fn generated(name: &str) -> String {
    return fs::read_to_string(Path::new(env!("OUT_DIR")).join(name)).unwrap();
}

#[test]
fn empty_joint_list_unlocks_skeleton3d_consumers() {
    let wrappers = generated("ffi_generated.rs");
    let header = generated("flight_ffi.h");
    let graph = generated("ffi_reachability_graph.tsv");
    let census = generated("ffi_root_census.tsv");
    let residual = generated("ffi_root_census_residual.tsv");

    assert!(wrappers.contains("fn flight_create_empty_skeleton3d_joint_list("));
    assert!(wrappers.contains("Arc::new(std::sync::RwLock::new(Vec::new()))"));
    assert!(header.contains("flight_create_empty_skeleton3d_joint_list"));
    assert!(header.contains("flight_free_node3_dref_vec_ref"));

    for row in [
        "function|flight_create_empty_skeleton3d_joint_list|support|reachable|-",
        "produce|flight_create_empty_skeleton3d_joint_list|Box<flight_sdk::Ref<Vec<flight_sdk::Ref<dyn flight_sdk::Node3D>>>>",
        "function|flight_create_skeleton3d|surface|reachable|-",
        "function|flight_clone_skeleton3d|surface|reachable|-",
        "function|flight_compute_skeleton3d_joint_matrices|surface|reachable|-",
        "function|flight_equals_skeleton3d|surface|reachable|-",
        "function|flight_skin_mesh_geometry|surface|reachable|-",
        "function|flight_validate_skeleton3d|surface|reachable|-",
        "function|flight_free_node3_dref_vec_ref|support|reachable|-",
        "function|flight_free_skeleton3_d|support|reachable|-",
    ] {
        assert!(graph.lines().any(|actual| actual == row), "missing {row}");
    }

    for root in [
        "cloneSkeleton3D",
        "computeSkeleton3DJointMatrices",
        "createSkeleton3D",
        "disposeSkeleton3D",
        "equalsSkeleton3D",
        "getMeshSkinConservativeBounds",
        "getMeshSkinExactBounds",
        "getSkeleton3DJointIndexByName",
        "getSkeleton3DJointWorldMatrix",
        "getSkeleton3DJointWorldMatrixByName",
        "setSkeleton3DBindPose",
        "skinMeshGeometry",
        "validateSkeleton3D",
    ] {
        let row = format!("skeleton3d\t{root}\tgenerated\t");
        assert!(census.lines().any(|actual| actual == row), "missing {row}");
    }

    // Still blocked on its carrier, or out of the residual and generated once a producer lands.
    assert!(
        residual.lines().any(
            |actual| actual == "skeleton3d\tcloneSkeleton3DJointHierarchy\tunreachable_carrier"
        ) || census
            .lines()
            .any(|actual| actual == "skeleton3d\tcloneSkeleton3DJointHierarchy\tgenerated\t")
    );
}
