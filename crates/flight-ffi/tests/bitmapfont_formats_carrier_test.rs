//! Pins bitmap-font registration to one owned Arc carrier while preserving the existing lookup's
//! owned plain-entry ABI.

#[allow(dead_code)]
#[path = "../bitmapfont_format_handles.rs"]
mod bitmapfont_format_handles;

const GENERATED: &str = include_str!(concat!(env!("OUT_DIR"), "/ffi_generated.rs"));
const GRAPH: &str = include_str!(concat!(env!("OUT_DIR"), "/ffi_reachability_graph.tsv"));
const HEADER: &str = include_str!(concat!(env!("OUT_DIR"), "/flight_ffi.h"));
const ROOT_CENSUS: &str = include_str!(concat!(env!("OUT_DIR"), "/ffi_root_census.tsv"));

#[test]
fn bitmapfont_registry_entry_arc_has_one_typed_owned_carrier() {
    let entry = "std::sync::Arc<flight_sdk::BitmapFontFormatEntry>";
    assert!(GENERATED.contains(&format!(
        "fn flight_clone_bm_font_text_format_entry(guard_state: *const flight_sdk::BitmapFontGuardStateRef) -> *mut {entry}"
    )));
    assert!(GENERATED.contains(&format!(
        "fn flight_register_bitmap_font_format(registry: *mut flight_sdk::BitmapFontFormatRegistry, kind: *const std::ffi::c_char, entry: *const {entry})"
    )));
    assert!(GENERATED.contains("if entry.is_null() { return; }\n    let Some(ffi_text_kind)"));
    assert!(GENERATED.contains("unsafe { (*entry).clone() }"));
    assert!(!GENERATED.contains(&format!("entry as *const {entry}")));

    // Lookup intentionally remains an owned clone of the plain entry. Arbitrary registry state may
    // hold only caller-registered callables, so lookup is not the registrar's reachability seed.
    assert!(GENERATED.contains(
        "flight-ffi ownership|owned-return|flight_free_bitmap_font_format_entry|flight_sdk::BitmapFontFormatEntry"
    ));
    assert!(GENERATED.contains(
        "fn flight_get_bitmap_font_format(registry: *const flight_sdk::BitmapFontFormatRegistry, kind: *const std::ffi::c_char) -> *mut flight_sdk::BitmapFontFormatEntry"
    ));

    for line in [
        format!("produce|flight_clone_bm_font_text_format_entry|Box<{entry}>"),
        "function|flight_clone_bm_font_text_format_entry|surface|reachable|-".to_string(),
        "function|flight_register_bitmap_font_format|surface|reachable|-".to_string(),
        "function|flight_free_bitmap_font_format_entry_arc|support|reachable|-".to_string(),
    ] {
        assert!(GRAPH.lines().any(|candidate| candidate == line), "{line}");
    }
    assert!(HEADER.contains(
        "flight_register_bitmap_font_format(void * arg0, const char * arg1, void * arg2 /* cloned; caller retains its handle */)"
    ));
    assert!(HEADER.contains("void * flight_clone_bm_font_text_format_entry(void * arg0);"));
    assert!(
        ROOT_CENSUS
            .lines()
            .any(|line| { line == "bitmapfont-formats\tregisterBitmapFontFormat\tgenerated\t" })
    );
}

#[test]
fn bitmapfont_entry_rewriter_refuses_signature_drift() {
    let raw = r#"#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_register_bitmap_font_format(registry: *mut flight_sdk::BitmapFontFormatRegistry, kind: *const std::ffi::c_char, entry: *const std::ffi::c_void) {
    if registry.is_null() { return; }
    register(unsafe { (*(entry as *const std::sync::Arc<flight_sdk::BitmapFontFormatEntry>)).clone() });
}
"#;
    let typed = bitmapfont_format_handles::type_entry_arc_handles(raw);
    assert!(typed.contains("entry: *const std::sync::Arc<flight_sdk::BitmapFontFormatEntry>"));
    assert!(typed.contains("if entry.is_null() { return; }"));
    assert!(typed.contains("register(unsafe { (*entry).clone() });"));
}
