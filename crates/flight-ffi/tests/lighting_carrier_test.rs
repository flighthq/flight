//! Pins LightProbeGrid construction and sampling to a shared LightProbe carrier.

const GENERATED: &str = include_str!(concat!(env!("OUT_DIR"), "/ffi_generated.rs"));
const GRAPH: &str = include_str!(concat!(env!("OUT_DIR"), "/ffi_reachability_graph.tsv"));
const HEADER: &str = include_str!(concat!(env!("OUT_DIR"), "/flight_ffi.h"));
const ROOT_CENSUS: &str = include_str!(concat!(env!("OUT_DIR"), "/ffi_root_census.tsv"));

#[test]
fn light_probe_grid_has_one_owned_shared_probe_carrier() {
    let shared = "flight_sdk::Ref<flight_sdk::LightProbe>";
    assert!(GENERATED.contains(&format!(
        "fn flight_share_light_probe(probe: *const flight_sdk::LightProbe) -> *mut {shared}"
    )));
    assert!(GENERATED.contains(&format!(
        "fn flight_free_light_probe_ref(ptr: *mut {shared})"
    )));
    assert!(GENERATED.contains("if probe.is_null() {"));

    for line in [
        format!("produce|flight_share_light_probe|Box<{shared}>"),
        "function|flight_share_light_probe|surface|reachable|-".to_string(),
        "function|flight_create_light_probe_grid|surface|reachable|-".to_string(),
        "function|flight_get_light_probe_grid_enabled|surface|reachable|-".to_string(),
        "function|flight_sample_light_probe_grid|surface|reachable|-".to_string(),
        "function|flight_set_light_probe_grid_enabled|surface|reachable|-".to_string(),
        "function|flight_free_light_probe_ref|support|reachable|-".to_string(),
    ] {
        assert!(GRAPH.lines().any(|candidate| candidate == line), "{line}");
    }
    assert!(HEADER.contains("flight_share_light_probe"));
    for line in [
        "lighting\tcreateLightProbeGrid\tgenerated\t",
        "lighting\tsampleLightProbeGrid\tgenerated\t",
    ] {
        assert!(
            ROOT_CENSUS.lines().any(|candidate| candidate == line),
            "{line}"
        );
    }
}
