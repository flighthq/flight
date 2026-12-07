//! Pins the meshgeometry carrier group to caller-authored scalar arrays and owned mesh handles.

const GENERATED: &str = include_str!(concat!(env!("OUT_DIR"), "/ffi_generated.rs"));
const GRAPH: &str = include_str!(concat!(env!("OUT_DIR"), "/ffi_reachability_graph.tsv"));
const HEADER: &str = include_str!(concat!(env!("OUT_DIR"), "/flight_ffi.h"));
const RESIDUAL: &str = include_str!(concat!(env!("OUT_DIR"), "/ffi_root_census_residual.tsv"));
const ROOT_CENSUS: &str = include_str!(concat!(env!("OUT_DIR"), "/ffi_root_census.tsv"));

#[test]
fn meshgeometry_carriers_reach_all_four_public_roots() {
    assert!(GENERATED.contains(
        "fn flight_create_polyhedron_mesh_geometry(vertex_positions_ptr: *const f64, vertex_positions_len: usize, face_indices_ptr: *const u32, face_indices_len: usize"
    ));
    assert!(HEADER.contains(
        "flight_create_polyhedron_mesh_geometry(const double * arg0, size_t arg1, const uint32_t * arg2, size_t arg3"
    ));
    assert!(HEADER.contains(
        "flight_create_mesh_morph_target(const double * arg0, size_t arg1, const double * arg2, size_t arg3, const double * arg4, size_t arg5)"
    ));
    for line in [
        "function|flight_create_polyhedron_mesh_geometry|surface|reachable|-",
        "function|flight_compute_mesh_geometry_position_groups|surface|reachable|-",
        "function|flight_get_mesh_geometry_triangle_vertex_indices|surface|reachable|-",
        "function|flight_blend_mesh_geometry_morph|surface|reachable|-",
        "function|flight_create_mesh_morph_target|support|reachable|-",
        "function|flight_create_mesh_morph|support|reachable|-",
        "function|flight_append_mesh_morph_target|support|reachable|-",
        "produce|flight_create_mesh_morph_target|Box<flight_sdk::MeshMorphTarget>",
        "produce|flight_create_mesh_morph|Box<flight_sdk::MeshMorph>",
    ] {
        assert!(GRAPH.lines().any(|candidate| candidate == line), "{line}");
    }
    for symbol in [
        "flight_create_polyhedron_mesh_geometry",
        "flight_compute_mesh_geometry_position_groups",
        "flight_get_mesh_geometry_triangle_vertex_indices",
        "flight_blend_mesh_geometry_morph",
        "flight_create_mesh_morph_target",
        "flight_free_mesh_morph_target",
        "flight_create_mesh_morph",
        "flight_append_mesh_morph_target",
        "flight_free_mesh_morph",
    ] {
        assert!(HEADER.contains(symbol), "{symbol}");
    }
    for export in [
        "blendMeshGeometryMorph",
        "computeMeshGeometryPositionGroups",
        "createPolyhedronMeshGeometry",
        "getMeshGeometryTriangleVertexIndices",
    ] {
        let row = format!("meshgeometry\t{export}\tgenerated\t");
        assert!(
            ROOT_CENSUS.lines().any(|candidate| candidate == row),
            "{row}"
        );
        assert!(
            !RESIDUAL
                .lines()
                .any(|candidate| { candidate.starts_with(&format!("meshgeometry\t{export}\t")) })
        );
    }
}
