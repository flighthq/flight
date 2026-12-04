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
    assert!(!stats.contains("public skip: when_fonts_ready:"));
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
    // Every refusal runs before the out box is taken, so a refused call leaves it with the caller.
    let take = body
        .find("let mut ffi_async_out = unsafe { Box::from_raw(out) };")
        .unwrap_or_else(|| panic!("the out box is not taken:\n{body}"));
    for refusal in ["if host_font_loading.is_null()", "if out.is_null()"] {
        assert!(
            body.find(refusal).is_some_and(|at| at < take),
            "{refusal}:\n{body}"
        );
    }
    assert!(body.contains("(ffi_async_out, result)"));
    assert!(body.contains("Ok((out, result)) => (Box::into_raw(out), match result {"));

    for function in [
        "flight_load_font_resource_from_name",
        "flight_detect_connectivity_reachability",
    ] {
        let declaration = header
            .find(&format!("void {function}("))
            .unwrap_or_else(|| panic!("{function} is declared"));
        let comments = &header[header[..declaration].rfind(";\n").unwrap()..declaration];
        assert!(
            comments.contains(
                "leaves out with the caller and runs complete_fn(complete_ctx, NULL, error)"
            ),
            "{function}:\n{comments}"
        );
        assert!(comments.contains("with that same handle as its value"));
    }
    for name in [
        "detect_connectivity_reachability",
        "load_font_resource_from_bytes",
        "load_font_resource_from_name",
        "load_font_resource_from_url",
        "load_font_resource_from_urls",
    ] {
        assert!(!stats.contains(&format!("public skip: {name}:")), "{name}");
    }
    assert!(stats.contains("  state seam: flight_create_connectivity_reachability\n"));
}
