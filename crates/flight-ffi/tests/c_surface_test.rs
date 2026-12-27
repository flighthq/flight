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
    assert_eq!(surface["flight_create_skin_2d"].ownership, "owned-return");
    // A free that releases what the call writes to its output, not its return.
    assert_eq!(surface["flight_get_storage_json"].ownership, "owned-output");
    assert_eq!(
        surface["flight_get_storage_json"].free,
        "flight_free_json_value"
    );
}

#[test]
fn pointer_carriers_name_the_type_they_point_at() {
    let surface = read_c_surface();
    let source_type = |function: &str, param: &str| -> &str {
        let row = surface[function]
            .params
            .iter()
            .find(|row| row.name == param)
            .unwrap_or_else(|| panic!("{function} has no C parameter {param}"));
        return row.source_type.as_str();
    };
    // A record read through an untyped C pointer: the wrapper's own pointee.
    assert_eq!(
        source_type("flight_get_fly_camera_controller_goal_yaw", "ptr"),
        "flight_sdk::FlyCameraController"
    );
    // A `c_void` carrier: the one cast rooted in it.
    assert_eq!(
        source_type("flight_set_rigid_body3_d_x", "ptr"),
        "flight_sdk::Ref<flight_sdk::RigidBody3D>"
    );
    // A `c_void` carrier handed to a resolver: the type the resolver yields.
    assert_eq!(
        source_type("flight_get_text_format_bold", "ptr"),
        "flight_sdk::Ref<flight_sdk::TextFormat>"
    );
    // Values carry none.
    assert_eq!(source_type("flight_set_rigid_body3_d_x", "value"), "-");
    assert_eq!(surface["flight_set_rigid_body3_d_x"].source_type, "-");
    assert_ne!(surface["flight_node_array_create"].source_type, "-");
}

#[test]
fn enum_lanes_name_their_enum() {
    let surface = read_c_surface();
    let lane = |function: &str, param: &str| -> &str {
        let row = surface[function]
            .params
            .iter()
            .find(|row| row.name == param)
            .unwrap_or_else(|| panic!("{function} has no C parameter {param}"));
        return row.source_type.as_str();
    };
    assert_eq!(lane("flight_get_app_directory_path", "kind"), "AppPathKind");
    assert_eq!(
        surface["flight_get_bitmap_font_encoding"].source_type,
        "BitmapFontEncoding"
    );
    for (name, function) in &surface {
        assert!(
            function.ret_lowering != "enum" || function.source_type != "-",
            "{name} returns an enum lane that names no enum"
        );
        for row in &function.params {
            assert!(
                row.lowering != "enum" || row.source_type != "-",
                "{name}.{} is an enum lane that names no enum",
                row.name
            );
        }
    }
}

#[cfg(feature = "caller-wgpu")]
#[test]
fn caller_wgpu_enum_codes_name_their_code_table() {
    let surface = read_c_surface();
    let face = &surface["flight_set_wgpu_render_pipeline_stencil_face"];
    let lanes: Vec<(&str, &str)> = face.params[1..]
        .iter()
        .map(|row| (row.lowering.as_str(), row.source_type.as_str()))
        .collect();
    assert_eq!(
        lanes,
        [
            ("enum", "WgpuCustomStencilFace"),
            ("enum", "CallerWgpuCompareFunction"),
            ("enum", "CallerWgpuStencilOperation"),
            ("enum", "CallerWgpuStencilOperation"),
            ("enum", "CallerWgpuStencilOperation"),
        ]
    );
    for (name, function) in &surface {
        for row in &function.params {
            assert!(
                row.lowering != "handle" || row.c_type.contains('*'),
                "{name}.{} is a scalar lowered as a handle",
                row.name
            );
        }
    }
}

#[test]
fn out_arrays_state_their_element_and_length() {
    let surface = read_c_surface();
    let split = &surface["flight_split_bitmap_channels"];
    assert_eq!(split.params[1].lowering, "out-array");
    assert_eq!(
        split.params[1].source_type,
        "[flight_sdk::Ref<flight_sdk::Bitmap>; 4]"
    );
    for (name, function) in &surface {
        for row in &function.params {
            assert!(
                row.lowering != "out-array" || row.source_type.ends_with(']'),
                "{name}.{} writes an out-array of no stated length",
                row.name
            );
        }
    }
}

