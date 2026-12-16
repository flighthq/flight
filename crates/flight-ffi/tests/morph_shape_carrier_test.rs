//! `PathMorph` has one shared handle representation from construction through retained MorphShape
//! use, so C never passes an unlocked pointee or mixes owned-value and shared-ref lifecycles.

use std::fs;
use std::path::Path;

fn generated(name: &str) -> String {
    return fs::read_to_string(Path::new(env!("OUT_DIR")).join(name)).unwrap();
}

#[test]
fn path_morph_uses_one_shared_handle_across_morph_shape_apis() {
    let wrappers = generated("ffi_generated.rs");
    let header = generated("flight_ffi.h");
    let graph = generated("ffi_reachability_graph.tsv");
    let census = generated("ffi_root_census.tsv");

    assert!(
        wrappers.contains(
            "Box::into_raw(Box::new(std::sync::Arc::new(std::sync::RwLock::new(value))))"
        )
    );
    assert!(wrappers.contains("fn flight_create_empty_path_morph_ref()"));
    assert!(
        header.contains("Caller owns the return value; call flight_free_path_morph_ref when done.")
    );
    assert!(header.contains("void flight_free_path_morph_ref(void * arg0);"));
    assert!(!header.contains("void flight_free_path_morph(void * arg0);"));

    for row in [
        "function|flight_create_empty_path_morph_ref|support|reachable|-",
        "produce|flight_create_empty_path_morph_ref|Box<flight_sdk::Ref<flight_sdk::PathMorph>>",
        "function|flight_create_path_morph|surface|reachable|-",
        "function|flight_create_morph_shape|surface|reachable|-",
        "consume|flight_create_morph_shape|Box<flight_sdk::Ref<flight_sdk::PathMorph>>",
        "function|flight_append_morph_shape_path|surface|reachable|-",
        "consume|flight_append_morph_shape_path|Box<flight_sdk::Ref<flight_sdk::PathMorph>>",
        "function|flight_free_path_morph_ref|support|reachable|-",
    ] {
        assert!(graph.lines().any(|actual| actual == row), "missing {row}");
    }

    for row in [
        "shape\tappendMorphShapePath\tgenerated\t",
        "shape\tcreateMorphShape\tgenerated\t",
        "shape\tcreateMorphShapeData\tgenerated\t",
        "shape\tsetMorphShapePrimaryMorph\tgenerated\t",
        "shape\tsaveMorphShapePathBindings\tgenerated\t",
        "shape\tsaveMorphShapePaintBindings\tgenerated\t",
        "shape\trestoreMorphShapePathBindings\tgenerated\t",
        "shape\trestoreMorphShapePaintBindings\tgenerated\t",
    ] {
        assert!(census.lines().any(|actual| actual == row), "missing {row}");
    }
}
