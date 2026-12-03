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

#[test]
fn reader_carrier_unlocks_swf_record_consumers() {
    let wrappers = generated("ffi_generated.rs");
    let header = generated("flight_ffi.h");
    let graph = generated("ffi_reachability_graph.tsv");
    let census = generated("ffi_root_census.tsv");

    let create = wrappers
        .split_once("fn flight_create_swf_reader(")
        .unwrap()
        .1
        .split_once("\n}\n")
        .unwrap()
        .0;
    assert!(create.contains("if source.is_null() { return std::ptr::null_mut(); }"));
    assert!(create.contains("SwfReader::new("));
    assert!(create.contains("&*source }.clone()"));
    assert!(header.contains("flight_create_swf_reader"));
    assert!(header.contains("flight_free_swf_reader"));

    for row in [
        "function|flight_create_swf_reader|support|reachable|-",
        "consume|flight_create_swf_reader|Box<flight_sdk::Ref<Box<[u8]>>>",
        "produce|flight_create_swf_reader|Box<flight_sdk::swf::contract::SwfReader>",
        "function|flight_create_swf_glyph_shape|surface|reachable|-",
        "function|flight_create_swf_morph_shape|surface|reachable|-",
        "function|flight_create_swf_shape|surface|reachable|-",
        "function|flight_read_swf_edit_text_factory|surface|reachable|-",
        "function|flight_read_swf_font_glyph_outline_source|surface|reachable|-",
        "function|flight_read_swf_font_glyphs|surface|reachable|-",
        "function|flight_read_swf_frame_actions|surface|reachable|-",
        "function|flight_read_swf_morph_shape_paths|surface|reachable|-",
    ] {
        assert!(graph.lines().any(|actual| actual == row), "missing {row}");
    }

    for root in [
        "createSwfGlyphShape",
        "createSwfMorphShape",
        "createSwfShape",
        "readSwfEditTextFactory",
        "readSwfFontGlyphOutlineSource",
        "readSwfFontGlyphs",
        "readSwfFrameActions",
        "readSwfMorphShapePaths",
    ] {
        let row = format!("swf\t{root}\tgenerated\t");
        assert!(census.lines().any(|actual| actual == row), "missing {row}");
    }
}

#[test]
fn glyph_outline_source_map_unlocks_text_shape() {
    let wrappers = generated("ffi_generated.rs");
    let header = generated("flight_ffi.h");
    let graph = generated("ffi_reachability_graph.tsv");
    let census = generated("ffi_root_census.tsv");

    let create = wrappers
        .split_once("fn flight_create_glyph_outline_sources_from_swf(")
        .unwrap()
        .1
        .split_once("\n}")
        .unwrap()
        .0;
    assert!(create.contains("Box::into_raw(Box::new(vec))"));
    assert!(wrappers.contains("fn flight_create_glyph_outline_sources_from_swf_result_len("));
    assert!(wrappers.contains("fn flight_create_glyph_outline_sources_from_swf_result_get("));
    assert!(wrappers.contains("fn flight_create_glyph_outline_sources_from_swf_result_get_key("));
    assert!(wrappers.contains("fn flight_create_glyph_outline_sources_from_swf_result_free("));
    assert!(wrappers.contains("fn flight_create_empty_swf_glyph_outline_source_map("));
    assert!(header.contains("flight_create_glyph_outline_sources_from_swf_result_free"));
    assert!(header.contains("flight_create_empty_swf_glyph_outline_source_map"));

    for row in [
        "produce|flight_create_empty_swf_glyph_outline_source_map|Box<std::collections::HashMap<u32,std::sync::Arc<flight_sdk::GlyphOutlineSource>>>",
        "consume|flight_create_swf_text_shape|Box<std::collections::HashMap<u32,std::sync::Arc<flight_sdk::GlyphOutlineSource>>>",
        "function|flight_create_glyph_outline_sources_from_swf|surface|reachable|-",
        "function|flight_create_swf_text_shape|surface|reachable|-",
    ] {
        assert!(graph.lines().any(|actual| actual == row), "missing {row}");
    }

    for root in ["createGlyphOutlineSourcesFromSwf", "createSwfTextShape"] {
        let row = format!("swf\t{root}\tgenerated\t");
        assert!(census.lines().any(|actual| actual == row), "missing {row}");
    }
}

