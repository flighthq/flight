//! Runtime-tier values stay package-private, so their root initializers cross through the concrete
//! node that owns them. The SDK-promoted font helpers use their ordinary host capability carrier.

use std::fs;
use std::path::Path;

fn generated(name: &str) -> String {
    return fs::read_to_string(Path::new(env!("OUT_DIR")).join(name)).unwrap();
}

#[test]
fn node_runtime_initializers_project_onto_reachable_node_handles() {
    let wrappers = generated("ffi_generated.rs");
    let header = generated("flight_ffi.h");
    let graph = generated("ffi_reachability_graph.tsv");
    let baseline = generated("ffi_reachability_baseline.tsv");
    let census = generated("ffi_root_census.tsv");
    let residual = generated("ffi_root_census_residual.tsv");

    for (export, symbol) in [
        (
            "initAppearanceRuntimeTrait",
            "flight_init_node_appearance_runtime_trait",
        ),
        (
            "initBoundsRectangleRuntimeTrait",
            "flight_init_node_bounds_rectangle_runtime_trait",
        ),
        (
            "initTransform2DRuntimeTrait",
            "flight_init_node_transform2_d_runtime_trait",
        ),
        (
            "initTransform3DRuntimeTrait",
            "flight_init_node_transform3_d_runtime_trait",
        ),
    ] {
        assert!(wrappers.contains(&format!("fn {symbol}(node: *const FlightNode) -> bool")));
        assert!(header.contains(&format!("bool {symbol}(const FlightNode * arg0);")));
        assert!(
            graph.contains(&format!("function|{symbol}|surface|reachable|-\n")),
            "{symbol} is not reachable from the C surface"
        );
        assert!(
            !baseline
                .lines()
                .any(|line| line.starts_with(&format!("unreachable|{symbol}|"))),
            "{symbol} remains in the unreachable baseline"
        );
        assert!(
            census
                .lines()
                .any(|line| line == format!("node\t{export}\tgenerated\t"))
        );
        assert!(
            !residual
                .lines()
                .any(|line| line.starts_with(&format!("node\t{export}\t")))
        );
    }

    let bounds = wrappers
        .split("fn flight_init_node_bounds_rectangle_runtime_trait")
        .nth(1)
        .expect("bounds projection is emitted")
        .split("\n}\n")
        .next()
        .unwrap();
    assert!(bounds.contains("runtime.compute_local_bounds_rectangle.clone()"));
    assert!(bounds.contains("runtime.is_local_bounds_rectangle_valid.clone()"));
    assert!(bounds.contains("init_bounds_rectangle_runtime_trait(runtime, Some(&methods))"));
}

#[test]
#[cfg(feature = "native")]
fn sdk_promoted_font_loaders_emit_owned_completion_carriers() {
    let wrappers = generated("ffi_generated.rs");
    let header = generated("flight_ffi.h");
    for symbol in [
        "flight__load_font_face_from_bytes",
        "flight__load_font_face_from_url",
        "flight__load_font_face_from_urls",
        "flight__load_font_faces_from_name",
    ] {
        assert!(
            wrappers.contains(&format!("fn {symbol}(")),
            "missing {symbol}"
        );
        assert!(
            header.contains(&format!("void {symbol}(")),
            "missing {symbol}"
        );
    }
    assert!(header.contains("call flight_free_font_face_arc when done"));
    assert!(wrappers.contains("Box::into_raw(Box::new(arc)) as *mut std::ffi::c_void"));
    assert!(!wrappers.contains("Box::new((*value).clone())"));
    assert!(header.contains("flight__load_font_faces_from_name_result_free"));
}

#[cfg(feature = "native")]
#[test]
fn host_text_makes_sdk_promoted_font_loaders_reachable() {
    let baseline = generated("ffi_reachability_baseline.tsv");
    let census = generated("ffi_root_census.tsv");
    let residual = generated("ffi_root_census_residual.tsv");
    for (export, symbol) in [
        (
            "_loadFontFaceFromBytes",
            "flight__load_font_face_from_bytes",
        ),
        ("_loadFontFaceFromUrl", "flight__load_font_face_from_url"),
        ("_loadFontFaceFromUrls", "flight__load_font_face_from_urls"),
        (
            "_loadFontFacesFromName",
            "flight__load_font_faces_from_name",
        ),
    ] {
        assert!(
            !baseline
                .lines()
                .any(|line| line.starts_with(&format!("unreachable|{symbol}|")))
        );
        assert!(
            census
                .lines()
                .any(|line| line == format!("font\t{export}\tgenerated\t"))
        );
        assert!(
            !residual
                .lines()
                .any(|line| line.starts_with(&format!("font\t{export}\t")))
        );
    }
}
