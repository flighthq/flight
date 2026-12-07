//! Focused reachability and ABI proofs for concrete render-options merge fragments.

use std::fs;
use std::path::Path;

const REACHABILITY_BASELINE: &str = include_str!("ffi_reachability_baseline.tsv");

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
    let residual = generated("ffi_root_census_residual.tsv");

    for line in [
        "pub extern \"C\" fn flight_create_gl_render_options_fragment() -> *mut flight_sdk::RenderStateOptions<flight_sdk::GlRenderState> {",
        "pub extern \"C\" fn flight_create_wgpu_render_options_fragment() -> *mut flight_sdk::RenderStateOptions<flight_sdk::WgpuRenderState> {",
    ] {
        assert!(
            wrappers.lines().any(|actual| actual == line),
            "missing {line}"
        );
    }
    for line in [
        "void * flight_create_gl_render_options_fragment(void);",
        "void * flight_create_wgpu_render_options_fragment(void);",
        "void flight_free_gl_render_options_fragment(void * arg0);",
        "void flight_free_wgpu_render_options_fragment(void * arg0);",
        "void * flight_merge_wgpu_render_options(const void * const * arg0, size_t arg1);",
    ] {
        assert!(
            header.lines().any(|actual| actual == line),
            "missing {line}"
        );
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
    for symbol in [
        "flight_get_gl_render_options_fragment_stroke_tessellator_mode",
        "flight_get_wgpu_render_options_fragment_stroke_tessellator_mode",
        "flight_set_gl_render_options_fragment_stroke_tessellator_mode",
        "flight_set_wgpu_render_options_fragment_stroke_tessellator_mode",
    ] {
        assert!(wrappers.contains(symbol), "missing Rust wrapper {symbol}");
        assert!(header.contains(symbol), "missing C declaration {symbol}");
        assert!(shim.contains(symbol), "missing HashLink primitive {symbol}");
    }
    assert!(wrappers.contains("0 => None,"));
    assert!(wrappers.contains("1 => Some(None),"));
    assert!(wrappers.contains("2 => Some(Some(|_, _, _| None)),"));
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
    assert!(
        !residual
            .lines()
            .any(|actual| actual.starts_with("render\tmergeRenderOptions\t"))
    );
    assert!(!REACHABILITY_BASELINE.lines().any(|line| {
        line == "carrier|1|Box<flight_sdk::RenderStateOptions<flight_sdk::WgpuRenderState>>"
            || line.starts_with("unreachable|flight_merge_wgpu_render_options|")
    }));
}