#[test]
fn jpeg_alpha_payload_reaches_host_backed_bitmap_consumer() {
    let wrappers = generated("ffi_generated.rs");
    let header = generated("flight_ffi.h");
    let graph = generated("ffi_reachability_graph.tsv");
    let census = generated("ffi_root_census.tsv");

    assert!(wrappers.contains("fn flight_create_swf_jpeg_alpha_payload("));
    assert!(wrappers.contains("fn flight_free_swf_jpeg_alpha_payload("));
    assert!(header.contains("flight_create_swf_jpeg_alpha_payload"));
    assert!(header.contains("flight_free_swf_jpeg_alpha_payload"));

    for row in [
        "produce|flight_create_swf_jpeg_alpha_payload|Box<flight_sdk::swf::contract::SwfJpegAlphaPayload>",
        "consume|flight_create_swf_jpeg_alpha_bitmap|Box<flight_sdk::swf::contract::SwfJpegAlphaPayload>",
        // The SDK's own SDK_HOST_DECOMPRESS_DEFLATE capability lends the decompressor, so no host
        // policy is needed to reach the consumer.
        "consume|flight_create_swf_jpeg_alpha_bitmap|*const flight_sdk::HostDecompressDeflateCapability",
        "produce|flight_get_sdk_host_decompress_deflate|*const flight_sdk::HostDecompressDeflateCapability",
        "function|flight_create_swf_jpeg_alpha_bitmap|surface|reachable|-",
    ] {
        assert!(graph.lines().any(|actual| actual == row), "missing {row}");
    }

    assert!(
        census
            .lines()
            .any(|actual| actual == "swf\tcreateSwfJpegAlphaBitmap\tgenerated\t")
    );
}

#[test]
fn tagged_filter_outputs_unlock_filter_list() {
    let wrappers = generated("ffi_generated.rs");
    let header = generated("flight_ffi.h");
    let graph = generated("ffi_reachability_graph.tsv");
    let census = generated("ffi_root_census.tsv");

    let read = wrappers
        .split_once("fn flight_read_swf_filter_list(")
        .unwrap()
        .1
        .split_once("\n}")
        .unwrap()
        .0;
    assert!(read.contains("out_effects: *mut FfiVecRefHandle<dyn flight_sdk::Effect>"));
    assert!(read.contains("out_adjustments: *mut FfiVecRefHandle<dyn flight_sdk::Adjustment>",));
    assert!(read.contains("ffi_vec_ref_dyn_effect_values(out_effects)"));
    assert!(read.contains("ffi_vec_ref_dyn_adjustment_values(out_adjustments)"));

    for function in [
        "flight_vec_ref_dyn_effect_create",
        "flight_vec_ref_dyn_effect_len",
        "flight_vec_ref_dyn_effect_get",
        "flight_vec_ref_dyn_effect_free",
        "flight_vec_ref_dyn_adjustment_create",
        "flight_vec_ref_dyn_adjustment_len",
        "flight_vec_ref_dyn_adjustment_get",
        "flight_vec_ref_dyn_adjustment_free",
    ] {
        assert!(wrappers.contains(&format!("fn {function}(")));
        assert!(header.contains(function));
    }

    for row in [
        "produce|flight_vec_ref_dyn_effect_create|Box<FfiVecRefHandle<dyn flight_sdk::Effect>>",
        "produce|flight_vec_ref_dyn_adjustment_create|Box<FfiVecRefHandle<dyn flight_sdk::Adjustment>>",
        "consume|flight_read_swf_filter_list|Box<FfiVecRefHandle<dyn flight_sdk::Effect>>",
        "consume|flight_read_swf_filter_list|Box<FfiVecRefHandle<dyn flight_sdk::Adjustment>>",
        "function|flight_read_swf_filter_list|surface|reachable|-",
    ] {
        assert!(graph.lines().any(|actual| actual == row), "missing {row}");
    }

    assert!(
        census
            .lines()
            .any(|actual| actual == "swf\treadSwfFilterList\tgenerated\t"),
    );
}