#[test]
fn every_named_enum_has_its_compiled_discriminants() {
    let output = std::process::Command::new(env!("CARGO_BIN_EXE_flight-offsets"))
        .arg("--enums")
        .output()
        .unwrap();
    assert!(output.status.success());
    let text = String::from_utf8(output.stdout).unwrap();
    let mut lines = text.lines();
    assert_eq!(lines.next(), Some("flight-enums\t1"));
    let mut variants: BTreeMap<&str, Vec<(&str, u32)>> = BTreeMap::new();
    for line in lines {
        let fields: Vec<&str> = line.split('\t').collect();
        let ["variant", name, variant, value] = fields[..] else {
            panic!("malformed enum row {line}");
        };
        variants
            .entry(name)
            .or_default()
            .push((variant, value.parse().unwrap()));
    }
    assert_eq!(
        variants["AppPathKind"],
        [("UserData", 0), ("Logs", 1), ("CrashDumps", 2)]
    );
    // Two tables printed under one name (a wgpu code table named like a Flight enum) would repeat
    // variants with different values.
    for (name, rows) in &variants {
        let unique: BTreeSet<&str> = rows.iter().map(|(variant, _)| *variant).collect();
        assert_eq!(unique.len(), rows.len(), "{name} is printed by two tables");
    }
    for (name, function) in read_c_surface() {
        let lanes = std::iter::once((function.ret_lowering.as_str(), &function.source_type)).chain(
            function
                .params
                .iter()
                .map(|row| (row.lowering.as_str(), &row.source_type)),
        );
        for (lowering, source_type) in lanes {
            if lowering == "enum" || (lowering == "sentinel" && source_type != "-") {
                assert!(
                    variants.contains_key(source_type.as_str()),
                    "{name} names enum {source_type}, which has no discriminants"
                );
            }
        }
    }
}

#[test]
fn field_accessors_name_their_field_and_role() {
    let surface = read_c_surface();
    let field = |function: &str| -> (&str, &str) {
        let (field, role, ..) = surface[function]
            .field
            .as_ref()
            .unwrap_or_else(|| panic!("{function} names no field"));
        return (field.as_str(), role.as_str());
    };
    for role in ["has", "get", "set", "clear"] {
        assert_eq!(
            field(&format!("flight_{role}_text_format_bold")),
            ("bold", role)
        );
    }
    assert_eq!(
        field("flight_get_fly_camera_controller_goal_yaw"),
        ("goal_yaw", "get")
    );
    assert_eq!(surface["flight_create_skin_2d"].field, None);
    // Each row states the field's declared type, so bindings never read it from Rust source.
    let declared = |function: &str| surface[function].field.as_ref().unwrap().2.clone();
    assert_eq!(declared("flight_get_text_format_bold"), "Option<bool>");
    assert_eq!(declared("flight_get_fly_camera_controller_goal_yaw"), "f64");
    // And the crate that declares the record, so a binding can scope a family by provenance.
    let origin = |function: &str| surface[function].field.as_ref().unwrap().3.clone();
    assert_eq!(origin("flight_get_text_format_bold"), "flight-textformat");
    assert_eq!(
        origin("flight_get_fly_camera_controller_goal_yaw"),
        "flight-camera-controls"
    );
    // An optional enum field's lanes name the enum, like any generated enum lane.
    let align = &surface["flight_set_text_format_align"].params[1];
    assert_eq!(align.source_type, "TextFormatAlign");
}

