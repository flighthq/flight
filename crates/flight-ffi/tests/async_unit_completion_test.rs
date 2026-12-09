//! An `async fn` that fulfils with no value completes with `true` and no error, and one that
//! rejects with an `Unknown` reason completes with `false` and that reason's error string.

use std::fs;
use std::path::Path;

fn generated(name: &str) -> String {
    return fs::read_to_string(Path::new(env!("OUT_DIR")).join(name)).unwrap();
}

#[test]
fn a_unit_result_with_an_unknown_rejection_completes_as_a_bool() {
    let wrappers = generated("ffi_generated.rs");
    let header = generated("flight_ffi.h");
    let stats = generated("ffi_stats.txt");

    let start = wrappers
        .find("pub unsafe extern \"C\" fn flight_when_fonts_ready(")
        .expect("when_fonts_ready is generated");
    let body = &wrappers[start..start + wrappers[start..].find("\n}\n").unwrap()];
    assert!(body.contains(
        "complete_fn: Option<extern \"C\" fn(*mut std::ffi::c_void, bool, *mut std::ffi::c_char)>"
    ));
    assert!(body.contains("Ok(Ok(value)) => { let () = value; (true, std::ptr::null_mut()) },"));
    assert!(body.contains(
        "Ok(Err(error)) => (false, crate::async_callback::get_ffi_async_error_string(&error)),"
    ));

    let declaration = header
        .find("void flight_when_fonts_ready(void * arg0, void (*arg1)(void *, bool, char *), void * arg2);")
        .expect("when_fonts_ready is declared");
    let comments = &header[header[..declaration].rfind(";\n").unwrap()..declaration];
    assert!(comments.contains("complete_fn(complete_ctx, true, NULL) when the operation fulfils"));
    assert!(comments.contains("released with flight_free_string"));
    // A task dropped before it settles still completes, exactly once, as a rejection.
    assert!(comments.contains("panics or is dropped before it settles"));
    assert!(body.contains(
        "complete_fn(crate::async_callback::get_ffi_async_context(&complete_ctx), false, crate::async_callback::get_ffi_async_dropped_string());"
    ));
    assert!(body.contains("guard.disarm();"));
    assert!(comments.contains("complete_fn should not call back into that host"));
    assert!(comments.contains("an operation its host keeps pending forever never completes"));
    assert!(!stats.contains("public skip: when_fonts_ready:"));
}

#[test]
fn an_async_fn_with_no_declared_return_completes_as_a_unit_result() {
    let wrappers = generated("ffi_generated.rs");
    let header = generated("flight_ffi.h");

    for (function, declaration) in [
        (
            "flight_load_scene3d_resources",
            "void flight_load_scene3d_resources(void * arg0, void * arg1, void * arg2, void (*arg3)(void *, bool, char *), void * arg4);",
        ),
        (
            "flight_wait_for_scene3d_resource_resolver",
            "void flight_wait_for_scene3d_resource_resolver(void * arg0, void (*arg1)(void *, bool, char *), void * arg2);",
        ),
    ] {
        let start = wrappers
            .find(&format!("pub unsafe extern \"C\" fn {function}("))
            .unwrap_or_else(|| panic!("{function} is generated"));
        let body = &wrappers[start..start + wrappers[start..].find("\n}\n").unwrap()];
        assert!(
            body.contains("crate::async_callback::drive_ffi_async("),
            "{body}"
        );
        assert!(
            body.contains("Ok(value) => { let () = value; (true, std::ptr::null_mut()) },"),
            "{body}"
        );
        assert!(header.contains(declaration), "{function}");
    }
    // A future built as a discarded statement would never run.
    assert!(!wrappers.contains(".await }) };"));
}

#[test]
fn an_out_record_written_by_a_unit_future_round_trips_through_the_completion() {
    let wrappers = generated("ffi_generated.rs");
    let header = generated("flight_ffi.h");
    let stats = generated("ffi_stats.txt");

    let start = wrappers
        .find("pub unsafe extern \"C\" fn flight_load_font_resource_from_name(")
        .expect("load_font_resource_from_name is generated");
    let body = &wrappers[start..start + wrappers[start..].find("\n}\n").unwrap()];
    assert!(body.contains(
        "complete_fn: Option<extern \"C\" fn(*mut std::ffi::c_void, *mut flight_sdk::FontResource, *mut std::ffi::c_char)>"
    ));
    // Every refusal runs before out is lent, so a refused call leaves it untouched; the wrapper
    // never takes ownership of the caller's record.
    let lend = body
        .find("let ffi_async_out = crate::async_callback::FfiAsyncOut(out);")
        .unwrap_or_else(|| panic!("out is not lent:\n{body}"));
    for refusal in ["if host_font_loading.is_null()", "if out.is_null()"] {
        assert!(
            body.find(refusal).is_some_and(|at| at < lend),
            "{refusal}:\n{body}"
        );
    }
    assert!(!body.contains("Box::from_raw(out)"), "{body}");
    // Once started, every completion, including a dropped task's, hands the same out back.
    let returned = "crate::async_callback::get_ffi_async_out(&ffi_out_return)";
    assert!(body.contains(&format!("Ok(result) => ({returned}, match result {{")));
    assert!(body.contains(&format!("Err(error) => ({returned}, error),")));
    assert!(body.contains(&format!(
        "{returned}, crate::async_callback::get_ffi_async_dropped_string());"
    )));
    let guard = body
        .find("let guard = crate::async_callback::FfiCompletionGuard::new(")
        .unwrap();
    let settle = body.find("settle_ffi_async(future).await").unwrap();
    let disarm = body.find("guard.disarm();").unwrap();
    assert!(guard < settle && settle < disarm, "{body}");

    for function in [
        "flight_load_font_resource_from_bytes",
        "flight_load_font_resource_from_name",
    ] {
        let declaration = header
            .find(&format!("void {function}("))
            .unwrap_or_else(|| panic!("{function} is declared"));
        let comments = &header[header[..declaration].rfind(";\n").unwrap()..declaration];
        for term in [
            "the call lends it to the operation and never frees it",
            "completes with complete_fn(complete_ctx, NULL, error) without touching out",
            "complete_fn runs exactly once with out itself as its value",
            "when it rejects, panics or is dropped before it settles",
        ] {
            assert!(comments.contains(term), "{function}: {term}\n{comments}");
        }
    }
    for name in [
        "load_font_resource_from_bytes",
        "load_font_resource_from_name",
        "load_font_resource_from_url",
        "load_font_resource_from_urls",
    ] {
        assert!(!stats.contains(&format!("public skip: {name}:")), "{name}");
    }
    // The reachability probe round-trips its out record now that C can create one; a net host
    // lends the capability it probes through (net_host.c proves it against loopback).
    assert!(!stats.contains("public skip: detect_connectivity_reachability:"));
}
