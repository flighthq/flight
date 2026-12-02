//! Focused reachability proofs for tray carrier families.

use std::fs;
use std::path::Path;

fn generated(name: &str) -> String {
    return fs::read_to_string(Path::new(env!("OUT_DIR")).join(name)).unwrap();
}

#[test]
fn owned_tray_clone_unlocks_icon_consumers() {
    let wrappers = generated("ffi_generated.rs");
    let header = generated("flight_ffi.h");
    let graph = generated("ffi_reachability_graph.tsv");
    let census = generated("ffi_root_census.tsv");

    let clone = wrappers
        .split_once("fn flight_vec_ref_tray_icon_clone(")
        .unwrap()
        .1
        .split_once("\n}\n")
        .unwrap()
        .0;
    assert!(clone.contains("if handle.is_null() { return std::ptr::null_mut(); }"));
    assert!(clone.contains("if handle.tag !="));
    assert!(clone.contains("Box::into_raw(Box::new(handle.values[index].clone()))"));
    assert!(header.contains("flight_vec_ref_tray_icon_clone"));
    assert!(header.contains("flight_free_tray_icon_ref"));

    for row in [
        "function|flight_vec_ref_tray_icon_clone|support|reachable|-",
        "consume|flight_vec_ref_tray_icon_clone|Box<FfiVecRefHandle<flight_sdk::TrayIcon>>",
        "produce|flight_vec_ref_tray_icon_clone|Box<flight_sdk::Ref<flight_sdk::TrayIcon>>",
        "function|flight_destroy_tray_icon|surface|reachable|-",
        "function|flight_is_tray_destroyed|surface|reachable|-",
        "function|flight_is_tray_icon_animating|surface|reachable|-",
        "function|flight_stop_tray_icon_animation|surface|reachable|-",
    ] {
        assert!(graph.lines().any(|actual| actual == row), "missing {row}");
    }

    for root in [
        "destroyTrayIcon",
        "isTrayDestroyed",
        "isTrayIconAnimating",
        "stopTrayIconAnimation",
    ] {
        let row = format!("tray\t{root}\tgenerated\t");
        assert!(census.lines().any(|actual| actual == row), "missing {row}");
    }
}