#[test]
fn every_pointer_return_is_freed_or_typed() {
    let surface = read_c_surface();
    for (name, function) in &surface {
        let pointer = function.ret.ends_with('*') && !function.ret.ends_with("char *");
        assert!(
            !pointer || function.free != "-" || function.source_type != "-",
            "{name} returns a pointer nothing frees and nothing types"
        );
    }
    // A borrowed element names the type it points at and the parameter it borrows from.
    let texture = &surface["flight_vec_ref_texture_get"];
    assert_eq!(texture.ownership, "borrowed(handle)");
    assert_eq!(texture.source_type, "flight_sdk::Ref<flight_sdk::Texture>");
    // A caller's own context is untyped by design, and says so.
    let context = &surface["flight_get_entity_binding_context"];
    assert_eq!(context.ownership, "borrowed(binding)");
    assert_eq!(context.source_type, "std::ffi::c_void");
}

#[test]
fn every_text_output_states_how_it_is_released() {
    // A `char **` output hands the caller an owned string: either the function's own ownership
    // says what frees its outputs, or a release row names the free for that parameter.
    for (name, function) in read_c_surface() {
        for row in function
            .params
            .iter()
            .filter(|row| row.c_type == "char * *")
        {
            assert!(
                function.ownership == "owned-output" || function.releases.contains_key(&row.name),
                "{name}.{} writes an owned string with no stated release",
                row.name
            );
        }
    }
}

#[cfg(feature = "caller-wgpu")]
#[test]
fn a_creation_diagnostic_names_its_release() {
    let surface = read_c_surface();
    let create = &surface["flight_create_caller_wgpu_context"];
    assert_eq!(create.releases["out_error"], "flight_free_string");
    // The return keeps its own ownership; the release covers only the diagnostic.
    assert_eq!(create.ownership, "owned-return");
}

#[test]
fn every_callback_states_which_argument_receives_its_context() {
    let surface = read_c_surface();
    for (name, function) in &surface {
        for row in function
            .params
            .iter()
            .filter(|row| row.c_type.contains("(*)"))
        {
            // A static function pointer has no context to receive.
            if row.lowering == "static-callback" {
                assert!(
                    !function.contexts.contains_key(&row.name),
                    "{name}.{}",
                    row.name
                );
                continue;
            }
            assert!(
                function.contexts.contains_key(&row.name),
                "{name}.{} states no context argument",
                row.name
            );
        }
    }
    // Joined callbacks each state their own.
    let mapper = &surface["flight_create_shape_scale9_mapper"];
    assert_eq!(mapper.contexts["map_x_fn"], 0);
    assert_eq!(mapper.contexts["map_y_fn"], 0);
}

#[cfg(feature = "gl")]
#[test]
fn a_callback_may_take_its_context_last() {
    let surface = read_c_surface();
    assert_eq!(
        surface["flight_create_caller_gl_context"].contexts["get_proc_address"],
        1
    );
}

#[test]
fn erased_callback_payloads_state_the_type_they_point_at() {
    let surface = read_c_surface();
    for (name, function) in &surface {
        for row in function
            .params
            .iter()
            .filter(|row| row.c_type.contains("(*)"))
        {
            let arguments = row
                .c_type
                .split_once("(*)")
                .unwrap()
                .1
                .trim()
                .trim_start_matches('(')
                .trim_end_matches(')');
            for (index, argument) in arguments.split(", ").enumerate() {
                let erased = argument == "void *" || argument == "const void *";
                if !erased || function.contexts.get(&row.name) == Some(&index) {
                    continue;
                }
                let key = (name.as_str(), row.name.as_str(), index);
                assert!(
                    function.payloads.contains_key(&(row.name.clone(), index))
                        || UNDESCRIBED_CALLBACK_PAYLOADS.contains(&key),
                    "{name}.{} argument {index} is an erased pointer nothing types",
                    row.name
                );
            }
        }
    }
    // From the wrapper's own callback type.
    let sample = &surface["flight_sample_animation_clip"].payloads;
    assert_eq!(sample[&("visit_fn".to_string(), 1)], "f64");
    assert_eq!(
        sample[&("visit_fn".to_string(), 3)],
        "flight_sdk::AnimationChannel"
    );
    // A shape-bounds vtable's members each take their context first.
    let flush = &surface["flight_default_shape_bounds_flush"].members;
    assert_eq!(flush.len(), 12);
    assert!(
        flush
            .iter()
            .all(|(param, _, context)| param == "context_vtable" && *context == 0)
    );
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
                && row.source_type == "-"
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
    ret: String,
    ret_lowering: String,
    free: String,
    ownership: String,
    source_type: String,
    params: Vec<DescribedParam>,
    field: Option<(String, String, String, String)>,
    releases: BTreeMap<String, String>,
    contexts: BTreeMap<String, usize>,
    payloads: BTreeMap<(String, usize), String>,
    members: Vec<(String, String, usize)>,
}

