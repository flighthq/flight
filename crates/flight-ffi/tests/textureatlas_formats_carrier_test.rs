//! Pins texture-atlas registration to the existing owned Arc entry carrier.

#[allow(dead_code)]
#[path = "../textureatlas_format_handles.rs"]
mod textureatlas_format_handles;

const GENERATED: &str = include_str!(concat!(env!("OUT_DIR"), "/ffi_generated.rs"));
const GRAPH: &str = include_str!(concat!(env!("OUT_DIR"), "/ffi_reachability_graph.tsv"));
const HEADER: &str = include_str!(concat!(env!("OUT_DIR"), "/flight_ffi.h"));
const HL_SHIM: &str = include_str!(concat!(env!("OUT_DIR"), "/flight_hl.c"));
const REACHABILITY_BASELINE: &str = include_str!("ffi_reachability_baseline.tsv");
const ROOT_CENSUS: &str = include_str!(concat!(env!("OUT_DIR"), "/ffi_root_census.tsv"));
const ROOT_RESIDUAL: &str = include_str!(concat!(env!("OUT_DIR"), "/ffi_root_census_residual.tsv"));

#[test]
fn typed_document_values_unlock_both_textureatlas_document_parsers() {
    for symbol in [
        "flight_create_texture_atlas_aseprite_array_document_value",
        "flight_create_texture_atlas_aseprite_hash_document_value",
        "flight_create_texture_atlas_aseprite_document_from_array",
        "flight_create_texture_atlas_aseprite_document_from_hash",
        "flight_parse_texture_atlas_aseprite_document",
        "flight_create_texture_packer_atlas_array_document_value",
        "flight_create_texture_packer_atlas_hash_document_value",
        "flight_create_texture_packer_atlas_document_from_array",
        "flight_create_texture_packer_atlas_document_from_hash",
        "flight_parse_texture_packer_atlas_document",
    ] {
        assert!(GENERATED.contains(symbol), "missing Rust wrapper {symbol}");
        assert!(HEADER.contains(symbol), "missing C declaration {symbol}");
        assert!(
            HL_SHIM.contains(symbol),
            "missing HashLink primitive {symbol}"
        );
    }

    for row in [
        "function|flight_create_texture_atlas_aseprite_array_document_value|surface|reachable|-",
        "produce|flight_create_texture_atlas_aseprite_array_document_value|Box<flight_sdk::TextureAtlasAsepriteArrayDocumentValue>",
        "function|flight_create_texture_atlas_aseprite_hash_document_value|surface|reachable|-",
        "produce|flight_create_texture_atlas_aseprite_document_from_array|Box<flight_sdk::TextureAtlasAsepriteDocument>",
        "produce|flight_create_texture_atlas_aseprite_document_from_hash|Box<flight_sdk::TextureAtlasAsepriteDocument>",
        "function|flight_parse_texture_atlas_aseprite_document|surface|reachable|-",
        "function|flight_create_texture_packer_atlas_array_document_value|surface|reachable|-",
        "produce|flight_create_texture_packer_atlas_array_document_value|Box<flight_sdk::TexturePackerAtlasArrayDocumentValue>",
        "function|flight_create_texture_packer_atlas_hash_document_value|surface|reachable|-",
        "produce|flight_create_texture_packer_atlas_document_from_array|Box<flight_sdk::TexturePackerAtlasDocument>",
        "produce|flight_create_texture_packer_atlas_document_from_hash|Box<flight_sdk::TexturePackerAtlasDocument>",
        "function|flight_parse_texture_packer_atlas_document|surface|reachable|-",
    ] {
        assert!(GRAPH.lines().any(|actual| actual == row), "missing {row}");
    }

    for root in [
        "parseTextureAtlasAsepriteDocument",
        "parseTexturePackerAtlasDocument",
    ] {
        let generated = format!("textureatlas-formats\t{root}\tgenerated\t");
        assert!(
            ROOT_CENSUS.lines().any(|actual| actual == generated),
            "missing {generated}"
        );
        assert!(
            !ROOT_RESIDUAL
                .lines()
                .any(|actual| actual.starts_with(&format!("textureatlas-formats\t{root}\t"))),
            "{root} remained residual"
        );
    }

    for carrier in [
        "*const flight_sdk::TextureAtlasAsepriteArrayDocumentValue",
        "*const flight_sdk::TextureAtlasAsepriteHashDocumentValue",
        "*const flight_sdk::TexturePackerAtlasArrayDocumentValue",
        "*const flight_sdk::TexturePackerAtlasHashDocumentValue",
        "Box<flight_sdk::TextureAtlasAsepriteDocument>",
        "Box<flight_sdk::TexturePackerAtlasDocument>",
    ] {
        assert!(
            !REACHABILITY_BASELINE
                .lines()
                .any(|line| line == format!("carrier|1|{carrier}")),
            "stale blocking carrier {carrier}"
        );
    }
    for function in [
        "flight_create_texture_atlas_aseprite_document_from_array",
        "flight_create_texture_atlas_aseprite_document_from_hash",
        "flight_create_texture_packer_atlas_document_from_array",
        "flight_create_texture_packer_atlas_document_from_hash",
        "flight_parse_texture_atlas_aseprite_document",
        "flight_parse_texture_packer_atlas_document",
    ] {
        assert!(
            !REACHABILITY_BASELINE
                .lines()
                .any(|line| line.starts_with(&format!("unreachable|{function}|"))),
            "stale unreachable ceiling for {function}"
        );
    }
}

