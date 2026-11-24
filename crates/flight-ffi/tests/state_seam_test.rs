//! Root-exported Rust-only D5 constructors use the same owned state-seam lowering as contract-only
//! constructors, without making the constructor part of the TypeScript public perimeter.

use std::fs;
use std::path::Path;

fn generated(name: &str) -> String {
    return fs::read_to_string(Path::new(env!("OUT_DIR")).join(name)).unwrap();
}

#[test]
fn motion_path_direction_uses_its_signed_numeric_union_carrier() {
    let wrappers = generated("ffi_generated.rs");
    let header = generated("flight_ffi.h");
    let shim = generated("flight_hl.c");
    let graph = generated("ffi_reachability_graph.tsv");

    assert!(wrappers.contains(
        "pub unsafe extern \"C\" fn flight_set_motion_path_direction(mp: *mut flight_sdk::MotionPath, direction: i8) {\n    let direction = match direction {\n        1 => flight_sdk::MotionPathDirection::Forward,\n        -1 => flight_sdk::MotionPathDirection::Backward,\n        _ => panic!(\"direction must be 1 or -1, got {}\", direction),\n    };\n    flight_sdk::set_motion_path_direction(unsafe { &mut *mp }, direction);\n}"
    ));
    assert!(header.contains("void flight_set_motion_path_direction(void * arg0, int8_t arg1);"));
    assert!(shim.contains(
        "HL_PRIM void HL_NAME(flight_set_motion_path_direction)(vbyte * arg0, int arg1) { flight_set_motion_path_direction((void *)arg0, (int8_t)arg1); }\nDEFINE_PRIM(_VOID, flight_set_motion_path_direction, _BYTES _I32);"
    ));
    assert!(graph.contains(
        "function|flight_set_motion_path_direction|surface|reachable|-\nconsume|flight_set_motion_path_direction|Box<flight_sdk::MotionPath>\n"
    ));
    assert!(!graph.contains(
        "consume|flight_set_motion_path_direction|*const flight_sdk::MotionPathDirection\n"
    ));
}

#[test]
fn root_exported_effect_padding_constructor_owns_the_borrowed_carrier() {
    let wrappers = generated("ffi_generated.rs");
    let header = generated("flight_ffi.h");
    let graph = generated("ffi_reachability_graph.tsv");
    let stats = generated("ffi_stats.txt");

    assert!(stats.contains("  state seam: flight_create_effect_padding\n"));
    assert!(wrappers.contains(
        "pub unsafe extern \"C\" fn flight_create_effect_padding() -> *mut flight_sdk::EffectPadding {\n    return Box::into_raw(Box::new(flight_sdk::create_effect_padding()));\n}"
    ));
    assert!(header.contains(
        "/* Caller owns the return value; call flight_free_effect_padding when done. */\nvoid * flight_create_effect_padding(void);"
    ));
    assert!(header.contains("void flight_free_effect_padding(void * arg0);"));
    assert!(graph.contains("function|flight_create_effect_padding|surface|reachable|-\n"));
    assert!(
        graph.contains("produce|flight_create_effect_padding|Box<flight_sdk::EffectPadding>\n")
    );
}