struct DescribedParam {
    name: String,
    c_type: String,
    lowering: String,
    claim: String,
    source_type: String,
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
            [
                "function",
                name,
                section,
                ret,
                ret_lowering,
                free,
                ownership,
                source_type,
            ] => {
                let previous = functions.insert(
                    name.to_string(),
                    DescribedFunction {
                        section: section.to_string(),
                        ret: ret.to_string(),
                        ret_lowering: ret_lowering.to_string(),
                        free: free.to_string(),
                        ownership: ownership.to_string(),
                        source_type: source_type.to_string(),
                        params: Vec::new(),
                        field: None,
                        releases: BTreeMap::new(),
                        contexts: BTreeMap::new(),
                        payloads: BTreeMap::new(),
                        members: Vec::new(),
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
                source_type,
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
                    source_type: source_type.to_string(),
                });
            }
            ["payload", function, param, index, ty] => {
                functions
                    .get_mut(*function)
                    .expect("payload follows its function")
                    .payloads
                    .insert((param.to_string(), index.parse().unwrap()), ty.to_string());
            }
            ["member", function, param, member, _c_type, context] => {
                functions
                    .get_mut(*function)
                    .expect("member follows its function")
                    .members
                    .push((
                        param.to_string(),
                        member.to_string(),
                        context.parse().unwrap(),
                    ));
            }
            ["context", function, param, index] => {
                let described = functions
                    .get_mut(*function)
                    .expect("context follows its function");
                described
                    .contexts
                    .insert(param.to_string(), index.parse().unwrap());
            }
            ["release", function, param, free] => {
                let described = functions
                    .get_mut(*function)
                    .expect("release follows its function");
                described
                    .releases
                    .insert(param.to_string(), free.to_string());
            }
            ["field", function, field, role, ty, origin] => {
                let described = functions
                    .get_mut(*function)
                    .expect("field follows its function");
                let previous = described.field.replace((
                    field.to_string(),
                    role.to_string(),
                    ty.to_string(),
                    origin.to_string(),
                ));
                assert!(previous.is_none(), "{function} accesses two fields");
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
// built.
const UNTYPED_POINTER_CARRIERS: &[(&str, usize)] = &[
    ("-", 18),
    ("FLIGHT_GL", 5),
    ("FLIGHT_HOST_CANVAS", 1),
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

// Erased callback arguments whose type the generated code does not state: hand-written carriers
// whose closures take the SDK callback's argument types by inference. Bindings must treat them as
// untyped; describing one removes it here.
const UNDESCRIBED_CALLBACK_PAYLOADS: &[(&str, &str, usize)] = &[
    ("flight_create_audio_resource_fetch", "fetch_fn", 1),
    ("flight_create_audio_resource_fetch", "fetch_fn", 3),
    (
        "flight_create_flight_document_field_schema",
        "validate_fn",
        1,
    ),
    ("flight_create_scene2d_document_fetcher", "fetch_fn", 3),
    ("flight_create_scene2d_document_fetcher", "fetch_fn", 4),
    ("flight_create_scene2d_document_fetcher", "fetch_fn", 5),
    (
        "flight_create_scene2d_resources_resolver_options",
        "resolve_fn",
        1,
    ),
    ("flight_create_skeleton_2d_constraint_solver", "solve_fn", 2),
    ("flight_create_text_measure_function", "callback_fn", 3),
    ("flight_for_each_app_loop_window", "visitor_fn", 1),
    ("flight_register_gltf_draco_decoder", "decoder_fn", 2),
];
