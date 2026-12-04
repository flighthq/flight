//! Pins the shared borrowed Unknown carrier across resource failures and Scene3D predicates.

const GENERATED: &str = include_str!(concat!(env!("OUT_DIR"), "/ffi_generated.rs"));
const GRAPH: &str = include_str!(concat!(env!("OUT_DIR"), "/ffi_reachability_graph.tsv"));
const HEADER: &str = include_str!(concat!(env!("OUT_DIR"), "/flight_ffi.h"));
const ROOT_CENSUS: &str = include_str!(concat!(env!("OUT_DIR"), "/ffi_root_census.tsv"));

#[test]
fn audio_resource_failure_has_one_owned_null_unknown_carrier() {
    assert!(GENERATED.contains(
        "fn flight_create_null_unknown() -> *mut flight_sdk::Unknown"
    ));
    assert!(GENERATED.contains(
        "fn flight_free_unknown(ptr: *mut flight_sdk::Unknown)"
    ));
    assert!(GENERATED.contains(
        "fn flight_create_audio_resource_failure(cause: *const flight_sdk::Unknown)"
    ));
    assert!(GENERATED.contains("if cause.is_null() { return std::ptr::null_mut(); }"));

    for line in [
        "produce|flight_create_null_unknown|Box<flight_sdk::Unknown>",
        "function|flight_create_null_unknown|surface|reachable|-",
        "function|flight_create_audio_resource_failure|surface|reachable|-",
        "function|flight_free_unknown|support|reachable|-",
        "function|flight_get_audio_resource_failure_kind|surface|reachable|-",
        "function|flight_get_audio_resource_failure_message|surface|reachable|-",
        "function|flight_has_audio_resource_failure_name|surface|reachable|-",
        "function|flight_create_image_resource_failure|surface|reachable|-",
        "function|flight_is_instanced_mesh|surface|reachable|-",
        "function|flight_is_mesh|surface|reachable|-",
    ] {
        assert!(GRAPH.lines().any(|candidate| candidate == line), "{line}");
    }
    assert!(HEADER.contains("void * flight_create_null_unknown(void);"));
    assert!(HEADER.contains("void * flight_create_audio_resource_failure(void * arg0);"));
    for line in [
        "audio\tcreateAudioResourceFailure\tgenerated\t",
        "image\tcreateImageResourceFailure\tgenerated\t",
        "scene3d\tisInstancedMesh\tgenerated\t",
        "scene3d\tisMesh\tgenerated\t",
    ] {
        assert!(
            ROOT_CENSUS.lines().any(|candidate| candidate == line),
            "{line}"
        );
    }
}
