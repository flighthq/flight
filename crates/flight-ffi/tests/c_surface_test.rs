//! Pins the C surface description `native_bindings.rs` writes beside `flight_ffi.h`: every
//! exported function once, each C parameter with the lowering its generator chose.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

#[test]
fn every_exported_function_is_described_once() {
    let surface = read_c_surface();
    let shim = std::fs::read_to_string(Path::new(env!("OUT_DIR")).join("flight_hl.c")).unwrap();
    let primitives: BTreeSet<&str> = shim
        .lines()
        .filter_map(|line| line.strip_prefix("DEFINE_PRIM("))
        .map(|rest| rest.split(", ").nth(1).expect("primitive name"))
        .collect();
    let described: BTreeSet<&str> = surface.keys().map(String::as_str).collect();
    assert_eq!(described, primitives);
}

#[test]
fn generators_record_the_lowering_of_each_parameter_family() {
    let surface = read_c_surface();
    let expect = |function: &str, param: &str, lowering: &str, claim: &str| {
        let described = &surface[function];
        let row = described
            .params
            .iter()
            .find(|row| row.name == param)
            .unwrap_or_else(|| panic!("{function} has no C parameter {param}"));
        assert_eq!(
            (row.lowering.as_str(), row.claim.as_str()),
            (lowering, claim),
            "{function}.{param}"
        );
    };
    expect(
        "flight_create_skin_2d",
        "influences_ptr",
        "pointer-length",
        "generator",
    );
    expect(
        "flight_create_skin_2d",
        "influences_len",
        "pointer-length",
        "generator",
    );
    expect(
        "flight_has_shape_fill",
        "commands",
        "list-handle",
        "generator",
    );
    expect(
        "flight_clone_skeleton3d_joint_hierarchy",
        "clone_fn",
        "borrowed-callback",
        "generator",
    );
    expect(
        "flight_clone_skeleton3d_joint_hierarchy",
        "clone_ctx",
        "borrowed-callback",
        "generator",
    );
    expect(
        "flight_for_each_path_segment",
        "visitor_fn",
        "borrowed-callback",
        "generator",
    );
    expect(
        "flight_measure_debug_span",
        "result",
        "out-values",
        "generator",
    );
    expect(
        "flight_create_shape_scale9_mapper",
        "release_fn",
        "retained-callback",
        "generator",
    );
    expect(
        "flight_connect_gui_signal",
        "callback_fn",
        "retained-callback",
        "carrier",
    );
    expect(
        "flight_connect_gui_signal",
        "release_fn",
        "retained-callback",
        "carrier",
    );
    assert_eq!(
        surface["flight_format_import_diagnostic"].ret_lowering,
        "owned-text"
    );
    assert_eq!(surface["flight_create_skin_2d"].free, "flight_free_skin2_d");
}

#[test]
fn pointer_carriers_name_the_type_they_point_at() {
    let surface = read_c_surface();
    let pointee = |function: &str, param: &str| -> &str {
        let row = surface[function]
            .params
            .iter()
            .find(|row| row.name == param)
            .unwrap_or_else(|| panic!("{function} has no C parameter {param}"));
        return row.pointee.as_str();
    };
    // A record read through an untyped C pointer: the wrapper's own pointee.
    assert_eq!(
        pointee("flight_get_fly_camera_controller_goal_yaw", "ptr"),
        "flight_sdk::FlyCameraController"
    );
    // A `c_void` carrier: the one cast rooted in it.
    assert_eq!(
        pointee("flight_set_rigid_body3_d_x", "ptr"),
        "flight_sdk::Ref<flight_sdk::RigidBody3D>"
    );
    // Values carry none.
    assert_eq!(pointee("flight_set_rigid_body3_d_x", "value"), "-");
    assert_eq!(surface["flight_set_rigid_body3_d_x"].pointee, "-");
    assert_ne!(surface["flight_node_array_create"].pointee, "-");
}

#[test]
fn untyped_pointer_carriers_only_decrease() {
    // Every `void *` C parameter whose pointee nothing in the wrapper names, other than a callback's
    // or vtable's caller context, counted by section. A binding can only pass such a carrier
    // untyped, so each count may go down and never up.
    let mut untyped: BTreeMap<String, usize> = BTreeMap::new();
    for function in read_c_surface().values() {
        for row in &function.params {
            if row.c_type == "void *"
                && row.pointee == "-"
                && !row.lowering.ends_with("callback")
                && row.lowering != "vtable"
            {
                *untyped.entry(function.section.clone()).or_default() += 1;
            }
        }
    }
    for (section, count) in untyped {
        let recorded = UNTYPED_POINTER_CARRIERS
            .iter()
            .find(|(name, _)| *name == section)
            .map_or(0, |(_, recorded)| *recorded);
        assert!(
            count <= recorded,
            "{count} untyped `void *` parameters in section {section}, more than the {recorded} recorded"
        );
    }
}

