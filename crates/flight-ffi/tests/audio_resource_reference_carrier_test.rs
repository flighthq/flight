//! Pins audio reference explanation, search and reset to one owned named external reference.

const GENERATED: &str = include_str!(concat!(env!("OUT_DIR"), "/ffi_generated.rs"));
const GRAPH: &str = include_str!(concat!(env!("OUT_DIR"), "/ffi_reachability_graph.tsv"));
const HEADER: &str = include_str!(concat!(env!("OUT_DIR"), "/flight_ffi.h"));
const ROOT_CENSUS: &str = include_str!(concat!(env!("OUT_DIR"), "/ffi_root_census.tsv"));

#[test]
fn audio_resource_reference_has_one_owned_fixed_carrier() {
    let reference = "flight_sdk::AudioResourceReference";
    assert!(GENERATED.contains(&format!(
        "fn flight_create_named_external_audio_resource_reference() -> *mut {reference}"
    )));
    assert!(GENERATED.contains(&format!(
        "fn flight_free_audio_resource_reference(ptr: *mut {reference})"
    )));

    for line in [
        format!("produce|flight_create_named_external_audio_resource_reference|Box<{reference}>"),
        "function|flight_create_named_external_audio_resource_reference|surface|reachable|-"
            .to_string(),
        "function|flight_explain_audio_resource_reference_resolution|surface|reachable|-"
            .to_string(),
        "function|flight_find_audio_resource_reference_by_name|surface|reachable|-".to_string(),
        "function|flight_reset_failed_audio_resource_reference|surface|reachable|-".to_string(),
        "function|flight_free_audio_resource_reference|support|reachable|-".to_string(),
    ] {
        assert!(GRAPH.lines().any(|candidate| candidate == line), "{line}");
    }
    assert!(HEADER.contains("flight_create_named_external_audio_resource_reference"));
    // Resolving needs the decode capabilities an audio codecs host lends; the fetch is C-built.
    let resolve = if cfg!(feature = "host-audio-codecs") {
        "audio\tresolveAudioResourceReference\tgenerated\t"
    } else {
        "audio\tresolveAudioResourceReference\tactionable\tunreachable_carrier"
    };
    for line in [
        "audio\texplainAudioResourceReferenceResolution\tgenerated\t",
        "audio\tfindAudioResourceReferenceByName\tgenerated\t",
        "audio\tresetFailedAudioResourceReference\tgenerated\t",
        resolve,
    ] {
        assert!(
            ROOT_CENSUS.lines().any(|candidate| candidate == line),
            "{line}"
        );
    }
}
