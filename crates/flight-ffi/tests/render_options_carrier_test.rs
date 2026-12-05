//! Focused reachability and ABI proofs for concrete render-options merge fragments.

use std::fs;
use std::path::Path;

fn generated(name: &str) -> String {
    return fs::read_to_string(Path::new(env!("OUT_DIR")).join(name)).unwrap();
}

#[test]
fn concrete_render_options_fragments_unlock_both_merge_instantiations() {
    let wrappers = generated("ffi_generated.rs");
    let header = generated("flight_ffi.h");
    let shim = generated("flight_hl.c");
    let graph = generated("ffi_reachability_graph.tsv");
    let census = generated("ffi_root_census.tsv");

    for line in [
        "pub extern \"C\" fn flight_create_gl_render_options_fragment() -> *mut flight_sdk::RenderStateOptions<flight_sdk::GlRenderState> {",
        "pub extern \"C\" fn flight_create_wgpu_render_options_fragment() -> *mut flight_sdk::RenderStateOptions<flight_sdk::WgpuRenderState> {",
    ] {
        assert!(wrappers.lines().any(|actual| actual == line), "missing {line}");
    }
    for line in [
        "void * flight_create_gl_render_options_fragment(void);",
        "void * flight_create_wgpu_render_options_fragment(void);",
        "void flight_free_gl_render_options_fragment(void * arg0);",
        "void flight_free_wgpu_render_options_fragment(void * arg0);",
        "void * flight_merge_wgpu_render_options(const void * const * arg0, size_t arg1);",
    ] {
        assert!(header.lines().any(|actual| actual == line), "missing {line}");
    }
    for line in [
        "DEFINE_PRIM(_BYTES, flight_create_gl_render_options_fragment, _NO_ARG);",
        "DEFINE_PRIM(_BYTES, flight_create_wgpu_render_options_fragment, _NO_ARG);",
        "DEFINE_PRIM(_VOID, flight_free_gl_render_options_fragment, _BYTES);",
        "DEFINE_PRIM(_VOID, flight_free_wgpu_render_options_fragment, _BYTES);",
        "DEFINE_PRIM(_BYTES, flight_merge_wgpu_render_options, _BYTES _I32);",
    ] {
        assert!(shim.lines().any(|actual| actual == line), "missing {line}");
    }
    for row in [
        "produce|flight_create_gl_render_options_fragment|Box<flight_sdk::RenderStateOptions<flight_sdk::GlRenderState>>",
        "produce|flight_create_wgpu_render_options_fragment|Box<flight_sdk::RenderStateOptions<flight_sdk::WgpuRenderState>>",
        "function|flight_merge_wgpu_render_options|surface|reachable|-",
    ] {
        assert!(graph.lines().any(|actual| actual == row), "missing {row}");
    }
    #[cfg(feature = "host-sdl")]
    for (generated, line) in [
        (
            header.as_str(),
            "void * flight_merge_gl_render_options(const void * const * arg0, size_t arg1);",
        ),
        (
            shim.as_str(),
            "DEFINE_PRIM(_BYTES, flight_merge_gl_render_options, _BYTES _I32);",
        ),
        (
            graph.as_str(),
            "function|flight_merge_gl_render_options|surface|reachable|-",
        ),
    ] {
        assert!(
            generated.lines().any(|actual| actual == line),
            "missing {line}"
        );
    }
    #[cfg(not(feature = "host-sdl"))]
    for (generated, symbol) in [
        (header.as_str(), "flight_merge_gl_render_options"),
        (shim.as_str(), "flight_merge_gl_render_options"),
        (graph.as_str(), "flight_merge_gl_render_options"),
    ] {
        assert!(
            !generated.contains(symbol),
            "{symbol} must stay behind the GL host feature"
        );
    }
    assert!(
        census
            .lines()
            .any(|actual| actual == "render\tmergeRenderOptions\tgenerated\t"),
        "mergeRenderOptions did not leave the residual"
    );
}