#[test]
fn no_function_pointer_is_left_unclaimed() {
    for (name, function) in read_c_surface() {
        for row in &function.params {
            assert!(
                !(row.c_type.contains("(*)") && row.lowering == "direct"),
                "{name}.{} is a callback carrier no lowering claims",
                row.name
            );
        }
    }
}

struct DescribedFunction {
    section: String,
    ret_lowering: String,
    free: String,
    pointee: String,
    params: Vec<DescribedParam>,
}

struct DescribedParam {
    name: String,
    c_type: String,
    lowering: String,
    claim: String,
    pointee: String,
}

fn read_c_surface() -> BTreeMap<String, DescribedFunction> {
    let text =
        std::fs::read_to_string(Path::new(env!("OUT_DIR")).join("flight_c_surface.tsv")).unwrap();
    let mut lines = text.lines();
    assert_eq!(lines.next(), Some("flight-c-surface\t2"));
    let mut functions: BTreeMap<String, DescribedFunction> = BTreeMap::new();
    for line in lines {
        let fields: Vec<&str> = line.split('\t').collect();
        match fields.as_slice() {
            ["function", name, section, _ret, ret_lowering, free, pointee] => {
                let previous = functions.insert(
                    name.to_string(),
                    DescribedFunction {
                        section: section.to_string(),
                        ret_lowering: ret_lowering.to_string(),
                        free: free.to_string(),
                        pointee: pointee.to_string(),
                        params: Vec::new(),
                    },
                );
                assert!(previous.is_none(), "{name} is described twice");
            }
            [
                "param",
                function,
                index,
                name,
                c_type,
                lowering,
                _rust,
                claim,
                pointee,
            ] => {
                let described = functions
                    .get_mut(*function)
                    .expect("param follows its function");
                assert_eq!(index.parse::<usize>().unwrap(), described.params.len());
                described.params.push(DescribedParam {
                    name: name.to_string(),
                    c_type: c_type.to_string(),
                    lowering: lowering.to_string(),
                    claim: claim.to_string(),
                    pointee: pointee.to_string(),
                });
            }
            _ => panic!("malformed C surface row {line}"),
        }
    }
    return functions;
}

#[test]
fn the_binding_generator_resolves_the_published_type_aliases() {
    // flight-bindgen resolves Rust aliases against this committed copy when it runs without an FFI
    // build directory; copy the build output over it when the C layer's aliases change.
    let published =
        std::fs::read_to_string(Path::new(env!("OUT_DIR")).join("flight_type_aliases.tsv"))
            .unwrap();
    let committed = std::fs::read_to_string(
        Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../flight-bindgen/ffi-published/flight_type_aliases.tsv"),
    )
    .unwrap();
    assert_eq!(committed, published);
}

#[test]
fn the_binding_generator_scans_the_published_crates() {
    // flight-bindgen scans the crates in this committed copy when it runs without an FFI build
    // directory; copy the build output over it when the scanned crates change.
    let published =
        std::fs::read_to_string(Path::new(env!("OUT_DIR")).join("flight_scan_crates.tsv")).unwrap();
    let committed = std::fs::read_to_string(
        Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../flight-bindgen/ffi-published/flight_scan_crates.tsv"),
    )
    .unwrap();
    assert_eq!(committed, published);
}

// Untyped `void *` parameters per section (`-` for the unguarded surface) with every host section
// built; most remaining ones pass through a type-resolving helper no single cast names.
const UNTYPED_POINTER_CARRIERS: &[(&str, usize)] = &[
    ("-", 131),
    ("FLIGHT_GL", 5),
    ("FLIGHT_HOST_CANVAS", 2),
    ("FLIGHT_HOST_CANVAS_GL", 3),
    ("FLIGHT_HOST_CANVAS_WGPU", 3),
    ("FLIGHT_HOST_GSTREAMER", 1),
    ("FLIGHT_HOST_MEDIACODEC", 1),
    ("FLIGHT_HOST_MEDIA_FOUNDATION", 1),
    ("FLIGHT_HOST_OPENAL", 23),
    ("FLIGHT_HOST_SDL", 1),
    ("FLIGHT_HOST_SHELL", 1),
    ("FLIGHT_HOST_TEXT", 5),
    ("FLIGHT_HOST_VIDEOTOOLBOX", 1),
];
