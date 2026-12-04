//! Pins token resolution and substitution to one owned empty Flight Document scene.

const GENERATED: &str = include_str!(concat!(env!("OUT_DIR"), "/ffi_generated.rs"));
const GRAPH: &str = include_str!(concat!(env!("OUT_DIR"), "/ffi_reachability_graph.tsv"));
const HEADER: &str = include_str!(concat!(env!("OUT_DIR"), "/flight_ffi.h"));
const ROOT_CENSUS: &str = include_str!(concat!(env!("OUT_DIR"), "/ffi_root_census.tsv"));

#[test]
fn token_scene_has_one_owned_fixed_carrier() {
    let scene = "flight_sdk::FlightDocumentScene";
    assert!(GENERATED.contains(&format!(
        "fn flight_create_empty_flight_document_scene() -> *mut {scene}"
    )));
    assert!(GENERATED.contains(&format!(
        "fn flight_free_flight_document_scene(ptr: *mut {scene})"
    )));

    for line in [
        format!("produce|flight_create_empty_flight_document_scene|Box<{scene}>"),
        "function|flight_create_empty_flight_document_scene|surface|reachable|-".to_string(),
        "function|flight_explain_flight_document_scene_token_resolution|surface|reachable|-"
            .to_string(),
        "function|flight_resolve_flight_document_scene_tokens|surface|reachable|-".to_string(),
        "function|flight_explain_flight_document_scene_token_substitution|surface|reachable|-"
            .to_string(),
        "function|flight_substitute_flight_document_scene_tokens|surface|reachable|-".to_string(),
        "function|flight_free_flight_document_scene|support|reachable|-".to_string(),
    ] {
        assert!(GRAPH.lines().any(|candidate| candidate == line), "{line}");
    }
    assert!(HEADER.contains("flight_create_empty_flight_document_scene"));
    for line in [
        "tokens\texplainFlightDocumentSceneTokenResolution\tgenerated\t",
        "tokens\texplainFlightDocumentSceneTokenSubstitution\tgenerated\t",
        "tokens\tresolveFlightDocumentSceneTokens\tgenerated\t",
        "tokens\tsubstituteFlightDocumentSceneTokens\tgenerated\t",
    ] {
        assert!(
            ROOT_CENSUS.lines().any(|candidate| candidate == line),
            "{line}"
        );
    }
}
