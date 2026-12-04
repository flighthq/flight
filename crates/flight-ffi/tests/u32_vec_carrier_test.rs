//! Pins mesh position grouping to one declared tagged Vec<u32> family.

const GENERATED: &str = include_str!(concat!(env!("OUT_DIR"), "/ffi_generated.rs"));
const GRAPH: &str = include_str!(concat!(env!("OUT_DIR"), "/ffi_reachability_graph.tsv"));
const HEADER: &str = include_str!(concat!(env!("OUT_DIR"), "/flight_ffi.h"));
const RESIDUAL: &str = include_str!(concat!(env!("OUT_DIR"), "/ffi_root_census_residual.tsv"));
const ROOT_CENSUS: &str = include_str!(concat!(env!("OUT_DIR"), "/ffi_root_census.tsv"));

#[test]
fn mesh_position_groups_use_one_declared_tagged_u32_vector() {
    let handle = "FfiVecHandle<u32>";
    assert!(GENERATED.contains(&format!(
        "fn flight_vec_u32_create() -> *mut {handle}"
    )));
    assert!(GENERATED.contains(&format!(
        "fn flight_compute_mesh_geometry_position_groups(out: *mut {handle}"
    )));
    assert!(!GENERATED.contains("out as *mut Vec<u32>"));

    for line in [
        format!("produce|flight_vec_u32_create|Box<{handle}>"),
        "function|flight_vec_u32_create|support|reachable|-".to_string(),
        "function|flight_compute_mesh_geometry_position_groups|surface|reachable|-".to_string(),
        "function|flight_vec_u32_free|support|reachable|-".to_string(),
    ] {
        assert!(GRAPH.lines().any(|candidate| candidate == line), "{line}");
    }
    for symbol in [
        "flight_vec_u32_create",
        "flight_vec_u32_push",
        "flight_vec_u32_len",
        "flight_vec_u32_get",
        "flight_vec_u32_free",
    ] {
        assert!(HEADER.contains(symbol), "{symbol}");
    }
    assert!(
        ROOT_CENSUS
            .lines()
            .any(|line| line == "meshgeometry\tcomputeMeshGeometryPositionGroups\tgenerated\t")
    );
    assert!(!RESIDUAL.lines().any(|line| {
        return line.starts_with("meshgeometry\tcomputeMeshGeometryPositionGroups\t");
    }));
}
