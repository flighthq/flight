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
    ret_lowering: String,
    free: String,
    params: Vec<DescribedParam>,
}

struct DescribedParam {
    name: String,
    c_type: String,
    lowering: String,
    claim: String,
}

fn read_c_surface() -> BTreeMap<String, DescribedFunction> {
    let text =
        std::fs::read_to_string(Path::new(env!("OUT_DIR")).join("flight_c_surface.tsv")).unwrap();
    let mut lines = text.lines();
    assert_eq!(lines.next(), Some("flight-c-surface\t1"));
    let mut functions: BTreeMap<String, DescribedFunction> = BTreeMap::new();
    for line in lines {
        let fields: Vec<&str> = line.split('\t').collect();
        match fields.as_slice() {
            ["function", name, _section, _ret, ret_lowering, free] => {
                let previous = functions.insert(
                    name.to_string(),
                    DescribedFunction {
                        ret_lowering: ret_lowering.to_string(),
                        free: free.to_string(),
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
