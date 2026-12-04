//! Pins the mesh triangle-index record to one owned producer and its generated accessors.

const GENERATED: &str = include_str!(concat!(env!("OUT_DIR"), "/ffi_generated.rs"));
const GRAPH: &str = include_str!(concat!(env!("OUT_DIR"), "/ffi_reachability_graph.tsv"));
const HEADER: &str = include_str!(concat!(env!("OUT_DIR"), "/flight_ffi.h"));
const RESIDUAL: &str = include_str!(concat!(env!("OUT_DIR"), "/ffi_root_census_residual.tsv"));
const ROOT_CENSUS: &str = include_str!(concat!(env!("OUT_DIR"), "/ffi_root_census.tsv"));

#[test]
fn mesh_triangle_vertex_indices_have_one_owned_producer() {
    let value = "flight_sdk::MeshTriangleVertexIndices";
    assert!(GENERATED.contains(&format!(
        "fn flight_create_mesh_triangle_vertex_indices(i0: u32, i1: u32, i2: u32) -> *mut {value}"
    )));
    assert!(GENERATED.contains(&format!(
        "fn flight_get_mesh_geometry_triangle_vertex_indices(out: *mut {value}"
    )));

    for line in [
        format!("produce|flight_create_mesh_triangle_vertex_indices|Box<{value}>"),
        "function|flight_create_mesh_triangle_vertex_indices|surface|reachable|-".to_string(),
        "function|flight_get_mesh_geometry_triangle_vertex_indices|surface|reachable|-".to_string(),
        "function|flight_free_mesh_triangle_vertex_indices|support|reachable|-".to_string(),
    ] {
        assert!(GRAPH.lines().any(|candidate| candidate == line), "{line}");
    }
    for symbol in [
        "flight_create_mesh_triangle_vertex_indices",
        "flight_get_mesh_geometry_triangle_vertex_indices",
        "flight_get_mesh_triangle_vertex_indices_i0",
        "flight_get_mesh_triangle_vertex_indices_i1",
        "flight_get_mesh_triangle_vertex_indices_i2",
        "flight_set_mesh_triangle_vertex_indices_i0",
        "flight_set_mesh_triangle_vertex_indices_i1",
        "flight_set_mesh_triangle_vertex_indices_i2",
        "flight_free_mesh_triangle_vertex_indices",
    ] {
        assert!(HEADER.contains(symbol), "{symbol}");
    }
    for line in [
        "meshgeometry\tcreateMeshTriangleVertexIndices\tgenerated\t",
        "meshgeometry\tgetMeshGeometryTriangleVertexIndices\tgenerated\t",
    ] {
        assert!(
            ROOT_CENSUS.lines().any(|candidate| candidate == line),
            "{line}"
        );
    }
    assert!(!RESIDUAL.lines().any(|line| {
        return line.starts_with("meshgeometry\tgetMeshGeometryTriangleVertexIndices\t");
    }));
}
