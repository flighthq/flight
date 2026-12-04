//! Pins the Starling spritesheet result as one owned aggregate whose data, document and
//! sub-textures cross only as borrowed views.

#[allow(dead_code)]
#[path = "../spritesheet_format_handles.rs"]
mod spritesheet_format_handles;

const GENERATED: &str = include_str!(concat!(env!("OUT_DIR"), "/ffi_generated.rs"));
const GRAPH: &str = include_str!(concat!(env!("OUT_DIR"), "/ffi_reachability_graph.tsv"));
const HEADER: &str = include_str!(concat!(env!("OUT_DIR"), "/flight_ffi.h"));
const ROOT_CENSUS: &str = include_str!(concat!(env!("OUT_DIR"), "/ffi_root_census.tsv"));

#[test]
fn starling_parse_result_lends_its_fields_and_sub_textures() {
    assert!(GENERATED.contains(
        "flight-ffi ownership|owned-return|flight_free_starling_parsed|flight_sdk::StarlingParsed"
    ));
    assert!(
        GENERATED
            .contains("fn flight_parse_starling_spritesheet_document(xml: *const std::ffi::c_char")
    );
    assert!(
        GENERATED.contains("fn flight_free_starling_parsed(ptr: *mut flight_sdk::StarlingParsed)")
    );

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
        assert!(
            GRAPH
                .lines()
                .any(|line| { line == format!("function|{accessor}|support|reachable|-") })
        );
    }

    for accessor in [
        "flight_get_starling_document_sub_textures_len",
        "flight_get_starling_document_sub_textures_at",
        "flight_get_starling_document_sub_textures_at_mut",
    ] {
        assert!(GENERATED.contains(&format!("fn {accessor}(")));
        assert!(HEADER.contains(accessor));
        assert!(
            GRAPH
                .lines()
                .any(|line| { line == format!("function|{accessor}|surface|reachable|-") })
        );
    }

    assert!(HEADER.contains("The pointer has no matching free"));
    assert!(HEADER.contains("Any other call through the StarlingParsed owner"));
    for root in [
        "parseStarlingSpritesheet",
        "parseStarlingSpritesheetDocument",
    ] {
        assert!(
            ROOT_CENSUS
                .lines()
                .any(|line| line == format!("spritesheet-formats\t{root}\tgenerated\t"))
        );
    }
}

#[test]
fn spritesheet_registry_entry_arc_has_one_typed_owned_carrier() {
    let entry = "std::sync::Arc<flight_sdk::SpritesheetFormatEntry>";
    assert!(GENERATED.contains(&format!(
        "fn flight_clone_texture_packer_spritesheet_format_entry() -> *mut {entry}"
    )));
    assert!(GENERATED.contains(&format!(
        "fn flight_register_spritesheet_format(registry: *mut flight_sdk::SpritesheetFormatRegistry, kind: *const std::ffi::c_char, entry: *const {entry})"
    )));
    assert!(GENERATED.contains("if entry.is_null() { return; }\n    let Some(ffi_text_kind)"));
    assert!(GENERATED.contains("unsafe { (*entry).clone() }"));
    assert!(!GENERATED.contains(&format!("entry as *const {entry}")));

    for line in [
        format!("produce|flight_clone_texture_packer_spritesheet_format_entry|Box<{entry}>"),
        "function|flight_clone_texture_packer_spritesheet_format_entry|surface|reachable|-"
            .to_string(),
        "function|flight_register_spritesheet_format|surface|reachable|-".to_string(),
        "function|flight_free_spritesheet_format_entry_arc|support|reachable|-".to_string(),
    ] {
        assert!(GRAPH.lines().any(|candidate| candidate == line), "{line}");
    }
    assert!(HEADER.contains(
        "flight_register_spritesheet_format(void * arg0, const char * arg1, void * arg2 /* cloned; caller retains its handle */)"
    ));
    assert!(
        ROOT_CENSUS
            .lines()
            .any(|line| { line == "spritesheet-formats\tregisterSpritesheetFormat\tgenerated\t" })
    );
}

#[test]
fn spritesheet_entry_rewriter_refuses_signature_drift() {
    let raw = r#"#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_register_spritesheet_format(registry: *mut flight_sdk::SpritesheetFormatRegistry, kind: *const std::ffi::c_char, entry: *const std::ffi::c_void) {
    if registry.is_null() { return; }
    register(unsafe { (*(entry as *const std::sync::Arc<flight_sdk::SpritesheetFormatEntry>)).clone() });
}
"#;
    let typed = spritesheet_format_handles::type_entry_arc_handles(raw);
    assert!(typed.contains("entry: *const std::sync::Arc<flight_sdk::SpritesheetFormatEntry>"));
    assert!(typed.contains("if entry.is_null() { return; }"));
    assert!(typed.contains("register(unsafe { (*entry).clone() });"));
}
