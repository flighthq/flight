//! Focused reachability proofs for SWF carrier families.

use std::fs;
use std::path::Path;

fn generated(name: &str) -> String {
    return fs::read_to_string(Path::new(env!("OUT_DIR")).join(name)).unwrap();
}

#[test]
fn parse_options_unlock_swf_document_consumers() {
    let wrappers = generated("ffi_generated.rs");
    let header = generated("flight_ffi.h");
    let graph = generated("ffi_reachability_graph.tsv");
    let census = generated("ffi_root_census.tsv");

    let create = wrappers
        .split_once("fn flight_create_swf_parse_options_with_all_handlers(")
        .unwrap()
        .1
        .split_once("\n}\n")
        .unwrap()
        .0;
    assert!(create.contains("SWF_ALL_TAG_HANDLERS.clone()"));
    assert!(create.contains("deflate: None"));
    assert!(create.contains("lzma: None"));
    assert!(header.contains("flight_create_swf_parse_options_with_all_handlers"));
    assert!(header.contains("flight_free_swf_parse_options"));

    for row in [
        "function|flight_create_swf_parse_options_with_all_handlers|support|reachable|-",
        "produce|flight_create_swf_parse_options_with_all_handlers|Box<flight_sdk::swf::contract::SwfParseOptions>",
        "function|flight_create_scene2d_from_swf|surface|reachable|-",
        "function|flight_create_scene2d_import_from_swf|surface|reachable|-",
        "function|flight_create_scene2d_symbol_from_swf|surface|reachable|-",
        "function|flight_merge_swf_parse_options|surface|reachable|-",
        "function|flight_read_swf_exported_symbol_names|surface|reachable|-",
        "function|flight_register_swf_scene2d_document_importer|surface|reachable|-",
    ] {
        assert!(graph.lines().any(|actual| actual == row), "missing {row}");
    }

    for root in [
        "createScene2DFromSwf",
        "createScene2DImportFromSwf",
        "createScene2DSymbolFromSwf",
        "mergeSwfParseOptions",
        "readSwfExportedSymbolNames",
        "registerSwfScene2DDocumentImporter",
    ] {
        let row = format!("swf\t{root}\tgenerated\t");
        assert!(census.lines().any(|actual| actual == row), "missing {row}");
    }
}
