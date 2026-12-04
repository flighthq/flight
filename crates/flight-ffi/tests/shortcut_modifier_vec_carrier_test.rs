//! Pins accelerator parsing to one declared tagged Vec<ShortcutModifier> family.

const GENERATED: &str = include_str!(concat!(env!("OUT_DIR"), "/ffi_generated.rs"));
const GRAPH: &str = include_str!(concat!(env!("OUT_DIR"), "/ffi_reachability_graph.tsv"));
const HEADER: &str = include_str!(concat!(env!("OUT_DIR"), "/flight_ffi.h"));
const ROOT_CENSUS: &str = include_str!(concat!(env!("OUT_DIR"), "/ffi_root_census.tsv"));

#[test]
fn shortcut_modifier_vec_has_one_declared_tagged_carrier() {
    let element = "flight_sdk::ShortcutModifier";
    let handle = format!("FfiVecHandle<{element}>");
    assert!(GENERATED.contains(&format!(
        "fn flight_vec_shortcut_modifier_create() -> *mut {handle}"
    )));
    assert!(GENERATED.contains(&format!(
        "fn flight_get_accelerator_modifiers(out: *mut {handle}"
    )));
    assert!(GENERATED.contains(&format!(
        "fn flight_vec_shortcut_modifier_push(handle: *mut {handle}, value: u32) -> bool"
    )));
    assert!(GENERATED.contains(&format!(
        "fn flight_vec_shortcut_modifier_get(handle: *const {handle}, index: usize, out: *mut u32) -> bool"
    )));
    assert!(!GENERATED.contains(&format!(
        "value: *const {element}) -> bool"
    )));
    assert!(HEADER.contains(
        "bool flight_vec_shortcut_modifier_push(void * arg0, uint32_t arg1);"
    ));
    assert!(HEADER.contains(
        "bool flight_vec_shortcut_modifier_get(void * arg0, size_t arg1, uint32_t * arg2);"
    ));

    for line in [
        format!("produce|flight_vec_shortcut_modifier_create|Box<{handle}>"),
        "function|flight_vec_shortcut_modifier_create|support|reachable|-".to_string(),
        "function|flight_get_accelerator_modifiers|surface|reachable|-".to_string(),
        "function|flight_vec_shortcut_modifier_free|support|reachable|-".to_string(),
    ] {
        assert!(GRAPH.lines().any(|candidate| candidate == line), "{line}");
    }
    for symbol in [
        "flight_vec_shortcut_modifier_create",
        "flight_vec_shortcut_modifier_push",
        "flight_vec_shortcut_modifier_len",
        "flight_vec_shortcut_modifier_get",
        "flight_vec_shortcut_modifier_free",
    ] {
        assert!(HEADER.contains(symbol), "{symbol}");
    }
    assert!(
        ROOT_CENSUS
            .lines()
            .any(|line| line == "shortcut\tgetAcceleratorModifiers\tgenerated\t")
    );
}
