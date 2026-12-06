//! Focused reachability and ABI proofs for the Scene3D node, callback and appearance carriers.

use std::fs;
use std::path::Path;

fn generated(name: &str) -> String {
    return fs::read_to_string(Path::new(env!("OUT_DIR")).join(name)).unwrap();
}

#[test]
fn scene3d_node_callbacks_and_appearance_state_join_the_real_fixed_point() {
    let wrappers = generated("ffi_generated.rs");
    let header = generated("flight_ffi.h");
    let shim = generated("flight_hl.c");
    let graph = generated("ffi_reachability_graph.tsv");
    let census = generated("ffi_root_census.tsv");

    assert!(wrappers.contains(
        "fn flight_enable_scene3d_guards(guard_state: *const flight_sdk::Scene3DGuardStateRef, log_state: *const std::ffi::c_void, clock_fn: Option<extern \"C\" fn(*mut std::ffi::c_void) -> f64>, clock_ctx: *mut std::ffi::c_void, clock_release: Option<extern \"C\" fn(*mut std::ffi::c_void)>)"
    ));
    assert!(wrappers.contains(
        "fn flight_is_instanced_mesh(source: *const FlightNode) -> bool"
    ));
    assert!(wrappers.contains(
        "fn flight_is_mesh(source: *const FlightNode) -> bool"
    ));
    assert!(wrappers.contains(
        "fn flight_iterate_instanced_mesh_instances(\n    source: *const FlightNode,\n    visitor_fn: Option<extern \"C\" fn(*mut std::ffi::c_void, i32, *const flight_sdk::Matrix4)>"
    ));
    assert!(wrappers.contains("fn flight_create_scene3d_appearance_state()"));
    assert!(wrappers.contains("fn flight_free_scene3d_appearance_state("));

    assert!(header.contains(
        "void flight_enable_scene3d_guards(void * arg0, void * arg1, double (*arg2)(void *), void * arg3, void (*arg4)(void *));"
    ));
    assert!(header.contains(
        "void flight_iterate_instanced_mesh_instances(const FlightNode * arg0, void (*arg1)(void *, int32_t, void *), void * arg2, void (*arg3)(void *));"
    ));
    assert!(header.contains("bool flight_is_instanced_mesh(const FlightNode * arg0);"));
    assert!(header.contains("bool flight_is_mesh(const FlightNode * arg0);"));
    assert!(header.contains("void * flight_create_scene3d_appearance_state(void);"));
    assert!(header.contains("void flight_free_scene3d_appearance_state(void * arg0);"));
    for line in [
        "DEFINE_PRIM(_VOID, flight_enable_scene3d_guards, _BYTES _BYTES _BYTES _BYTES _BYTES);",
        "DEFINE_PRIM(_VOID, flight_iterate_instanced_mesh_instances, _BYTES _BYTES _BYTES _BYTES);",
        "DEFINE_PRIM(_BYTES, flight_create_scene3d_appearance_state, _NO_ARG);",
        "DEFINE_PRIM(_VOID, flight_free_scene3d_appearance_state, _BYTES);",
    ] {
        assert!(shim.lines().any(|actual| actual == line), "missing {line}");
    }

    for row in [
        "function|flight_enable_scene3d_guards|surface|reachable|-",
        "function|flight_is_instanced_mesh|surface|reachable|-",
        "consume|flight_is_instanced_mesh|Box<FlightNode>",
        "function|flight_is_mesh|surface|reachable|-",
        "consume|flight_is_mesh|Box<FlightNode>",
        "function|flight_iterate_instanced_mesh_instances|surface|reachable|-",
        "function|flight_create_scene3d_appearance_state|support|reachable|-",
        "produce|flight_create_scene3d_appearance_state|Box<flight_sdk::Scene3DAppearanceState>",
        "function|flight_get_scene3_dappearance_state_world_appearance_revision|surface|reachable|-",
        "function|flight_get_node3d_world_alpha|surface|reachable|-",
        "function|flight_set_scene3_dappearance_state_world_appearance_revision|surface|reachable|-",
        "function|flight_free_scene3d_appearance_state|support|reachable|-",
    ] {
        assert!(graph.lines().any(|actual| actual == row), "missing {row}");
    }

    for root in [
        "enableScene3DGuards",
        "getNode3DWorldAlpha",
        "isInstancedMesh",
        "isMesh",
        "iterateInstancedMeshInstances",
    ] {
        let row = format!("scene3d\t{root}\tgenerated\t");
        assert!(
            census.lines().any(|actual| actual == row),
            "Scene3D root did not leave the residual: {root}"
        );
    }

    let baseline = generated("ffi_reachability_baseline.tsv");
    for function in [
        "flight_enable_scene3d_guards",
        "flight_get_scene3_dappearance_state_world_appearance_revision",
        "flight_get_node3d_world_alpha",
        "flight_is_instanced_mesh",
        "flight_is_mesh",
        "flight_iterate_instanced_mesh_instances",
        "flight_set_scene3_dappearance_state_world_appearance_revision",
    ] {
        assert!(
            !baseline.contains(&format!("unreachable|{function}|")),
            "Scene3D carrier stayed unreachable: {function}"
        );
    }
}
