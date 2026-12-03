use std::fs;
use std::path::Path;

fn generated(name: &str) -> String {
    return fs::read_to_string(Path::new(env!("OUT_DIR")).join(name)).unwrap();
}

fn wrapper<'a>(wrappers: &'a str, name: &str) -> &'a str {
    return wrappers
        .split_once(&format!("fn {name}("))
        .unwrap_or_else(|| panic!("missing generated wrapper {name}"))
        .1
        .split("#[unsafe(no_mangle)]")
        .next()
        .unwrap();
}

#[test]
fn particle_keyframe_vectors_use_tagged_owned_handles() {
    let wrappers = generated("ffi_generated.rs");
    let graph = generated("ffi_reachability_graph.tsv");
    let census = generated("ffi_root_census.tsv");

    for row in [
        "particles\tparticleColorCurveToKeyframes\tgenerated\t",
        "particles\tparticleCurveToKeyframes\tgenerated\t",
    ] {
        assert!(census.lines().any(|actual| actual == row), "missing {row}");
    }
    for row in [
        "function|flight_particle_color_curve_to_keyframes|surface|reachable|-",
        "function|flight_particle_curve_to_keyframes|surface|reachable|-",
        "function|flight_vec_color_keyframe_create|support|reachable|-",
        "function|flight_vec_curve_keyframe_create|support|reachable|-",
    ] {
        assert!(graph.lines().any(|actual| actual == row), "missing {row}");
    }

    let color = wrapper(&wrappers, "flight_particle_color_curve_to_keyframes");
    assert!(color.contains("out: *mut FfiVecHandle<flight_sdk::ColorKeyframe>"));
    assert!(color.contains("ffi_vec_color_keyframe_values(out)"));
    let scalar = wrapper(&wrappers, "flight_particle_curve_to_keyframes");
    assert!(scalar.contains("out: *mut FfiVecHandle<flight_sdk::CurveKeyframe>"));
    assert!(scalar.contains("ffi_vec_curve_keyframe_values(out)"));
    for stale in [
        "out as *mut Vec<flight_sdk::ColorKeyframe>",
        "out as *mut Vec<flight_sdk::CurveKeyframe>",
    ] {
        assert!(
            !wrappers.contains(stale),
            "stale opaque vector cast: {stale}"
        );
    }
}
