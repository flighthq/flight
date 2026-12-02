//! Focused reachability proofs for font-formats carrier families.

use std::fs;
use std::path::Path;

fn generated(name: &str) -> String {
    return fs::read_to_string(Path::new(env!("OUT_DIR")).join(name)).unwrap();
}

#[test]
fn cff_index_entry_unlocks_charstring_execution() {
    let wrappers = generated("ffi_generated.rs");
    let header = generated("flight_ffi.h");
    let graph = generated("ffi_reachability_graph.tsv");
    let census = generated("ffi_root_census.tsv");

    assert!(wrappers.contains("fn flight_create_cff_index_entry("));
    assert!(wrappers.contains(
        "fn flight_run_cff_charstring(out: *mut std::ffi::c_void, bytes_ptr: *const u8, bytes_len: usize, charstring: *const flight_sdk::CffIndexEntry, local_subrs: *const FfiVecHandle<flight_sdk::CffIndexEntry>, global_subrs: *const FfiVecHandle<flight_sdk::CffIndexEntry>)"
    ));
    assert!(header.contains("flight_create_cff_index_entry"));
    assert!(header.contains("flight_free_cff_index_entry"));
    assert!(header.contains("flight_vec_cff_index_entry_create"));

    for row in [
        "function|flight_create_cff_index_entry|support|reachable|-",
        "produce|flight_create_cff_index_entry|Box<flight_sdk::CffIndexEntry>",
        "function|flight_vec_cff_index_entry_create|support|reachable|-",
        "produce|flight_vec_cff_index_entry_create|Box<FfiVecHandle<flight_sdk::CffIndexEntry>>",
        "function|flight_run_cff_charstring|surface|reachable|-",
        "function|flight_free_cff_index_entry|support|reachable|-",
    ] {
        assert!(graph.lines().any(|actual| actual == row), "missing {row}");
    }

    assert!(
        census
            .lines()
            .any(|actual| actual == "font-formats\trunCffCharstring\tgenerated\t")
    );
}

#[test]
fn synthetic_sfnt_directory_unlocks_open_type_readers() {
    let wrappers = generated("ffi_generated.rs");
    let header = generated("flight_ffi.h");
    let graph = generated("ffi_reachability_graph.tsv");
    let census = generated("ffi_root_census.tsv");

    assert!(wrappers.contains("fn flight_create_synthetic_sfnt_table_directory("));
    assert!(wrappers.contains("create_synthetic_font(None)"));
    assert!(wrappers.contains("read_sfnt_table_directory(&bytes)"));
    assert!(header.contains("flight_create_synthetic_sfnt_table_directory"));
    assert!(header.contains("flight_free_sfnt_table_directory"));

    for row in [
        "function|flight_create_synthetic_sfnt_table_directory|support|reachable|-",
        "produce|flight_create_synthetic_sfnt_table_directory|Box<flight_sdk::SfntTableDirectory>",
        "function|flight_read_cff_table|surface|reachable|-",
        "function|flight_read_open_type_advances|surface|reachable|-",
        "function|flight_read_open_type_codepoint_map|surface|reachable|-",
        "function|flight_read_open_type_glyph_count|surface|reachable|-",
        "function|flight_read_open_type_glyph_outline|surface|reachable|-",
        "function|flight_read_open_type_glyph_ranges|surface|reachable|-",
        "function|flight_read_open_type_loca_format|surface|reachable|-",
        "function|flight_read_open_type_metrics|surface|reachable|-",
        "function|flight_free_sfnt_table_directory|support|reachable|-",
    ] {
        assert!(graph.lines().any(|actual| actual == row), "missing {row}");
    }

    for root in [
        "readCffTable",
        "readOpenTypeAdvances",
        "readOpenTypeCodepointMap",
        "readOpenTypeGlyphCount",
        "readOpenTypeGlyphOutline",
        "readOpenTypeGlyphRanges",
        "readOpenTypeLocaFormat",
        "readOpenTypeMetrics",
    ] {
        let row = format!("font-formats\t{root}\tgenerated\t");
        assert!(census.lines().any(|actual| actual == row), "missing {row}");
    }
}

