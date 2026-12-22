//! Focused reachability and ABI proofs for Scene2D resource callbacks and mutable output.

use std::fs;
use std::path::Path;

fn generated(name: &str) -> String {
    return fs::read_to_string(Path::new(env!("OUT_DIR")).join(name)).unwrap();
}

#[test]
fn scene2d_resource_callbacks_and_output_join_the_real_fixed_point() {
    let wrappers = generated("ffi_generated.rs");
    let header = generated("flight_ffi.h");
    let shim = generated("flight_hl.c");
    let graph = generated("ffi_reachability_graph.tsv");
    let census = generated("ffi_root_census.tsv");

    assert!(wrappers.contains(
        "fn flight_register_scene2d_document_importer(registry: *mut flight_sdk::Scene2DDocumentImporterRegistry, kind: *const std::ffi::c_char, matches_fn: Option<extern \"C\" fn(*mut std::ffi::c_void, *const u8, usize, *const flight_sdk::Scene2DDocumentImportContext) -> bool>"
    ));
    assert!(wrappers.contains(
        "import_document_fn: Option<extern \"C\" fn(*mut std::ffi::c_void, *const u8, usize, *const flight_sdk::Scene2DDocumentImportContext) -> *mut flight_sdk::Ref<flight_sdk::Scene2DDocument>>"
    ));
    assert!(wrappers.contains("fn flight_create_scene2d_document_fetcher("));
    assert!(wrappers.contains("fn flight_add_scene2d_document_slot("));
    assert!(wrappers.contains("fn flight_create_scene2d_resources_resolver_options("));
    assert!(wrappers.contains("fn flight_create_scene2d_resources_output()"));
    assert!(wrappers.contains("fn flight_get_scene2d_resources_unresolved_length("));

    assert!(header.contains(
        "void flight_register_scene2d_document_importer(void * arg0, const char * arg1, bool (*arg2)(void *, void *, size_t, void *), void * arg3, void (*arg4)(void *), void * (*arg5)(void *, void *, size_t, void *), void * arg6, void (*arg7)(void *));"
    ));
    for line in [
        "void * flight_create_scene2d_document_fetcher(void (*arg0)(void *, void *, size_t, void *, void *, void *), void * arg1, void (*arg2)(void *));",
        "bool flight_complete_scene2d_document_fetch(void * arg0, const uint8_t * arg1, size_t arg2);",
        "bool flight_fail_scene2d_document_fetch(void * arg0);",
        "bool flight_add_scene2d_document_slot(void * arg0, void * arg1);",
        "void * flight_create_scene2d_resources_output(void);",
        "size_t flight_get_scene2d_resources_unresolved_length(void * arg0);",
    ] {
        assert!(
            header.lines().any(|actual| actual == line),
            "missing {line}"
        );
    }
    assert!(header.contains("flight_create_scene2d_resources_resolver_options("));
    for line in [
        "DEFINE_PRIM(_VOID, flight_register_scene2d_document_importer, _BYTES _BYTES _BYTES _BYTES _BYTES _BYTES _BYTES _BYTES);",
        "DEFINE_PRIM(_BYTES, flight_create_scene2d_document_fetcher, _BYTES _BYTES _BYTES);",
        "DEFINE_PRIM(_BOOL, flight_complete_scene2d_document_fetch, _BYTES _BYTES _I32);",
        "DEFINE_PRIM(_BYTES, flight_create_scene2d_resources_output, _NO_ARG);",
    ] {
        assert!(shim.lines().any(|actual| actual == line), "missing {line}");
    }

    for row in [
        "function|flight_create_scene2d_document_fetcher|surface|reachable|-",
        "produce|flight_create_scene2d_document_fetcher|Box<flight_sdk::Scene2DDocumentFetcher>",
        "produce|flight_create_scene2d_resources_output|Box<flight_sdk::Scene2DResources>",
        "function|flight_load_scene2d_document_from_url|surface|reachable|-",
        "function|flight_register_scene2d_document_importer|surface|reachable|-",
        "function|flight_resolve_scene2d_resources|surface|reachable|-",
    ] {
        assert!(graph.lines().any(|actual| actual == row), "missing {row}");
    }
    for root in [
        "loadScene2DDocumentFromUrl",
        "registerScene2DDocumentImporter",
        "resolveScene2DResources",
    ] {
        let row = format!("scene2d-resources\t{root}\tgenerated\t");
        assert!(
            census.lines().any(|actual| actual == row),
            "Scene2D resources root did not leave the residual: {root}"
        );
    }
}
