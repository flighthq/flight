//! Pins texture-atlas registration to the existing owned Arc entry carrier.

#[allow(dead_code)]
#[path = "../textureatlas_format_handles.rs"]
mod textureatlas_format_handles;

const GENERATED: &str = include_str!(concat!(env!("OUT_DIR"), "/ffi_generated.rs"));
const GRAPH: &str = include_str!(concat!(env!("OUT_DIR"), "/ffi_reachability_graph.tsv"));
const HEADER: &str = include_str!(concat!(env!("OUT_DIR"), "/flight_ffi.h"));
const ROOT_CENSUS: &str = include_str!(concat!(env!("OUT_DIR"), "/ffi_root_census.tsv"));

#[test]
fn textureatlas_registry_entry_arc_has_one_typed_owned_carrier() {
    let entry = "std::sync::Arc<flight_sdk::TextureAtlasFormatEntry>";
    assert!(GENERATED.contains(&format!(
        "fn flight_clone_aseprite_texture_atlas_format_entry() -> *mut {entry}"
    )));
    assert!(GENERATED.contains(&format!(
        "fn flight_register_texture_atlas_format(registry: *mut flight_sdk::TextureAtlasFormatRegistry, kind: *const std::ffi::c_char, entry: *const {entry})"
    )));
    assert!(GENERATED.contains(
        "if entry.is_null() { return; }\n    let Some(ffi_text_kind)"
    ));
    assert!(GENERATED.contains("unsafe { (*entry).clone() }"));
    assert!(!GENERATED.contains(&format!("entry as *const {entry}")));

    for line in [
        format!(
            "produce|flight_clone_aseprite_texture_atlas_format_entry|Box<{entry}>"
        ),
        "function|flight_clone_aseprite_texture_atlas_format_entry|surface|reachable|-"
            .to_string(),
        "function|flight_register_texture_atlas_format|surface|reachable|-".to_string(),
        "function|flight_free_texture_atlas_format_entry_arc|support|reachable|-".to_string(),
    ] {
        assert!(GRAPH.lines().any(|candidate| candidate == line), "{line}");
    }
    assert!(HEADER.contains(
        "flight_register_texture_atlas_format(void * arg0, const char * arg1, void * arg2 /* cloned; caller retains its handle */)"
    ));
    assert!(HEADER.contains(
        "void * flight_clone_aseprite_texture_atlas_format_entry(void);"
    ));
    assert!(ROOT_CENSUS.lines().any(|line| {
        line == "textureatlas-formats\tregisterTextureAtlasFormat\tgenerated\t"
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
    assert!(typed.contains(
        "entry: *const std::sync::Arc<flight_sdk::TextureAtlasFormatEntry>"
    ));
    assert!(typed.contains("if entry.is_null() { return; }"));
    assert!(typed.contains("register(unsafe { (*entry).clone() });"));
}