#[test]
fn textureatlas_registry_entry_arc_has_one_typed_owned_carrier() {
    let entry = "std::sync::Arc<flight_sdk::TextureAtlasFormatEntry>";
    assert!(GENERATED.contains(&format!(
        "fn flight_clone_aseprite_texture_atlas_format_entry() -> *mut {entry}"
    )));
    assert!(GENERATED.contains(&format!(
        "fn flight_register_texture_atlas_format(registry: *mut flight_sdk::TextureAtlasFormatRegistry, kind: *const std::ffi::c_char, entry: *const {entry})"
    )));
    assert!(GENERATED.contains("if entry.is_null() { return; }\n    let Some(ffi_text_kind)"));
    assert!(GENERATED.contains("unsafe { (*entry).clone() }"));
    assert!(!GENERATED.contains(&format!("entry as *const {entry}")));

    for line in [
        format!("produce|flight_clone_aseprite_texture_atlas_format_entry|Box<{entry}>"),
        "function|flight_clone_aseprite_texture_atlas_format_entry|surface|reachable|-".to_string(),
        "function|flight_register_texture_atlas_format|surface|reachable|-".to_string(),
        "function|flight_free_texture_atlas_format_entry_arc|support|reachable|-".to_string(),
    ] {
        assert!(GRAPH.lines().any(|candidate| candidate == line), "{line}");
    }
    assert!(HEADER.contains(
        "flight_register_texture_atlas_format(void * arg0, const char * arg1, void * arg2 /* cloned; caller retains its handle */)"
    ));
    assert!(HEADER.contains("void * flight_clone_aseprite_texture_atlas_format_entry(void);"));
    assert!(
        ROOT_CENSUS.lines().any(|line| {
            line == "textureatlas-formats\tregisterTextureAtlasFormat\tgenerated\t"
        })
    );
    assert!(
        !ROOT_RESIDUAL
            .lines()
            .any(|line| { line.starts_with("textureatlas-formats\tregisterTextureAtlasFormat\t") })
    );
    assert!(!REACHABILITY_BASELINE.lines().any(|line| {
        line == "carrier|1|Box<std::sync::Arc<flight_sdk::TextureAtlasFormatEntry>>"
            || line.starts_with("unreachable|flight_register_texture_atlas_format|")
    }));
}

#[test]
fn textureatlas_entry_rewriter_refuses_signature_drift() {
    let raw = r#"#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_register_texture_atlas_format(registry: *mut flight_sdk::TextureAtlasFormatRegistry, kind: *const std::ffi::c_char, entry: *const std::ffi::c_void) {
    if registry.is_null() { return; }
    register(unsafe { (*(entry as *const std::sync::Arc<flight_sdk::TextureAtlasFormatEntry>)).clone() });
}
"#;
    let typed = textureatlas_format_handles::type_entry_arc_handles(raw);
    assert!(typed.contains("entry: *const std::sync::Arc<flight_sdk::TextureAtlasFormatEntry>"));
    assert!(typed.contains("if entry.is_null() { return; }"));
    assert!(typed.contains("register(unsafe { (*entry).clone() });"));
}