#[test]
fn glyph_bounds_unlock_sfnt_glyph_encoders() {
    let wrappers = generated("ffi_generated.rs");
    let header = generated("flight_ffi.h");
    let graph = generated("ffi_reachability_graph.tsv");
    let census = generated("ffi_root_census.tsv");

    assert!(wrappers.contains("fn flight_create_sfnt_glyph_bounds("));
    assert!(wrappers.contains("SfntGlyphBounds {"));
    assert!(header.contains("flight_create_sfnt_glyph_bounds"));
    assert!(header.contains("flight_free_sfnt_glyph_bounds"));

    for row in [
        "function|flight_create_sfnt_glyph_bounds|support|reachable|-",
        "produce|flight_create_sfnt_glyph_bounds|Box<flight_sdk::SfntGlyphBounds>",
        "function|flight_encode_sfnt_composite_glyph|surface|reachable|-",
        "function|flight_encode_sfnt_simple_glyph|surface|reachable|-",
        "function|flight_free_sfnt_glyph_bounds|support|reachable|-",
    ] {
        assert!(graph.lines().any(|actual| actual == row), "missing {row}");
    }

    for root in ["encodeSfntCompositeGlyph", "encodeSfntSimpleGlyph"] {
        let row = format!("font-formats\t{root}\tgenerated\t");
        assert!(census.lines().any(|actual| actual == row), "missing {row}");
    }
}

#[test]
fn sfnt_table_list_unlocks_font_assembly() {
    let wrappers = generated("ffi_generated.rs");
    let header = generated("flight_ffi.h");
    let graph = generated("ffi_reachability_graph.tsv");
    let census = generated("ffi_root_census.tsv");

    assert!(wrappers.contains("fn flight_create_sfnt_font_table("));
    assert!(wrappers.contains(
        "fn flight_assemble_sfnt_font(flavor: u32, tables: *const FfiVecHandle<flight_sdk::SfntFontTable>)"
    ));
    assert!(header.contains("flight_create_sfnt_font_table"));
    assert!(header.contains("flight_free_sfnt_font_table"));
    assert!(header.contains("flight_vec_sfnt_font_table_create"));
    assert!(header.contains("flight_vec_sfnt_font_table_push"));

    for row in [
        "function|flight_create_sfnt_font_table|support|reachable|-",
        "produce|flight_create_sfnt_font_table|Box<flight_sdk::SfntFontTable>",
        "function|flight_vec_sfnt_font_table_create|support|reachable|-",
        "produce|flight_vec_sfnt_font_table_create|Box<FfiVecHandle<flight_sdk::SfntFontTable>>",
        "function|flight_vec_sfnt_font_table_push|support|reachable|-",
        "function|flight_assemble_sfnt_font|surface|reachable|-",
        "function|flight_free_sfnt_font_table|support|reachable|-",
    ] {
        assert!(graph.lines().any(|actual| actual == row), "missing {row}");
    }

    assert!(
        census
            .lines()
            .any(|actual| actual == "font-formats\tassembleSfntFont\tgenerated\t")
    );
}

#[test]
fn synthetic_woff2_streams_unlock_reverse_transform() {
    let wrappers = generated("ffi_generated.rs");
    let header = generated("flight_ffi.h");
    let graph = generated("ffi_reachability_graph.tsv");
    let census = generated("ffi_root_census.tsv");

    assert!(wrappers.contains("fn flight_create_synthetic_woff2_glyf_streams("));
    assert!(wrappers.contains("read_woff2_glyf_streams(&transformed)"));
    assert!(header.contains("flight_create_synthetic_woff2_glyf_streams"));
    assert!(header.contains("flight_free_woff2_glyf_streams"));
    assert!(header.contains("flight_free_woff2_reversed_tables"));

    for row in [
        "function|flight_create_synthetic_woff2_glyf_streams|support|reachable|-",
        "produce|flight_create_synthetic_woff2_glyf_streams|Box<flight_sdk::Woff2GlyfStreams>",
        "function|flight_reverse_woff2_glyf_transform|surface|reachable|-",
        "function|flight_free_woff2_glyf_streams|support|reachable|-",
    ] {
        assert!(graph.lines().any(|actual| actual == row), "missing {row}");
    }

    assert!(
        census.lines().any(|actual| actual
            == "font-formats\treverseWoff2GlyfTransform\tgenerated\t")
    );
}
