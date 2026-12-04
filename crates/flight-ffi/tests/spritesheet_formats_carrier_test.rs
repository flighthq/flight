//! Pins the Starling spritesheet result as one owned aggregate whose data, document and
//! sub-textures cross only as borrowed views.

const GENERATED: &str = include_str!(concat!(env!("OUT_DIR"), "/ffi_generated.rs"));
const GRAPH: &str = include_str!(concat!(env!("OUT_DIR"), "/ffi_reachability_graph.tsv"));
const HEADER: &str = include_str!(concat!(env!("OUT_DIR"), "/flight_ffi.h"));
const ROOT_CENSUS: &str = include_str!(concat!(env!("OUT_DIR"), "/ffi_root_census.tsv"));

#[test]
fn starling_parse_result_lends_its_fields_and_sub_textures() {
    assert!(GENERATED.contains(
        "flight-ffi ownership|owned-return|flight_free_starling_parsed|flight_sdk::StarlingParsed"
    ));
    assert!(GENERATED.contains(
        "fn flight_parse_starling_spritesheet_document(xml: *const std::ffi::c_char"
    ));
    assert!(GENERATED.contains(
        "fn flight_free_starling_parsed(ptr: *mut flight_sdk::StarlingParsed)"
    ));

    for (accessor, returned) in [
        ("flight_get_starling_parsed_data", "SpritesheetData"),
        ("flight_get_starling_parsed_data_mut", "SpritesheetData"),
        ("flight_get_starling_parsed_document", "StarlingDocument"),
        (
            "flight_get_starling_parsed_document_mut",
            "StarlingDocument",
        ),
    ] {
        assert!(GENERATED.contains(&format!("fn {accessor}(")));
        assert!(GENERATED.contains(&format!("flight_sdk::{returned}")));
        assert!(HEADER.contains(accessor));
        assert!(GRAPH.lines().any(|line| {
            line == format!("function|{accessor}|support|reachable|-")
        }));
    }

    for accessor in [
        "flight_get_starling_document_sub_textures_len",
        "flight_get_starling_document_sub_textures_at",
        "flight_get_starling_document_sub_textures_at_mut",
    ] {
        assert!(GENERATED.contains(&format!("fn {accessor}(")));
        assert!(HEADER.contains(accessor));
        assert!(GRAPH.lines().any(|line| {
            line == format!("function|{accessor}|surface|reachable|-")
        }));
    }

    assert!(HEADER.contains("The pointer has no matching free"));
    assert!(HEADER.contains("Any other call through the StarlingParsed owner"));
    for root in [
        "parseStarlingSpritesheet",
        "parseStarlingSpritesheetDocument",
    ] {
        assert!(ROOT_CENSUS
            .lines()
            .any(|line| line == format!("spritesheet-formats\t{root}\tgenerated\t")));
    }
}
