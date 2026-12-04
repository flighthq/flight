//! Pins spatial indexing notice formatting and reporting to one owned canonical notice.

const GENERATED: &str = include_str!(concat!(env!("OUT_DIR"), "/ffi_generated.rs"));
const GRAPH: &str = include_str!(concat!(env!("OUT_DIR"), "/ffi_reachability_graph.tsv"));
const HEADER: &str = include_str!(concat!(env!("OUT_DIR"), "/flight_ffi.h"));
const ROOT_CENSUS: &str = include_str!(concat!(env!("OUT_DIR"), "/ffi_root_census.tsv"));

#[test]
fn spatial_indexing_notice_has_one_owned_fixed_carrier() {
    let notice = "flight_sdk::SpatialIndexingNotice";
    assert!(GENERATED.contains(&format!(
        "fn flight_create_invalid_cell_size_spatial_indexing_notice() -> *mut {notice}"
    )));
    assert!(GENERATED.contains(&format!(
        "fn flight_free_spatial_indexing_notice(ptr: *mut {notice})"
    )));

    for line in [
        format!(
            "produce|flight_create_invalid_cell_size_spatial_indexing_notice|Box<{notice}>"
        ),
        "function|flight_create_invalid_cell_size_spatial_indexing_notice|surface|reachable|-"
            .to_string(),
        "function|flight_format_spatial_indexing_notice|surface|reachable|-".to_string(),
        "function|flight_report_spatial_indexing|surface|reachable|-".to_string(),
        "function|flight_free_spatial_indexing_notice|support|reachable|-".to_string(),
    ] {
        assert!(GRAPH.lines().any(|candidate| candidate == line), "{line}");
    }
    assert!(HEADER.contains("flight_create_invalid_cell_size_spatial_indexing_notice"));
    for line in [
        "spatial\tformatSpatialIndexingNotice\tgenerated\t",
        "spatial\treportSpatialIndexing\tgenerated\t",
    ] {
        assert!(
            ROOT_CENSUS.lines().any(|candidate| candidate == line),
            "{line}"
        );
    }
}
