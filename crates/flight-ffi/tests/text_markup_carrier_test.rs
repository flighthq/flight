//! Pins markup tag registration to an owned handler value cloned from the canonical dialect.

const GENERATED: &str = include_str!(concat!(env!("OUT_DIR"), "/ffi_generated.rs"));
const GRAPH: &str = include_str!(concat!(env!("OUT_DIR"), "/ffi_reachability_graph.tsv"));
const HEADER: &str = include_str!(concat!(env!("OUT_DIR"), "/flight_ffi.h"));
const ROOT_CENSUS: &str = include_str!(concat!(env!("OUT_DIR"), "/ffi_root_census.tsv"));

#[test]
fn text_markup_handler_has_one_owned_clone_carrier() {
    let handler = "flight_sdk::text_markup::contract::MarkupTagHandler";
    assert!(GENERATED.contains(&format!(
        "fn flight_clone_bold_markup_tag_handler() -> *mut {handler}"
    )));
    assert!(GENERATED.contains(&format!(
        "fn flight_free_markup_tag_handler(ptr: *mut {handler})"
    )));
    assert!(GENERATED.contains(&format!(
        "fn flight_register_markup_tag(registry: *mut flight_sdk::text_markup::contract::MarkupTagRegistry, name: *const std::ffi::c_char, handler: *const {handler})"
    )));
    assert!(GENERATED.contains("if handler.is_null() { return; }"));
    assert!(GENERATED.contains("unsafe { (*handler).clone() }"));

    for line in [
        format!("produce|flight_clone_bold_markup_tag_handler|Box<{handler}>"),
        "function|flight_clone_bold_markup_tag_handler|surface|reachable|-".to_string(),
        "function|flight_register_markup_tag|surface|reachable|-".to_string(),
        "function|flight_free_markup_tag_handler|support|reachable|-".to_string(),
    ] {
        assert!(GRAPH.lines().any(|candidate| candidate == line), "{line}");
    }
    assert!(HEADER.contains("void * flight_clone_bold_markup_tag_handler(void);"));
    assert!(HEADER.contains(
        "flight_register_markup_tag(void * arg0, const char * arg1, void * arg2 /* cloned; caller retains its handle */)"
    ));
    assert!(ROOT_CENSUS
        .lines()
        .any(|line| line == "text-markup\tregisterMarkupTag\tgenerated\t"));
}
