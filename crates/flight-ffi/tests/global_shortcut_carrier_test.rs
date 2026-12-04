//! A successful shortcut-create outcome exposes one canonical shared handle. Signal access locks
//! that handle instead of mixing it with raw `GlobalShortcut *` pointers.

use std::fs;
use std::path::Path;

fn generated(name: &str) -> String {
    return fs::read_to_string(Path::new(env!("OUT_DIR")).join(name)).unwrap();
}

#[test]
fn create_outcome_seeds_the_canonical_shortcut_signal_owner() {
    let wrappers = generated("ffi_generated.rs");
    let header = generated("flight_ffi.h");
    let graph = generated("ffi_reachability_graph.tsv");
    let inventory = generated("signal_inventory.txt");

    assert!(wrappers.contains(
        "pub unsafe extern \"C\" fn flight_get_create_global_shortcut_outcome_shortcut(outcome: *const flight_sdk::CreateGlobalShortcutOutcome) -> *mut std::ffi::c_void {\n    if outcome.is_null() { return std::ptr::null_mut(); }\n    match unsafe { &*outcome } {\n        flight_sdk::CreateGlobalShortcutOutcome::Created(created) => Box::into_raw(Box::new(created.shortcut.clone())) as *mut std::ffi::c_void,\n        flight_sdk::CreateGlobalShortcutOutcome::Unparseable(_) => std::ptr::null_mut(),\n    }\n}"
    ));
    assert!(wrappers.contains(
        "pub unsafe extern \"C\" fn flight_retain_global_shortcut_on_trigger(owner: *const std::ffi::c_void) -> *mut flight_sdk::Signal<()> {\n    if owner.is_null() { return std::ptr::null_mut(); }\n    let owner = unsafe { &*(owner as *const flight_sdk::Ref<flight_sdk::GlobalShortcut>) };\n    let owner = owner.read().unwrap();"
    ));
    assert!(wrappers.contains(
        "pub unsafe extern \"C\" fn flight_connect_global_shortcut_on_trigger(owner: *const std::ffi::c_void"
    ));
    assert!(wrappers.contains(
        "let owner = unsafe { &*(owner as *const flight_sdk::Ref<flight_sdk::GlobalShortcut>) };\n    let guard = owner.read().unwrap();\n    let signal = &guard.on_trigger as *const flight_sdk::Signal<()>;"
    ));

    assert!(header.contains(
        "/* Caller owns the return value; call flight_free_global_shortcut_ref when done. */\nvoid * flight_get_create_global_shortcut_outcome_shortcut(void * arg0);"
    ));
    assert!(header.contains("void flight_free_global_shortcut_ref(void * arg0);"));
    assert!(!header.contains("void flight_free_global_shortcut(void * arg0);"));
    assert!(!header.contains("flight_get_global_shortcut_on_trigger"));

    for row in [
        "function|flight_get_create_global_shortcut_outcome_shortcut|surface|reachable|-\nconsume|flight_get_create_global_shortcut_outcome_shortcut|Box<flight_sdk::CreateGlobalShortcutOutcome>\nproduce|flight_get_create_global_shortcut_outcome_shortcut|Box<flight_sdk::Ref<flight_sdk::GlobalShortcut>>",
        "function|flight_connect_global_shortcut_on_trigger|support|reachable|-\nconsume|flight_connect_global_shortcut_on_trigger|Box<flight_sdk::Ref<flight_sdk::GlobalShortcut>>",
        "function|flight_retain_global_shortcut_on_trigger|support|reachable|-\nconsume|flight_retain_global_shortcut_on_trigger|Box<flight_sdk::Ref<flight_sdk::GlobalShortcut>>\nproduce|flight_retain_global_shortcut_on_trigger|Box<flight_sdk::Signal<()>>",
        "function|flight_free_global_shortcut_ref|support|reachable|-\nconsume|flight_free_global_shortcut_ref|Box<flight_sdk::Ref<flight_sdk::GlobalShortcut>>",
    ] {
        assert!(
            graph.contains(row),
            "missing shortcut carrier graph row: {row}"
        );
    }
    assert!(inventory.contains("producer|flight-shortcut|GlobalShortcut.on_trigger|ref-connect"));
}
