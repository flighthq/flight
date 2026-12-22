//! Pins the HashLink carriers `native_bindings.rs` writes into `flight_hl.c` and `flight_ffi.h`.
//! Scalar tuple and variant outputs (`out_0`, `out_1`, ...) and complete `Option<scalar>` field getter quartets
//! are typed `_REF` pointers that match the generated `hl.Ref<T>` externs; every other pointer,
//! including scalar slices and fixed-array outputs, stays an opaque `_BYTES` carrier that matches
//! `hl.Bytes`.

use std::fs;
use std::path::Path;

#[test]
fn scalar_shape_command_payloads_are_typed_outputs() {
    let (header, shim) = generated();
    for (variant, c, hl) in [("number", "double", "_F64"), ("boolean", "bool", "_BOOL")] {
        let name = format!("flight_get_shape_command_token_{variant}");
        assert_line(&header, &format!("bool {name}(void * arg0, {c} * arg1);"));
        assert_line(
            &shim,
            &format!("DEFINE_PRIM(_BOOL, {name}, _BYTES _REF({hl}));"),
        );
    }
}

#[test]
fn hashlink_c_exports_the_same_physical_abi_as_the_primitive_table() {
    let (_, shim) = generated();
    let mut direct = std::collections::BTreeMap::new();
    let mut lookup = std::collections::BTreeMap::new();
    for line in shim
        .lines()
        .filter_map(|line| line.strip_prefix("HL_PRIM "))
    {
        let (ret, tail, indirect) = if let Some((ret, tail)) = line.split_once(" HL_NAME(") {
            (ret, tail, true)
        } else if let Some((ret, tail)) = line.split_once(" flight_flight_") {
            (ret, tail, false)
        } else {
            continue;
        };
        let (name, args) = tail.split_once(if indirect { ")(" } else { "(" }).unwrap();
        let (params, _) = args.split_once(") {").unwrap();
        let (map, key) = if indirect {
            (&mut lookup, name.to_string())
        } else {
            (&mut direct, format!("flight_{name}"))
        };
        assert!(map.insert(key, (ret, params)).is_none());
    }
    assert!(!lookup.is_empty());
    assert_eq!(lookup, direct);
    assert!(shim.contains("flight_flight_create_matrix4_from_values(varray *flight_values) { return flight_hl_flight_create_matrix4_from_values(flight_values); }"));
    assert!(shim.contains("flight_flight_set_matrix4(vbyte * arg0, varray *flight_values) { flight_hl_flight_set_matrix4(arg0, flight_values); }"));
}

#[test]
fn hashlink_packs_every_signature_above_six_float_lanes_without_changing_the_c_abi() {
    let (header, shim) = generated();
    let mut packed_names: Vec<&str> = shim
        .lines()
        .filter_map(|line| {
            let body = line.strip_prefix("DEFINE_PRIM(")?.strip_suffix(");")?;
            let mut fields = body.splitn(3, ',').map(str::trim);
            let _return_carrier = fields.next()?;
            let name = fields.next()?;
            let parameters = fields.next()?;
            return parameters
                .split_whitespace()
                .any(|value| value == "_ARR")
                .then_some(name);
        })
        .collect();
    packed_names.sort_unstable();
    assert_eq!(
        packed_names,
        [
            "flight_append_path_rounded_rectangle_with_corner_radii",
            "flight_append_shape_rounded_rectangle_with_corner_radii",
            "flight_apply_physics_3d_joint_impulse",
            "flight_apply_physics_3d_joint_row_impulse",
            "flight_create_capsule",
            "flight_create_matrix3_from_values",
            "flight_create_matrix4_from_values",
            "flight_create_obb",
            "flight_create_transform2d",
            "flight_get_cubic_bezier_curvature",
            "flight_get_cubic_bezier_point",
            "flight_get_cubic_bezier_tangent",
            "flight_get_physics_3d_joint_row_mass",
            "flight_get_physics_3d_joint_row_velocity",
            "flight_get_quadratic_bezier_curvature",
            "flight_get_quadratic_bezier_point",
            "flight_get_quadratic_bezier_tangent",
            "flight_lerp_hsv_direct",
            "flight_query_physics3d_abi_ray",
            "flight_query_physics3d_abi_ray_closest",
            "flight_query_physics_3d_ray",
            "flight_query_physics_3d_ray_closest",
            "flight_raycast_collision_heightfield3d",
            "flight_raycast_collision_shape3d",
            "flight_raycast_collision_triangle_mesh3d",
            "flight_raycast_physics_3d_collider_shape",
            "flight_set_capsule",
            "flight_set_color_scale_bias",
            "flight_set_matrix3",
            "flight_set_matrix4",
            "flight_set_obb",
            "flight_set_physics_3d_body_transform",
            "flight_sweep_collision_shape3d",
            "flight_sweep_physics_3d_collider_shapes",
            "flight_write_physics_3d_joint_relative_rotation",
            "flight_write_physics_3d_joint_rotation_error",
            "flight_write_row",
        ]
    );
    for name in &packed_names {
        assert_eq!(
            header
                .lines()
                .filter(|line| line.contains(&format!(" {name}(")))
                .count(),
            1,
            "{name} C ABI declaration"
        );
        assert_eq!(
            shim.matches(&format!("HL_NAME({name})")).count(),
            1,
            "{name} HashLink entry"
        );
        assert_eq!(
            shim.lines()
                .filter(|line| {
                    line.starts_with("DEFINE_PRIM(") && line.contains(&format!(", {name}, "))
                })
                .count(),
            1,
            "{name} HashLink registration"
        );
    }

    assert_line(
        &header,
        "void * flight_create_matrix4_from_values(double arg0, double arg1, double arg2, double arg3, double arg4, double arg5, double arg6, double arg7, double arg8, double arg9, double arg10, double arg11, double arg12, double arg13, double arg14, double arg15);",
    );
    assert_line(
        &shim,
        "DEFINE_PRIM(_BYTES, flight_create_matrix4_from_values, _ARR);",
    );
    assert_line(
        &shim,
        "DEFINE_PRIM(_VOID, flight_set_matrix4, _BYTES _ARR);",
    );
    assert_line(
        &shim,
        "DEFINE_PRIM(_VOID, flight_lerp_hsv_direct, _BYTES _I32 _I32 _ARR);",
    );

    let matrix_entry = shim
        .lines()
        .find(|line| line.contains("HL_NAME(flight_create_matrix4_from_values)"))
        .unwrap();
    let mut previous = 0usize;
    for index in 0..16 {
        let needle = format!("(double)hl_aptr(flight_values, double)[{index}]");
        let position = matrix_entry.find(&needle).unwrap_or_else(|| {
            panic!("matrix lane {index} missing from packed entry:\n{matrix_entry}")
        });
        assert!(
            index == 0 || position > previous,
            "matrix lane order drifted"
        );
        previous = position;
    }

    // Exactly six lanes remain on the ordinary ABI, pinning the strict `> 6` threshold.
    assert_line(
        &shim,
        "DEFINE_PRIM(_BYTES, flight_create_matrix4_from_2d, _F64 _F64 _F64 _F64 _F64 _F64);",
    );
    let packed_registrations: Vec<&str> = shim
        .lines()
        .filter(|line| line.starts_with("DEFINE_PRIM(") && line.contains("_ARR"))
        .collect();
    assert!(packed_registrations.iter().all(|line| {
        line.splitn(3, ',').nth(2).is_some_and(|parameters| {
            !parameters
                .split_whitespace()
                .any(|parameter| matches!(parameter, "_F32" | "_F64"))
        })
    }));
}

#[test]
fn opaque_and_scalar_buffer_pointers_stay_bytes_carriers() {
    let (header, shim) = generated();
    // An SDK handle, a scalar fixed-array output named `out`, and a read-only scalar slice, which C
    // declares by its exact element while HashLink still carries it as bytes.
    for line in [
        "void flight_compute_rectangle_intersection(void * arg0, void * arg1, void * arg2);",
        "void flight_sample_color_lut(void * arg0, void * arg1, float arg2, float arg3, float arg4);",
        "void * flight_read_abc_file(const uint8_t * arg0, size_t arg1);",
    ] {
        assert_line(&header, line);
    }
    for line in [
        "HL_PRIM void HL_NAME(flight_compute_rectangle_intersection)(vbyte * arg0, vbyte * arg1, vbyte * arg2) { flight_compute_rectangle_intersection((void *)arg0, (void *)arg1, (void *)arg2); }",
        "DEFINE_PRIM(_VOID, flight_compute_rectangle_intersection, _BYTES _BYTES _BYTES);",
        "HL_PRIM void HL_NAME(flight_sample_color_lut)(vbyte * arg0, vbyte * arg1, float arg2, float arg3, float arg4) { flight_sample_color_lut((void *)arg0, (void *)arg1, (float)arg2, (float)arg3, (float)arg4); }",
        "DEFINE_PRIM(_VOID, flight_sample_color_lut, _BYTES _BYTES _F32 _F32 _F32);",
        "HL_PRIM vbyte * HL_NAME(flight_read_abc_file)(vbyte * arg0, int arg1) { return (vbyte *)flight_read_abc_file((const uint8_t *)arg0, (size_t)arg1); }",
        "DEFINE_PRIM(_BYTES, flight_read_abc_file, _BYTES _I32);",
    ] {
        assert_line(&shim, line);
    }
}

#[test]
fn random_gaussian_pair_outputs_are_typed_f64_hashlink_references() {
    let (header, shim) = generated();
    assert_line(
        &header,
        "void flight_random_gaussian_pair(double (*arg0)(void *), void * arg1, double arg2, double arg3, double * arg4, double * arg5);",
    );
    assert_line(
        &shim,
        "HL_PRIM void HL_NAME(flight_random_gaussian_pair)(vbyte * arg0, vbyte * arg1, double arg2, double arg3, double * arg4, double * arg5) { flight_random_gaussian_pair((double (*)(void *))arg0, (void *)arg1, (double)arg2, (double)arg3, (double *)arg4, (double *)arg5); }",
    );
    assert_line(
        &shim,
        "DEFINE_PRIM(_VOID, flight_random_gaussian_pair, _BYTES _BYTES _F64 _F64 _REF(_F64) _REF(_F64));",
    );
    // Outside the complete Option-field quartets below, only tuple, variant and outcome-reason outputs are
    // references; a new `_REF` carrier must be a deliberate ABI change.
    let mut references: Vec<_> = shim
        .lines()
        .filter(|line| line.starts_with("DEFINE_PRIM") && line.contains("_REF("))
        .collect();
    references.sort();
    let optional_fields: Vec<_> = references
        .iter()
        .copied()
        .filter(|line| {
            let mut columns = line.split(',').map(str::trim);
            let _return_carrier = columns.next();
            let Some(name) = columns.next() else {
                return false;
            };
            let Some(suffix) = name.strip_prefix("flight_get_") else {
                return false;
            };
            return ["has", "clear", "set"]
                .iter()
                .all(|verb| shim.contains(&format!(", flight_{verb}_{suffix}, ")));
        })
        .collect();
    assert!(
        optional_fields.len() > 1_000,
        "expected the generated Option-scalar family, found {}",
        optional_fields.len()
    );
    references.retain(|line| !optional_fields.contains(line));
    assert_eq!(
        references,
        [
            "DEFINE_PRIM(_BOOL, flight_announce_accessibility, _BYTES _BYTES _I32 _REF(_I32));",
            "DEFINE_PRIM(_BOOL, flight_clear_accessibility_tree, _BYTES _REF(_I32));",
            "DEFINE_PRIM(_BOOL, flight_get_amf_value_boolean, _BYTES _REF(_BOOL));",
            "DEFINE_PRIM(_BOOL, flight_get_amf_value_date, _BYTES _REF(_F64));",
            "DEFINE_PRIM(_BOOL, flight_get_amf_value_integer, _BYTES _REF(_I32));",
            "DEFINE_PRIM(_BOOL, flight_get_amf_value_number, _BYTES _REF(_F64));",
            "DEFINE_PRIM(_BOOL, flight_get_index_range_for_cluster, _BYTES _I32 _I32 _REF(_I32) _REF(_I32));",
            "DEFINE_PRIM(_BOOL, flight_get_log_value_bool, _BYTES _REF(_BOOL));",
            "DEFINE_PRIM(_BOOL, flight_get_log_value_number, _BYTES _REF(_F64));",
            "DEFINE_PRIM(_BOOL, flight_get_path_last_point, _BYTES _REF(_F64) _REF(_F64));",
            "DEFINE_PRIM(_BOOL, flight_get_scene_document_yaml_subset_value_boolean, _BYTES _REF(_BOOL));",
            "DEFINE_PRIM(_BOOL, flight_get_scene_document_yaml_subset_value_number, _BYTES _REF(_F64));",
            "DEFINE_PRIM(_BOOL, flight_get_shape_command_token_boolean, _BYTES _REF(_BOOL));",
            "DEFINE_PRIM(_BOOL, flight_get_shape_command_token_number, _BYTES _REF(_F64));",
            "DEFINE_PRIM(_BOOL, flight_get_snapshot_value_bool, _BYTES _REF(_BOOL));",
            "DEFINE_PRIM(_BOOL, flight_get_snapshot_value_number, _BYTES _REF(_F64));",
            "DEFINE_PRIM(_BOOL, flight_get_timeline_frame_arg_frame, _BYTES _REF(_I32));",
            "DEFINE_PRIM(_BOOL, flight_remove_accessibility_node, _BYTES _BYTES _REF(_I32));",
            "DEFINE_PRIM(_BOOL, flight_set_accessibility_focus, _BYTES _BYTES _REF(_I32));",
            "DEFINE_PRIM(_BOOL, flight_set_accessibility_node, _BYTES _BYTES _REF(_I32));",
            "DEFINE_PRIM(_VOID, flight_physics2d_abi_body_flag, _REF(_I32) _REF(_I32) _REF(_I32) _REF(_I32) _REF(_I32));",
            "DEFINE_PRIM(_VOID, flight_physics2d_abi_body_type, _REF(_I32) _REF(_I32) _REF(_I32));",
            "DEFINE_PRIM(_VOID, flight_physics2d_abi_capability, _REF(_I32) _REF(_I32) _REF(_I32) _REF(_I32));",
            "DEFINE_PRIM(_VOID, flight_physics2d_abi_command_kind, _REF(_I32) _REF(_I32) _REF(_I32) _REF(_I32) _REF(_I32) _REF(_I32) _REF(_I32) _REF(_I32) _REF(_I32) _REF(_I32) _REF(_I32) _REF(_I32) _REF(_I32) _REF(_I32));",
            "DEFINE_PRIM(_VOID, flight_physics2d_abi_contact_flag, _REF(_I32) _REF(_I32) _REF(_I32));",
            "DEFINE_PRIM(_VOID, flight_physics2d_abi_joint_flag, _REF(_I32) _REF(_I32) _REF(_I32) _REF(_I32) _REF(_I32) _REF(_I32) _REF(_I32));",
            "DEFINE_PRIM(_VOID, flight_physics2d_abi_joint_kind, _REF(_I32) _REF(_I32) _REF(_I32) _REF(_I32) _REF(_I32) _REF(_I32) _REF(_I32) _REF(_I32) _REF(_I32));",
            "DEFINE_PRIM(_VOID, flight_physics2d_abi_shape_kind, _REF(_I32) _REF(_I32) _REF(_I32) _REF(_I32) _REF(_I32) _REF(_I32) _REF(_I32));",
            "DEFINE_PRIM(_VOID, flight_physics2d_abi_solver_config_flag, _REF(_I32) _REF(_I32) _REF(_I32));",
            "DEFINE_PRIM(_VOID, flight_random_gaussian_pair, _BYTES _BYTES _F64 _F64 _REF(_F64) _REF(_F64));",
        ]
    );
}

#[test]
fn option_scalar_field_getters_use_exact_native_reference_carriers() {
    let (header, shim) = generated();
    for (field, c_type, hl_type) in [
        ("spawn_rate", "float", "_F32"),
        ("looping", "bool", "_BOOL"),
    ] {
        let suffix = format!("particle_emitter_config_options_{field}");
        assert_line(
            &header,
            &format!("bool flight_get_{suffix}(void * arg0, {c_type} * arg1);"),
        );
        assert_line(
            &shim,
            &format!("DEFINE_PRIM(_BOOL, flight_get_{suffix}, _BYTES _REF({hl_type}));"),
        );
        for verb in ["has", "clear", "set"] {
            assert!(
                header.contains(&format!(" flight_{verb}_{suffix}(")),
                "missing {verb} companion for {suffix}"
            );
        }
    }
}

// A tuple output HashLink cannot reference keeps its exact C scalar pointer: `size_t *` in the
// header, an opaque `vbyte *` in the shim that is cast to that pointer, never `void *`.
#[test]
fn usize_tuple_outputs_are_size_t_pointers_in_c() {
    let (header, shim) = generated();
    assert_line(
        &header,
        "void flight_physics2d_abi_command_header_offset(size_t * arg0, size_t * arg1, size_t * arg2, size_t * arg3);",
    );
    assert_line(
        &shim,
        "HL_PRIM void HL_NAME(flight_physics2d_abi_command_header_offset)(vbyte * arg0, vbyte * arg1, vbyte * arg2, vbyte * arg3) { flight_physics2d_abi_command_header_offset((size_t *)arg0, (size_t *)arg1, (size_t *)arg2, (size_t *)arg3); }",
    );
    assert_line(
        &shim,
        "DEFINE_PRIM(_VOID, flight_physics2d_abi_command_header_offset, _BYTES _BYTES _BYTES _BYTES);",
    );
}

#[test]
fn skip_reduction_carriers_have_exact_header_and_hashlink_registrations() {
    let (header, shim) = generated();
    for (prototype, registration) in [
        // &[&str] -> borrowed C string array + length.
        (
            "char * flight_join_file_path(const char * const * arg0, size_t arg1);",
            "DEFINE_PRIM(_BYTES, flight_join_file_path, _BYTES _I32);",
        ),
        // Option<&dyn TextureVariant> monomorphized to nullable concrete pointers.
        (
            "bool flight_equals_texture__texture__texture(void * arg0, void * arg1);",
            "DEFINE_PRIM(_BOOL, flight_equals_texture__texture__texture, _BYTES _BYTES);",
        ),
        // Option<TextureSourceRef> -> nullable opaque handle.
        (
            "void flight_set_texture_source__texture(void * arg0, void * arg1 /* cloned; caller retains its handle */);",
            "DEFINE_PRIM(_VOID, flight_set_texture_source__texture, _BYTES _BYTES);",
        ),
        (
            "void flight_set_cube_texture_face(void * arg0, size_t arg1, void * arg2 /* cloned; caller retains its handle */);",
            "DEFINE_PRIM(_VOID, flight_set_cube_texture_face, _BYTES _I32 _BYTES);",
        ),
        // Option<scalar tuple> -> bool presence + typed out references.
        (
            "bool flight_get_path_last_point(void * arg0, double * arg1, double * arg2);",
            "DEFINE_PRIM(_BOOL, flight_get_path_last_point, _BYTES _REF(_F64) _REF(_F64));",
        ),
        (
            "bool flight_get_index_range_for_cluster(void * arg0, int32_t arg1, int32_t arg2, int32_t * arg3, int32_t * arg4);",
            "DEFINE_PRIM(_BOOL, flight_get_index_range_for_cluster, _BYTES _I32 _I32 _REF(_I32) _REF(_I32));",
        ),
        // Signal<()> and Option<Signal<()>> -> owned opaque handles released by one free.
        (
            "void * flight_enable_command_history_signals(void * arg0);",
            "DEFINE_PRIM(_BYTES, flight_enable_command_history_signals, _BYTES);",
        ),
        (
            "void * flight_get_command_history_signals(void * arg0);",
            "DEFINE_PRIM(_BYTES, flight_get_command_history_signals, _BYTES);",
        ),
        (
            "void flight_free_unit_signal(void * arg0);",
            "DEFINE_PRIM(_VOID, flight_free_unit_signal, _BYTES);",
        ),
    ] {
        assert_line(&header, prototype);
        assert_line(&shim, registration);
    }
}

#[test]
fn ownership_contracts_name_real_frees_and_borrow_anchors() {
    let wrappers = generated_wrappers();
    let (header, shim) = generated();

    let mut ownership_comments = 0usize;
    for line in header.lines().filter(|line| {
        line.starts_with("/* Caller owns ")
            || line.starts_with("/* On successful completion, caller owns ")
    }) {
        let named_free = line
            .split_once("; call ")
            .and_then(|(_, rest)| rest.strip_suffix(" when done. */"))
            .unwrap_or_else(|| panic!("malformed ownership comment: {line}"));
        let free = named_free.strip_suffix(" for each").unwrap_or(named_free);
        assert!(
            header.lines().any(|prototype| {
                prototype.starts_with("void ")
                    && prototype
                        .strip_prefix("void ")
                        .is_some_and(|prototype| prototype.starts_with(&format!("{free}(")))
            }),
            "ownership comment names missing free {free}"
        );
        ownership_comments += 1;
    }
    assert!(
        ownership_comments > 0,
        "generated header has no ownership contracts"
    );

    for line in header
        .lines()
        .filter(|line| line.starts_with("/* Borrowed return;"))
    {
        assert!(line.contains("do not free; valid while "), "{line}");
        assert!(!line.contains("all originating input handles"), "{line}");
    }

    for line in [
        "/* Caller owns the return value; call flight_free_command_history_ref when done. */",
        "void * flight_create_command_history(void);",
        "void flight_free_command_history_ref(void * arg0);",
        "void flight_free_bitmap_ref(void * arg0);",
        "/* Borrowed return; do not free; valid while the machine input handle remains alive. */",
    ] {
        assert_line(&header, line);
    }
    // Bitmap is a canonical carrier: its one shared-handle free, and no raw-value free.
    assert_line(
        &wrappers,
        "pub unsafe extern \"C\" fn flight_free_bitmap_ref(ptr: *mut flight_sdk::Ref<flight_sdk::Bitmap>) {",
    );
    assert!(!wrappers.contains("fn flight_free_bitmap(ptr"));
    assert!(!header.contains("void flight_free_bitmap(void * arg0);"));
    for line in [
        "DEFINE_PRIM(_BYTES, flight_create_command_history, _NO_ARG);",
        "DEFINE_PRIM(_VOID, flight_free_command_history_ref, _BYTES);",
    ] {
        assert_line(&shim, line);
    }

    let borrowed = wrappers
        .split("pub unsafe extern \"C\" fn flight_get_animation_state_machine_current_state")
        .nth(1)
        .expect("missing representative borrowed return")
        .split("#[unsafe(no_mangle)]")
        .next()
        .unwrap();
    assert!(!borrowed.contains("Box::into_raw"));
}

#[test]
fn non_entity_create_result_uses_inner_carriers_and_owned_ref_handles() {
    let out_dir = Path::new(env!("OUT_DIR"));
    let wrappers = fs::read_to_string(out_dir.join("ffi_generated.rs")).unwrap();
    let stats = fs::read_to_string(out_dir.join("ffi_stats.txt")).unwrap();
    let (header, shim) = generated();

    for (name, inner) in [
        ("create_device_capabilities", "DeviceCapabilities"),
        ("create_device_display_metrics", "DeviceDisplayMetrics"),
        ("create_device_info", "DeviceInfo"),
        ("create_modifier_registry", "ModifierRegistry"),
        ("create_safe_area_insets", "SafeAreaInsets"),
    ] {
        assert_line(
            &wrappers,
            &format!("pub unsafe extern \"C\" fn flight_{name}() -> *mut flight_sdk::{inner} {{"),
        );
        assert_line(&header, &format!("void * flight_{name}(void);"));
        assert_line(
            &shim,
            &format!("DEFINE_PRIM(_BYTES, flight_{name}, _NO_ARG);"),
        );
    }

    for name in [
        "create_default_edit_menu_template",
        "create_default_file_menu_template",
        "create_default_help_menu_template",
        "create_default_view_menu_template",
        "create_default_window_menu_template",
    ] {
        assert_line(
            &wrappers,
            &format!("pub unsafe extern \"C\" fn flight_{name}() -> *mut std::ffi::c_void {{"),
        );
        assert_line(&header, &format!("void * flight_{name}(void);"));
        assert_line(
            &shim,
            &format!("DEFINE_PRIM(_BYTES, flight_{name}, _NO_ARG);"),
        );
    }

    for line in [
        "pub unsafe extern \"C\" fn flight_create_menu_item_template(template: *const std::ffi::c_void) -> *mut std::ffi::c_void {",
        "pub unsafe extern \"C\" fn flight_create_default_app_menu_template(app_name: *const std::ffi::c_char) -> *mut std::ffi::c_void {",
        "pub unsafe extern \"C\" fn flight_free_menu_item_template_ref(ptr: *mut flight_sdk::Ref<flight_sdk::MenuItemTemplate>) {",
        "    return Box::into_raw(Box::new(flight_sdk::create_safe_area_insets()));",
    ] {
        assert_line(&wrappers, line);
    }
    let owned_ref = r#"pub unsafe extern "C" fn flight_create_default_edit_menu_template() -> *mut std::ffi::c_void {
    let arc = flight_sdk::create_default_edit_menu_template();
    return Box::into_raw(Box::new(arc)) as *mut std::ffi::c_void;
}"#;
    assert!(
        wrappers.contains(owned_ref),
        "missing owned Ref return:\n{owned_ref}"
    );

    for line in [
        "void * flight_create_menu_item_template(void * arg0);",
        "void * flight_create_default_app_menu_template(const char * arg0);",
        "void flight_free_menu_item_template_ref(void * arg0);",
    ] {
        assert_line(&header, line);
    }
    for line in [
        "DEFINE_PRIM(_BYTES, flight_create_menu_item_template, _BYTES);",
        "DEFINE_PRIM(_BYTES, flight_create_default_app_menu_template, _BYTES);",
        "DEFINE_PRIM(_VOID, flight_free_menu_item_template_ref, _BYTES);",
    ] {
        assert_line(&shim, line);
    }

    assert!(!stats.contains("NonEntityCreateResult"));
}

// C cannot construct a HostConnectivityStatusCapability, which holds an `Arc<dyn Fn>`; that is true of
// every host capability, so the getter generates and is classified exempt|host_capability until a
// host lends one, like the other host-capability getters.
#[test]
fn connectivity_getter_is_a_host_capability_exemption() {
    let wrappers = generated_wrappers();
    let (header, _) = generated();
    assert!(wrappers.contains("fn flight_get_connectivity_online("));
    assert!(header.contains(" flight_get_connectivity_online("));
    let graph =
        fs::read_to_string(Path::new(env!("OUT_DIR")).join("ffi_reachability_graph.tsv")).unwrap();
    assert!(graph.contains(
        "function|flight_get_connectivity_online|surface|policy-exempt|host_capability\n"
    ));
}

#[test]
fn owned_readers_and_effect_snapshots_have_exact_c_and_hashlink_shapes() {
    let (header, shim) = generated();
    for line in [
        "void flight_free_owned_byte_reader(void * arg0);",
        "void * flight_create_byte_reader(const uint8_t * arg0, size_t arg1, int64_t arg2);",
        "bool flight_has_byte_reader_bytes(void * arg0, size_t arg1);",
        "uint32_t flight_read_byte_reader_u24_big_endian(void * arg0);",
        "void * flight_create_spine_binary_reader(const uint8_t * arg0, size_t arg1);",
        "char * flight_read_spine_binary_string(void * arg0);",
        "bool flight_is_spine_binary_reader_overrun(void * arg0);",
        "void * flight_get_effect_inputs(void * arg0);",
        "size_t flight_get_effect_inputs_result_len(void * arg0);",
        "int32_t flight_get_effect_inputs_result_get(void * arg0, size_t arg1);",
        "void flight_get_effect_inputs_result_free(void * arg0);",
        "void * flight_get_effect_kinds(void);",
        "char * flight_get_effect_kinds_result_get(void * arg0, size_t arg1);",
        "void flight_get_effect_kinds_result_free(void * arg0);",
    ] {
        assert_line(&header, line);
    }
    for line in [
        "DEFINE_PRIM(_VOID, flight_free_owned_byte_reader, _BYTES);",
        "DEFINE_PRIM(_BYTES, flight_create_byte_reader, _BYTES _I32 _I64);",
        "DEFINE_PRIM(_BOOL, flight_has_byte_reader_bytes, _BYTES _I32);",
        "DEFINE_PRIM(_I32, flight_read_byte_reader_u24_big_endian, _BYTES);",
        "DEFINE_PRIM(_BYTES, flight_create_spine_binary_reader, _BYTES _I32);",
        "DEFINE_PRIM(_BYTES, flight_read_spine_binary_string, _BYTES);",
        "DEFINE_PRIM(_BOOL, flight_is_spine_binary_reader_overrun, _BYTES);",
        "DEFINE_PRIM(_BYTES, flight_get_effect_inputs, _BYTES);",
        "DEFINE_PRIM(_I32, flight_get_effect_inputs_result_len, _BYTES);",
        "DEFINE_PRIM(_I32, flight_get_effect_inputs_result_get, _BYTES _I32);",
        "DEFINE_PRIM(_VOID, flight_get_effect_inputs_result_free, _BYTES);",
        "DEFINE_PRIM(_BYTES, flight_get_effect_kinds, _NO_ARG);",
        "DEFINE_PRIM(_BYTES, flight_get_effect_kinds_result_get, _BYTES _I32);",
        "DEFINE_PRIM(_VOID, flight_get_effect_kinds_result_free, _BYTES);",
    ] {
        assert_line(&shim, line);
    }
}

// `Option<&mut Vec<ImportDiagnostic>>` lowers to one nullable opaque list carrier, and the list's
// helpers are plain scalar, string and pointer carriers on both sides.
#[test]
fn optional_diagnostics_lower_to_a_nullable_import_diagnostic_list() {
    let (header, shim) = generated();
    for (prototype, registration) in [
        (
            "void * flight_parse_cocos_plist_spritesheet(const char * arg0, void * arg1);",
            "DEFINE_PRIM(_BYTES, flight_parse_cocos_plist_spritesheet, _BYTES _BYTES);",
        ),
        (
            "void * flight_create_import_diagnostic_list(void);",
            "DEFINE_PRIM(_BYTES, flight_create_import_diagnostic_list, _NO_ARG);",
        ),
        (
            "void flight_clear_import_diagnostic_list(void * arg0);",
            "DEFINE_PRIM(_VOID, flight_clear_import_diagnostic_list, _BYTES);",
        ),
        (
            "void flight_destroy_import_diagnostic_list(void * arg0);",
            "DEFINE_PRIM(_VOID, flight_destroy_import_diagnostic_list, _BYTES);",
        ),
        (
            "size_t flight_get_import_diagnostic_list_length(void * arg0);",
            "DEFINE_PRIM(_I32, flight_get_import_diagnostic_list_length, _BYTES);",
        ),
        (
            "int32_t flight_get_import_diagnostic_list_severity(void * arg0, size_t arg1);",
            "DEFINE_PRIM(_I32, flight_get_import_diagnostic_list_severity, _BYTES _I32);",
        ),
        (
            "char * flight_get_import_diagnostic_list_message(void * arg0, size_t arg1);",
            "DEFINE_PRIM(_BYTES, flight_get_import_diagnostic_list_message, _BYTES _I32);",
        ),
        (
            "float flight_get_import_diagnostic_list_detail_number(void * arg0, size_t arg1, size_t arg2);",
            "DEFINE_PRIM(_F32, flight_get_import_diagnostic_list_detail_number, _BYTES _I32 _I32);",
        ),
    ] {
        assert_line(&header, prototype);
        assert_line(&shim, registration);
    }
    let wrappers = fs::read_to_string(Path::new(env!("OUT_DIR")).join("ffi_generated.rs")).unwrap();
    assert!(wrappers.contains("unsafe { ffi_import_diagnostic_list_values(diagnostics) }"));
    assert!(wrappers.contains("fn flight_collect_rive_core_type_counts(out: *mut FfiU64CountMap"));
}

#[test]
fn import_diagnostic_formatter_uses_owned_list_items() {
    let (header, shim) = generated();
    assert_line(
        &header,
        "char * flight_format_import_diagnostic(void * arg0, size_t arg1);",
    );
    assert_line(
        &shim,
        "DEFINE_PRIM(_BYTES, flight_format_import_diagnostic, _BYTES _I32);",
    );
    let wrappers = generated_wrappers();
    assert!(wrappers.contains(
        "fn flight_format_import_diagnostic(list: *mut FfiImportDiagnosticList, index: usize)"
    ));
    assert!(wrappers.contains("ffi_import_diagnostic_list_item(list, index)"));
    let graph =
        fs::read_to_string(Path::new(env!("OUT_DIR")).join("ffi_reachability_graph.tsv")).unwrap();
    assert!(graph.contains(
        "function|flight_format_import_diagnostic|surface|reachable|-\nconsume|flight_format_import_diagnostic|Box<FfiImportDiagnosticList>\n"
    ));
    assert!(
        !graph.contains(
            "consume|flight_format_import_diagnostic|*const flight_sdk::ImportDiagnostic"
        )
    );
}

#[test]
fn capture_baseline_provenance_has_a_non_null_default_carrier() {
    let (header, shim) = generated();
    assert_line(
        &header,
        "void * flight_create_capture_baseline_provenance(void);",
    );
    assert_line(
        &shim,
        "DEFINE_PRIM(_BYTES, flight_create_capture_baseline_provenance, _NO_ARG);",
    );
    let wrappers = generated_wrappers();
    assert!(
        wrappers
            .contains("Box::into_raw(Box::new(flight_sdk::CaptureBaselineProvenance::default()))")
    );
    let graph =
        fs::read_to_string(Path::new(env!("OUT_DIR")).join("ffi_reachability_graph.tsv")).unwrap();
    assert!(graph.contains(
        "function|flight_create_capture_baseline_provenance|support|reachable|-\nproduce|flight_create_capture_baseline_provenance|Box<flight_sdk::CaptureBaselineProvenance>\n"
    ));
    assert!(graph.contains(
        "function|flight_set_capture_baseline_provenance|surface|reachable|-\nconsume|flight_set_capture_baseline_provenance|Box<flight_sdk::CaptureBaseline>\nconsume|flight_set_capture_baseline_provenance|Box<flight_sdk::CaptureBaselineProvenance>\n"
    ));
}

#[test]
fn texture_container_selection_uses_caller_producible_carriers() {
    let (header, shim) = generated();
    assert_line(
        &header,
        "void * flight_create_texture_container(const char * arg0);",
    );
    assert_line(
        &shim,
        "DEFINE_PRIM(_BYTES, flight_create_texture_container, _BYTES);",
    );
    assert_line(
        &header,
        "void * flight_select_texture_container(void * arg0, size_t arg1, const char * const * arg2, size_t arg3);",
    );
    assert_line(
        &shim,
        "DEFINE_PRIM(_BYTES, flight_select_texture_container, _BYTES _I32 _BYTES _I32);",
    );
    let wrappers = generated_wrappers();
    assert!(
        wrappers.contains("ffi_owned_c_string_array(supported_formats_ptr, supported_formats_len)")
    );
    assert!(
        wrappers.contains(
            "flight_sdk::texture_formats::contract::parse_texture_container_format(value)"
        )
    );
    let graph =
        fs::read_to_string(Path::new(env!("OUT_DIR")).join("ffi_reachability_graph.tsv")).unwrap();
    assert!(graph.contains(
        "function|flight_create_texture_container|support|reachable|-\nproduce|flight_create_texture_container|Box<flight_sdk::TextureContainer>\n"
    ));
    assert!(graph.contains(
        "function|flight_select_texture_container|surface|reachable|-\nconsume|flight_select_texture_container|Box<flight_sdk::TextureContainer>\nproduce|flight_select_texture_container|Box<flight_sdk::TextureContainer>\n"
    ));
    assert!(!graph.contains(
        "consume|flight_select_texture_container|*const flight_sdk::TextureContainerFormat"
    ));
}

#[test]
fn empty_requirement_catalogs_enable_codegen_plans() {
    let (header, shim) = generated();
    assert_line(
        &header,
        "void * flight_create_empty_requirement_catalog(void);",
    );
    assert_line(
        &shim,
        "DEFINE_PRIM(_BYTES, flight_create_empty_requirement_catalog, _NO_ARG);",
    );
    let wrappers = generated_wrappers();
    assert!(wrappers.contains("flight_sdk::create_requirement_catalog(&[], &[], &[])"));
    let graph =
        fs::read_to_string(Path::new(env!("OUT_DIR")).join("ffi_reachability_graph.tsv")).unwrap();
    assert!(graph.contains(
        "function|flight_create_empty_requirement_catalog|support|reachable|-\nproduce|flight_create_empty_requirement_catalog|Box<flight_sdk::RequirementCatalog>\n"
    ));
    assert!(graph.contains(
        "function|flight_create_requirement_codegen_plan|surface|reachable|-\nconsume|flight_create_requirement_codegen_plan|Box<flight_sdk::RequirementCatalog>\nconsume|flight_create_requirement_codegen_plan|Box<flight_sdk::RequirementSet>\nproduce|flight_create_requirement_codegen_plan|Box<flight_sdk::RequirementCodegenPlan>\n"
    ));
}

#[test]
fn requirement_catalog_entries_use_owned_support_handles() {
    let (header, shim) = generated();
    assert_line(
        &header,
        "void * flight_create_requirement_catalog_entry(const char * arg0, const char * arg1, const char * arg2, const char * arg3, const char * arg4);",
    );
    assert_line(
        &header,
        "void flight_free_requirement_catalog_entry(void * arg0);",
    );
    assert_line(
        &shim,
        "DEFINE_PRIM(_BYTES, flight_create_requirement_catalog_entry, _BYTES _BYTES _BYTES _BYTES _BYTES);",
    );
    let wrappers = generated_wrappers();
    assert!(wrappers.contains("flight_sdk::RequirementCatalogEntry {"));
    assert!(wrappers.contains("flight_sdk::requirement::contract::parse_requirement_facet"));
    let graph =
        fs::read_to_string(Path::new(env!("OUT_DIR")).join("ffi_reachability_graph.tsv")).unwrap();
    assert!(graph.contains(
        "function|flight_create_requirement_catalog_entry|support|reachable|-\nproduce|flight_create_requirement_catalog_entry|Box<flight_sdk::RequirementCatalogEntry>\n"
    ));
    assert!(graph.contains(
        "function|flight_get_requirement_catalog_entry_family_order|surface|reachable|-\nconsume|flight_get_requirement_catalog_entry_family_order|Box<flight_sdk::RequirementCatalogEntry>\n"
    ));
}

#[test]
fn requirement_catalog_entry_lists_lower_query_outputs() {
    let (header, shim) = generated();
    assert_line(
        &header,
        "void * flight_create_requirement_catalog_entry_list(void);",
    );
    assert_line(
        &header,
        "void flight_free_requirement_catalog_entry_list(void * arg0);",
    );
    assert_line(
        &shim,
        "DEFINE_PRIM(_BYTES, flight_create_requirement_catalog_entry_list, _NO_ARG);",
    );
    let wrappers = generated_wrappers();
    assert!(wrappers.contains("std::sync::Arc::as_ptr(entry)"));
    let graph =
        fs::read_to_string(Path::new(env!("OUT_DIR")).join("ffi_reachability_graph.tsv")).unwrap();
    assert!(graph.contains(
        "function|flight_create_requirement_catalog_entry_list|support|reachable|-\nproduce|flight_create_requirement_catalog_entry_list|Box<Vec<flight_sdk::RequirementCatalogEntryRef>>\n"
    ));
    assert!(graph.contains(
        "function|flight_find_requirement_catalog_entries|surface|reachable|-\nconsume|flight_find_requirement_catalog_entries|Box<Vec<flight_sdk::RequirementCatalogEntryRef>>\nconsume|flight_find_requirement_catalog_entries|Box<flight_sdk::RequirementCatalog>\n"
    ));
    assert!(graph.contains(
        "function|flight_get_requirement_catalog_entries|surface|reachable|-\nconsume|flight_get_requirement_catalog_entries|Box<Vec<flight_sdk::RequirementCatalogEntryRef>>\nconsume|flight_get_requirement_catalog_entries|Box<flight_sdk::RequirementCatalog>\n"
    ));
}

#[test]
fn requirement_sets_use_registered_lists_and_canonical_facets() {
    let (header, shim) = generated();
    assert_line(
        &header,
        "void * flight_create_requirement_set(const char * const * arg0, size_t arg1, void * arg2);",
    );
    assert_line(
        &shim,
        "DEFINE_PRIM(_BYTES, flight_create_requirement_set, _BYTES _I32 _BYTES);",
    );
    let wrappers = generated_wrappers();
    assert!(wrappers.contains("flight_sdk::requirement::contract::parse_requirement_facet(value)"));
    assert!(wrappers.contains("ffi_requirement_list_values(requirements)"));
    let graph =
        fs::read_to_string(Path::new(env!("OUT_DIR")).join("ffi_reachability_graph.tsv")).unwrap();
    assert!(graph.contains(
        "function|flight_create_requirement_set|surface|reachable|-\nconsume|flight_create_requirement_set|Box<FfiRequirementList>\nproduce|flight_create_requirement_set|Box<flight_sdk::RequirementSet>\n"
    ));
    assert!(
        !graph.contains("consume|flight_create_requirement_set|*const flight_sdk::Requirement")
    );
    assert!(
        !graph
            .contains("consume|flight_create_requirement_set|*const flight_sdk::RequirementFacet")
    );
}

#[test]
fn accessibility_nodes_have_an_owned_support_carrier() {
    let (header, shim) = generated();
    for (prototype, registration) in [
        (
            "void * flight_create_accessibility_node_handle(const char * arg0, const char * arg1);",
            "DEFINE_PRIM(_BYTES, flight_create_accessibility_node_handle, _BYTES _BYTES);",
        ),
        (
            "void flight_free_accessibility_node_handle(void * arg0);",
            "DEFINE_PRIM(_VOID, flight_free_accessibility_node_handle, _BYTES);",
        ),
    ] {
        assert_line(&header, prototype);
        assert_line(&shim, registration);
    }
    let wrappers = generated_wrappers();
    assert!(wrappers.contains("flight_sdk::create_accessibility_node(id, role)"));
    assert!(!wrappers.contains("fn flight_create_accessibility_node("));
    let graph =
        fs::read_to_string(Path::new(env!("OUT_DIR")).join("ffi_reachability_graph.tsv")).unwrap();
    assert!(graph.contains(
        "function|flight_create_accessibility_node_handle|support|reachable|-\nproduce|flight_create_accessibility_node_handle|Box<flight_sdk::AccessibilityNode>\n"
    ));
    assert!(graph.contains(
        "function|flight_set_accessibility_node|surface|policy-exempt|host_capability\n"
    ));
    assert!(
        graph
            .contains("consume|flight_set_accessibility_node|Box<flight_sdk::AccessibilityNode>\n")
    );
    assert!(
        !graph
            .contains("consume|flight_set_accessibility_node|*const flight_sdk::AccessibilityNode")
    );
}

#[test]
fn permission_name_arrays_use_owned_string_carriers() {
    let (header, shim) = generated();
    assert_line(
        &header,
        "void flight_get_permission_states(void * arg0, void * arg1, void * arg2, const char * const * arg3, size_t arg4, void (*arg5)(void *, void *, char *), void * arg6);",
    );
    assert_line(
        &shim,
        "DEFINE_PRIM(_VOID, flight_get_permission_states, _BYTES _BYTES _BYTES _BYTES _I32 _BYTES _BYTES);",
    );
    let wrappers = generated_wrappers();
    assert!(wrappers.contains("names_ptr: *const *const std::ffi::c_char"));
    assert!(wrappers.contains(
        "let names_strings = unsafe { ffi_owned_c_string_array(names_ptr, names_len) };"
    ));
    let graph =
        fs::read_to_string(Path::new(env!("OUT_DIR")).join("ffi_reachability_graph.tsv")).unwrap();
    assert!(
        graph.contains(
            "function|flight_get_permission_states|surface|policy-exempt|host_capability\n"
        )
    );
    assert!(
        !graph.contains("consume|flight_get_permission_states|*const flight_sdk::PermissionName")
    );
}

// A Clone Rust type still needs a genuine public producer before C may transfer it. StateRef's
// generated variant constructors are that producer, so the transition's optional easing curve
// lowers to a nullable typed function pointer with its context and release.
#[test]
fn optional_callbacks_lower_to_nullable_typed_function_pointers() {
    let (header, shim) = generated();
    assert!(header.contains(
        "bool flight_transition_animation_state_machine(void * arg0, void * arg1 /* ownership transferred; do not use or free after call */, double arg2, float (*arg3)(void *, float), void * arg4, void (*arg5)(void *));"
    ));
    assert!(shim.contains("(flight_transition_animation_state_machine)"));
    assert!(
        !generated_stats().contains("ownership_policy_skip(transition_animation_state_machine)")
    );
}

#[test]
fn shape_bounds_context_vtable_and_failure_boundary_are_pinned() {
    let out_dir = Path::new(env!("OUT_DIR"));
    let wrappers = fs::read_to_string(out_dir.join("ffi_generated.rs")).unwrap();
    let stats = fs::read_to_string(out_dir.join("ffi_stats.txt")).unwrap();
    let (header, shim) = generated();

    for (rust_member, c_member) in [
        (
            "    pub close_path: Option<unsafe extern \"C-unwind\" fn(*mut std::ffi::c_void) -> bool>,",
            "bool (*close_path)(void *context);",
        ),
        (
            "    pub cubic_curve_to: Option<unsafe extern \"C-unwind\" fn(*mut std::ffi::c_void, f64, f64, f64, f64, f64, f64) -> bool>,",
            "bool (*cubic_curve_to)(void *context, double control_x1, double control_y1, double control_x2, double control_y2, double x, double y);",
        ),
        (
            "    pub draw_circle: Option<unsafe extern \"C-unwind\" fn(*mut std::ffi::c_void, f64, f64, f64) -> bool>,",
            "bool (*draw_circle)(void *context, double center_x, double center_y, double radius);",
        ),
        (
            "    pub draw_ellipse: Option<unsafe extern \"C-unwind\" fn(*mut std::ffi::c_void, f64, f64, f64, f64) -> bool>,",
            "bool (*draw_ellipse)(void *context, double center_x, double center_y, double radius_x, double radius_y);",
        ),
        (
            "    pub draw_rectangle: Option<unsafe extern \"C-unwind\" fn(*mut std::ffi::c_void, f64, f64, f64, f64) -> bool>,",
            "bool (*draw_rectangle)(void *context, double x, double y, double width, double height);",
        ),
        (
            "    pub draw_rounded_rectangle: Option<unsafe extern \"C-unwind\" fn(*mut std::ffi::c_void, f64, f64, f64, f64, f64) -> bool>,",
            "bool (*draw_rounded_rectangle)(void *context, double x, double y, double width, double height, double radius);",
        ),
        (
            "    pub expand_point: Option<unsafe extern \"C-unwind\" fn(*mut std::ffi::c_void, f64, f64) -> bool>,",
            "bool (*expand_point)(void *context, double x, double y);",
        ),
        (
            "    pub flush_path: Option<unsafe extern \"C-unwind\" fn(*mut std::ffi::c_void) -> bool>,",
            "bool (*flush_path)(void *context);",
        ),
        (
            "    pub line_to: Option<unsafe extern \"C-unwind\" fn(*mut std::ffi::c_void, f64, f64) -> bool>,",
            "bool (*line_to)(void *context, double x, double y);",
        ),
        (
            "    pub move_to: Option<unsafe extern \"C-unwind\" fn(*mut std::ffi::c_void, f64, f64) -> bool>,",
            "bool (*move_to)(void *context, double x, double y);",
        ),
        (
            "    pub quadratic_curve_to: Option<unsafe extern \"C-unwind\" fn(*mut std::ffi::c_void, f64, f64, f64, f64) -> bool>,",
            "bool (*quadratic_curve_to)(void *context, double control_x, double control_y, double x, double y);",
        ),
        (
            "    pub set_stroke_style: Option<unsafe extern \"C-unwind\" fn(*mut std::ffi::c_void, f64, u32, u32, f64) -> bool>,",
            "bool (*set_stroke_style)(void *context, double width, uint32_t caps, uint32_t joints, double miter_limit);",
        ),
    ] {
        assert_line(&wrappers, rust_member);
        assert_line(&header, c_member);
    }

    for representative in [
        "        self.failed = !unsafe { callback(self.context) };",
        "        self.failed = !unsafe { callback(self.context, width, caps as u32, joints as u32, miter_limit) };",
    ] {
        assert_line(&wrappers, representative);
    }

    let wrapper = r#"pub unsafe extern "C" fn flight_default_shape_bounds_flush(context_ptr: *mut std::ffi::c_void, context_vtable: *const FfiShapeBoundsContextVTable) -> bool {
    let Some(mut ffi_context) = (unsafe { FfiShapeBoundsContext::new(context_ptr, context_vtable) }) else { return false; };
    let call_succeeded = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        flight_sdk::default_shape_bounds_flush(&mut ffi_context);
    })).is_ok();
    return call_succeeded && !ffi_context.failed;
}"#;
    assert!(
        wrappers.contains(wrapper),
        "missing generated wrapper:\n{wrapper}"
    );

    assert_line(
        &header,
        "bool flight_default_shape_bounds_flush(void * arg0, const FlightShapeBoundsContextVTable * arg1);",
    );
    assert_line(
        &shim,
        "HL_PRIM bool HL_NAME(flight_default_shape_bounds_flush)(vbyte * arg0, vbyte * arg1) { return (bool)flight_default_shape_bounds_flush((void *)arg0, (const FlightShapeBoundsContextVTable *)arg1); }",
    );
    assert_line(
        &shim,
        "DEFINE_PRIM(_BOOL, flight_default_shape_bounds_flush, _BYTES _BYTES);",
    );

    assert!(!stats.contains("ShapeBoundsContext)"));
}

// A provider future returns through trailing `complete_fn` / `complete_ctx` parameters. C sees the
// callback's real function-pointer type; HashLink carries it as bytes and casts at the call.
#[test]
fn provider_future_returns_lower_to_typed_completion_callbacks() {
    let (header, shim) = generated();
    assert_line(
        &header,
        "void flight_file_exists(const void * arg0, const char * arg1, void (*arg2)(void *, bool, char *), void * arg3);",
    );
    assert_line(
        &shim,
        "HL_PRIM void HL_NAME(flight_file_exists)(vbyte * arg0, vbyte * arg1, vbyte * arg2, vbyte * arg3) { flight_file_exists((const void *)arg0, (const char *)arg1, (void (*)(void *, bool, char *))arg2, (void *)arg3); }",
    );
    assert_line(
        &shim,
        "DEFINE_PRIM(_VOID, flight_file_exists, _BYTES _BYTES _BYTES _BYTES);",
    );
}

// An `Arc<T>` return hands C an owned clone. Data values use T's carrier, while opaque extension
// entries retain the Arc itself and receive an exact paired free.
#[test]
fn shared_arc_returns_lower_to_owned_inner_carriers() {
    let wrappers = generated_wrappers();
    let stats = generated_stats();
    let (header, shim) = generated();

    for (name, handle) in [
        ("get_bitmap_font_metrics", "font"),
        ("get_glyph_atlas_metrics", "atlas"),
    ] {
        assert!(
            wrappers.contains(&format!("-> *mut flight_sdk::GlyphMetrics {{\n    if {handle}.is_null() {{ return std::ptr::null_mut(); }}\n    return Box::into_raw(Box::new((*flight_sdk::{name}(")),
            "{name} must return an owned GlyphMetrics clone"
        );
        assert_line(&header, &format!("void * flight_{name}(void * arg0);"));
        assert_line(
            &shim,
            &format!("DEFINE_PRIM(_BYTES, flight_{name}, _BYTES);"),
        );
    }
    assert_line(
        &wrappers,
        "    let vec = (*flight_sdk::get_timeline_labels(unsafe { &*(timeline as *const flight_sdk::Ref<flight_sdk::Timeline>) })).clone();",
    );
    for line in [
        "void * flight_get_timeline_labels(void * arg0);",
        "size_t flight_get_timeline_labels_result_len(void * arg0);",
        "void * flight_get_timeline_labels_result_get(void * arg0, size_t arg1);",
        "void flight_get_timeline_labels_result_free(void * arg0);",
    ] {
        assert_line(&header, line);
    }

    // The format kind is a `Kind` alias and crosses as C text.
    for line in [
        "/* Caller owns the return value; call flight_free_spritesheet_format_entry_arc when done. */",
        "void * flight_get_spritesheet_format(void * arg0, const char * arg1);",
        "void flight_free_spritesheet_format_entry_arc(void * arg0);",
        "/* Caller owns the return value; call flight_free_texture_atlas_format_entry_arc when done. */",
        "void * flight_get_texture_atlas_format(void * arg0, const char * arg1);",
        "void flight_free_texture_atlas_format_entry_arc(void * arg0);",
    ] {
        assert_line(&header, line);
    }
    for skip in ["no_ts_public_export(get_rive_core_object_handler)"] {
        assert!(stats.contains(skip), "{skip} must stay skipped");
    }
    assert!(!stats.contains("safety_policy_skip(enable_scene3d_resource_failure_guards)"));
}

// Slice carriers borrow every element for one call: scalar lists as (lists, lengths, count), struct
// and fixed-array elements as pointer arrays, and string pairs as parallel C string arrays. Nested
// list and fixed-array returns are owned and have their own frees.
#[test]
fn slice_and_fixed_array_carriers_have_exact_c_and_hashlink_shapes() {
    let (header, shim) = generated();
    for line in [
        "void * flight_create_clip_region_from_contours(const void * const * arg0, const size_t * arg1, size_t arg2, uint32_t arg3);",
        "void * flight_explain_clip_region_contours(const void * const * arg0, const size_t * arg1, size_t arg2);",
        "void flight_set_clip_region_to_contours(void * arg0, const void * const * arg1, const size_t * arg2, size_t arg3, uint32_t arg4);",
        "void flight_resolve_path_regions(void * arg0, void * arg1, const void * const * arg2, const size_t * arg3, size_t arg4, uint32_t arg5);",
        "void flight_write_path_boolean_contours(void * arg0, const void * const * arg1, const size_t * arg2, size_t arg3);",
        "void * flight_merge_requirement_sets(const void * const * arg0, size_t arg1);",
        "void flight_destroy_power_keep_awake(const void * const * arg0, size_t arg1, void * arg2);",
        "void * flight_fuse_color_matrices(const void * const * arg0, size_t arg1);",
        "void flight_free_f32_array_20(void * arg0);",
        "void * flight_set_storage_items(void * arg0, const char * const * arg1, const char * const * arg2, size_t arg3, void * arg4);",
        "void flight_split_bitmap_channels(void * arg0, void * * arg1);",
        "void * flight_flatten_path(void * arg0, double arg1);",
        "size_t flight_flatten_path_result_len(void * arg0);",
        "void * flight_flatten_path_result_get(void * arg0, size_t arg1);",
        "size_t flight_flatten_path_result_get_len(void * arg0, size_t arg1);",
        "void flight_flatten_path_result_free(void * arg0);",
    ] {
        assert_line(&header, line);
    }
    for line in [
        "DEFINE_PRIM(_BYTES, flight_create_clip_region_from_contours, _BYTES _BYTES _I32 _I32);",
        "DEFINE_PRIM(_BYTES, flight_set_storage_items, _BYTES _BYTES _BYTES _I32 _BYTES);",
        "DEFINE_PRIM(_VOID, flight_split_bitmap_channels, _BYTES _BYTES);",
        "DEFINE_PRIM(_VOID, flight_free_f32_array_20, _BYTES);",
    ] {
        assert_line(&shim, line);
    }

    let stats = generated_stats();
    assert!(header.contains(" flight_migrate_storage("));
    assert!(!stats.contains("extension_policy_skip(migrate_storage)"));
    assert!(!stats.contains("unmapped_param(&[Option<Node2DRef>])"));
}

// Outcome wrappers keep their generic reason types: an accessibility outcome is a success flag
// plus a typed reason out-parameter, and a MIDI port outcome is a boxed result with its own helpers.
#[test]
fn outcome_wrappers_lower_to_flags_and_result_handles() {
    let wrappers = generated_wrappers();
    let (header, shim) = generated();
    for name in [
        "announce_accessibility",
        "clear_accessibility_tree",
        "remove_accessibility_node",
        "set_accessibility_focus",
        "set_accessibility_node",
    ] {
        let prototype = header
            .lines()
            .find(|line| line.starts_with(&format!("bool flight_{name}(")))
            .unwrap_or_else(|| panic!("missing flight_{name}"));
        let last = prototype.rsplit(", ").next().unwrap();
        assert!(
            last.starts_with("uint32_t * arg"),
            "{prototype} must end with the reason out-parameter"
        );
        assert!(
            shim.lines().any(|line| line
                .starts_with(&format!("DEFINE_PRIM(_BOOL, flight_{name}, "))
                && line.ends_with(" _REF(_I32));")),
            "flight_{name} must register a typed reason reference"
        );
    }
    assert_line(
        &wrappers,
        "            if !out_0.is_null() { unsafe { *out_0 = blocked.reason as u32; } }",
    );

    for direction in ["input", "output"] {
        let name = format!("flight_get_midi_access_{direction}_ports");
        for line in [
            format!("void * {name}(void * arg0);"),
            format!("int32_t {name}_result_reason(void * arg0);"),
            format!("bool {name}_result_has_ports(void * arg0);"),
            format!("size_t {name}_result_len(void * arg0);"),
            format!("void * {name}_result_get(void * arg0, size_t arg1);"),
            format!("void {name}_result_free(void * arg0);"),
            format!("void flight_free_midi_{direction}_port_ref(void * arg0);"),
        ] {
            assert_line(&header, &line);
        }
        assert_line(
            &shim,
            &format!("DEFINE_PRIM(_VOID, flight_free_midi_{direction}_port_ref, _BYTES);"),
        );
    }
    // `_result_get` hands out an owned clone, never a pointer into the outcome.
    assert_line(
        &wrappers,
        "        Some(port) => Box::into_raw(Box::new(port.clone())) as *mut std::ffi::c_void,",
    );
}

// `Ref<Box<[T]>>` buffers cross as typed array Ref handles that share the SDK's buffer, with one
// create/length/read/write/free family per typed array, and are accepted back as cloned handles.
#[test]
fn typed_array_refs_share_buffers_through_handle_families() {
    let (header, shim) = generated();
    // The read-only input element crosses as its exact C scalar; the read target stays a buffer.
    for (slug, element) in [("float32_array", "float"), ("uint8_array", "uint8_t")] {
        for line in [
            format!("void * flight_create_{slug}_ref(const {element} * arg0, size_t arg1);"),
            format!("void flight_free_{slug}_ref(void * arg0);"),
            format!("size_t flight_get_{slug}_ref_length(void * arg0);"),
            format!(
                "size_t flight_read_{slug}_ref(void * arg0, size_t arg1, void * arg2, size_t arg3);"
            ),
            format!(
                "size_t flight_write_{slug}_ref(void * arg0, size_t arg1, const {element} * arg2, size_t arg3);"
            ),
        ] {
            assert_line(&header, &line);
        }
    }
    for line in [
        "void * flight_get_audio_resource_channel_data(void * arg0, int32_t arg1);",
        "void * flight_create_audio_resource_from_samples(const void * const * arg0, size_t arg1, float arg2);",
        "void * flight_create_embedded_audio_resource_reference(void * arg0 /* cloned; caller retains its handle */);",
        "void * flight_create_embedded_image_resource_reference(void * arg0 /* cloned; caller retains its handle */);",
    ] {
        assert_line(&header, line);
    }
    assert_line(
        &shim,
        "DEFINE_PRIM(_I32, flight_write_uint8_array_ref, _BYTES _I32 _BYTES _I32);",
    );
}

// The TypeScript root graph is the single admission boundary for every scanned Rust function.
// Neither a legacy Rust contract glob nor a newly discovered module re-export can bypass it.
#[test]
fn every_wrapper_requires_a_public_ts_export() {
    let (header, shim) = generated();
    let wrappers = generated_wrappers();
    for symbol in [
        "flight_get_array_buffer_storage",
        "flight_create_blob",
        "flight_initialize_geolocation_position",
        "flight_svg_attribute",
        "flight_svg_first_number",
        "flight_svg_local_name",
        "flight_svg_number_attribute",
        "flight_svg_optional_number_attribute",
        "flight_visit_svg_elements",
    ] {
        assert!(
            !header.contains(&format!(" {symbol}(")),
            "{symbol} must stay out of the C header"
        );
        assert!(
            !shim.contains(&format!("({symbol})")),
            "{symbol} must stay out of the HashLink shim"
        );
        assert!(
            !wrappers.contains(&format!("fn {symbol}(")),
            "{symbol} must stay unwrapped"
        );
    }
    let stats = generated_stats();
    assert!(!stats.contains("prefix_skip(initialize_)"));
    for skip in [
        "no_ts_public_export(get_array_buffer_storage)",
        "no_ts_public_export(create_blob)",
        "no_ts_public_export(initialize_geolocation_position)",
        "no_ts_public_export(svg_attribute)",
        "no_ts_public_export(svg_first_number)",
        "no_ts_public_export(svg_local_name)",
        "no_ts_public_export(svg_number_attribute)",
        "no_ts_public_export(svg_optional_number_attribute)",
        "no_ts_public_export(visit_svg_elements)",
    ] {
        assert!(stats.contains(skip), "{skip} must stay skipped");
    }
    // A named TS re-export and a star-chain TS re-export both remain admitted.
    for line in [
        "void * flight_create_byte_reader(const uint8_t * arg0, size_t arg1, int64_t arg2);",
        "bool flight_collect_svg_counts(void * arg0, const char * arg1);",
    ] {
        assert_line(&header, line);
    }

    // Avoid brittle global pins while keeping source decisions and emitted wrappers in distinct
    // units. Monomorphization may increase only the wrapper side of the second identity.
    let mut lines = stats.lines();
    let source = numeric_fields(lines.next().unwrap(), "FFI source decisions:");
    let wrappers = numeric_fields(lines.next().unwrap(), "FFI emitted wrappers:");
    let census = numeric_fields(lines.next().unwrap(), "FFI public census:");
    let [total, generated_sources, skipped] = source.as_slice() else {
        panic!("source headline must contain total, generated, and skipped counts")
    };
    let [generated_wrappers, wrapper_sources, monomorphized_extras] = wrappers.as_slice() else {
        panic!("wrapper headline must contain total, source, and monomorphized counts")
    };
    let [public, non_public] = census.as_slice() else {
        panic!("public census must contain public and non-public counts")
    };
    assert_eq!(*total, generated_sources + skipped);
    assert_eq!(*generated_wrappers, wrapper_sources + monomorphized_extras);
    assert_eq!(generated_sources, wrapper_sources);
    assert_eq!(public + non_public, *total);
    // Every non-public source is a no-export or internal-contract skip, except the explicit-state
    // seam constructors, which generate so public functions that borrow their state are callable.
    assert_eq!(
        stats.matches("no_ts_public_export(").count()
            + stats.matches("sdk_internal_contract_export(").count()
            + stats.matches("  state seam: ").count(),
        *non_public
    );
}

#[test]
fn sdk_font_contract_promotions_have_explicit_decisions() {
    let (header, shim) = generated();
    let wrappers = generated_wrappers();
    let stats = generated_stats();

    assert_line(
        &header,
        "void flight_initialize_font_resource(void * arg0);",
    );
    assert_line(
        &shim,
        "DEFINE_PRIM(_VOID, flight_initialize_font_resource, _BYTES);",
    );
    assert!(wrappers.contains(
        "pub unsafe extern \"C\" fn flight_initialize_font_resource(out: *mut flight_sdk::FontResource)"
    ));
    assert!(wrappers.contains("flight_sdk::font::contract::initialize_font_resource"));
    assert!(
        stats.contains("SDK contract decision: initialize_font_resource generated: 1 wrapper(s)")
    );

    let glyph_initializer = "flight_initialize_glyph_rasterizer_backend_from_glyph_outline_source";
    assert!(header.contains(&format!(" {glyph_initializer}(")));
    assert!(shim.contains(&format!("({glyph_initializer})")));
    assert!(wrappers.contains(&format!("fn {glyph_initializer}(")));
    assert!(stats.contains(
        "SDK contract decision: initialize_glyph_rasterizer_backend_from_glyph_outline_source generated: 1 wrapper(s)"
    ));

    for (name, parameter_count) in [
        ("_load_font_face_from_bytes", 5),
        ("_load_font_face_from_url", 5),
        ("_load_font_face_from_urls", 6),
        ("_load_font_faces_from_name", 4),
    ] {
        let symbol = format!("flight_{name}");
        if !cfg!(feature = "native") {
            assert!(!header.contains(&format!(" {symbol}(")));
            assert!(!shim.contains(&format!("({symbol})")));
            assert!(!wrappers.contains(&format!("fn {symbol}(")));
            assert!(stats.contains(&format!("sdk_internal_contract_export({name})")));
            continue;
        }
        assert!(header.contains(&format!("void {symbol}(")));
        assert!(shim.contains(&format!("({symbol})")));
        assert!(wrappers.contains(&format!("fn {symbol}(")));
        assert!(stats.contains(&format!(
            "SDK contract decision: {name} generated: 1 wrapper(s)"
        )));
        let definition = shim
            .lines()
            .find(|line| line.contains(&format!("HL_NAME({symbol})")))
            .unwrap();
        assert!(definition.contains(&format!("arg{}", parameter_count - 1)));
        assert!(!definition.contains(&format!("arg{parameter_count}")));
    }
}

#[test]
fn behavior_extensions_and_unowned_log_carriers_are_policy_skips() {
    let (header, shim) = generated();
    let wrappers = generated_wrappers();
    let ownership_gaps = ["send_ipc_message"];
    for name in ownership_gaps {
        let symbol = format!("flight_{name}");
        assert!(!header.contains(&format!(" {symbol}(")));
        assert!(!shim.contains(&format!("({symbol})")));
        assert!(!wrappers.contains(&format!("fn {symbol}(")));
        assert!(generated_stats().contains(&format!("ownership_policy_skip({name})")));
    }
    let native_surface = "flight_create_canvas_surface_from_native_handle";
    assert!(header.contains(&format!(" {native_surface}(")));
    assert!(shim.contains(&format!("({native_surface})")));
    assert!(wrappers.contains(&format!("fn {native_surface}(")));
    assert!(
        !generated_stats()
            .contains("ownership_policy_skip(create_canvas_surface_from_native_handle)")
    );
    for name in [
        "register_dragon_bones_section_handlers",
        "register_dragon_bones_timeline_handlers",
        "register_spine_binary_section_handlers",
        "register_spine_binary_timeline_handlers",
        "register_spine_json_section_handlers",
        "register_spine_json_timeline_handlers",
    ] {
        assert!(wrappers.contains(&format!("fn flight_{name}(")));
    }
}

// WGPU runner, resolver and velocity-writer values are distinct opaque C types, so strict C refuses
// one where another is expected; the Rust carrier stays a pointer to the alias.
#[test]
fn wgpu_function_values_cross_as_typed_c_handles() {
    let (header, _) = generated();
    for name in [
        "FlightWgpuEffectResolver",
        "FlightWgpuEffectRunner",
        "FlightWgpuVelocityWriter",
    ] {
        assert!(header.contains(&format!("typedef struct {name} {name};")));
    }
    for line in [
        "void flight_register_wgpu_effect(void * arg0, const char * arg1, const FlightWgpuEffectRunner * arg2, const FlightWgpuEffectResolver * arg3);",
        "void flight_register_wgpu_velocity_writer(void * arg0, const char * arg1, const FlightWgpuVelocityWriter * arg2);",
        "FlightWgpuEffectRunner * flight_wgpu_blur_effect_runner(void);",
        "void flight_free_wgpu_effect_runner(FlightWgpuEffectRunner * arg0);",
        "FlightWgpuVelocityWriter * flight_wgpu_node2d_velocity_writer(void);",
        "void flight_free_wgpu_velocity_writer(FlightWgpuVelocityWriter * arg0);",
        "FlightWgpuShapeRasterizer * flight_get_wgpu_shape_rasterizer(void * arg0);",
        "void flight_register_wgpu_shape_rasterizer(void * arg0, const FlightWgpuShapeRasterizer * arg1 /* cloned; caller retains its handle */);",
        "void flight_free_wgpu_shape_rasterizer(FlightWgpuShapeRasterizer * arg0);",
    ] {
        assert!(header.contains(line), "header lacks `{line}`");
    }
    // NULL removes the registered rasterizer; a handle is cloned, so the caller still frees its own.
    let wrappers = generated_wrappers();
    assert!(wrappers.contains(
        "flight_sdk::register_wgpu_shape_rasterizer(unsafe { &mut *state }, if rasterizer.is_null() { None } else { Some(unsafe { (*rasterizer).clone() }) });"
    ));
}

#[test]
fn dragon_bones_readers_cross_as_typed_c_and_hashlink_handles() {
    let (header, shim) = generated();
    for (carrier, family, readers) in [
        (
            "FlightDragonBonesSectionHandler",
            "section",
            ["animations", "bones", "ik_constraints", "skins", "slots"],
        ),
        (
            "FlightDragonBonesTimelineHandler",
            "timeline",
            ["bone", "deform", "ik", "slot", "z_order"],
        ),
    ] {
        assert!(header.contains(&format!("typedef struct {carrier} {carrier};")));
        assert!(header.contains(&format!(
            "void flight_register_dragon_bones_{family}_handler(void * arg0, const char * arg1, const {carrier} * arg2 /* cloned; caller retains its handle */);"
        )));
        assert!(header.contains(&format!(
            "void flight_free_dragon_bones_{family}_handler({carrier} * arg0);"
        )));
        for reader in readers {
            let symbol = format!("flight_get_dragon_bones_{reader}_{family}_reader");
            assert!(
                header.contains(&format!("{carrier} * {symbol}(void);")),
                "header lacks typed reader {symbol}"
            );
            assert!(
                shim.contains(&format!("({symbol})")),
                "HashLink shim lacks {symbol}"
            );
        }
        assert!(header.contains(&format!(
            "{carrier} * flight_get_dragon_bones_{family}_handler_entry_handle(void * arg0);"
        )));
        assert!(shim.contains(&format!("_ABSTRACT({carrier})")));
    }
}

#[test]
fn layout_resolvers_cross_as_typed_c_and_hashlink_handles() {
    let (header, shim) = generated();
    assert!(header.contains("typedef struct FlightLayoutResolver FlightLayoutResolver;"));
    assert!(header.contains(
        "void flight_register_layout_resolver(void * arg0, const char * arg1, const FlightLayoutResolver * arg2);"
    ));
    assert!(header.contains("void flight_free_layout_resolver(FlightLayoutResolver * arg0);"));
    for kind in ["anchor", "flex", "grid"] {
        let symbol = format!("flight_get_{kind}_layout_resolver");
        assert!(
            header.contains(&format!("FlightLayoutResolver * {symbol}(void);")),
            "header lacks typed resolver {symbol}"
        );
        assert!(
            shim.contains(&format!("({symbol})")),
            "HashLink shim lacks {symbol}"
        );
    }
    assert!(shim.contains("_ABSTRACT(FlightLayoutResolver)"));
    assert!(generated_wrappers().contains(
        "flight_sdk::register_layout_resolver(unsafe { &mut *state }, ffi_text_kind, if resolver.is_null() { None } else { Some(unsafe { *resolver }) });"
    ));
}

#[test]
fn spine_json_readers_cross_as_typed_c_and_hashlink_handles() {
    let (header, shim) = generated();
    for (carrier, family, readers) in [
        (
            "FlightSpineJsonSectionHandler",
            "section",
            [
                "animations",
                "bones",
                "events",
                "ik_constraints",
                "path_constraints",
                "skins",
                "slots",
                "transform_constraints",
            ],
        ),
        (
            "FlightSpineJsonTimelineHandler",
            "timeline",
            [
                "bone",
                "deform",
                "draw_order",
                "event",
                "ik",
                "path",
                "slot",
                "transform",
            ],
        ),
    ] {
        assert!(header.contains(&format!("typedef struct {carrier} {carrier};")));
        assert!(header.contains(&format!(
            "void flight_register_spine_json_{family}_handler(void * arg0, const char * arg1, const {carrier} * arg2 /* cloned; caller retains its handle */);"
        )));
        assert!(header.contains(&format!(
            "void flight_free_spine_json_{family}_handler({carrier} * arg0);"
        )));
        for reader in readers {
            let symbol = format!("flight_get_spine_json_{reader}_{family}_reader");
            assert!(
                header.contains(&format!("{carrier} * {symbol}(void);")),
                "header lacks typed reader {symbol}"
            );
            assert!(
                shim.contains(&format!("({symbol})")),
                "HashLink shim lacks {symbol}"
            );
        }
        assert!(shim.contains(&format!("_ABSTRACT({carrier})")));
    }
}

#[test]
fn gui_controller_specialization_has_distinct_c_and_hashlink_handles() {
    let (header, shim) = generated();
    for handle in [
        "FlightGuiController",
        "FlightGuiControllerRuntime",
        "FlightGuiUnitSignal",
    ] {
        assert!(header.contains(&format!("typedef struct {handle} {handle};")));
        assert!(shim.contains(&format!("_ABSTRACT({handle})")));
    }
    assert!(header.contains(
        "FlightGuiController * flight_create_gui_controller(const FlightGuiControllerRuntime * arg0);"
    ));
    assert!(header.contains(
        "void flight_configure_gui_hit_area(const FlightGuiControllerRuntime * arg0, const FlightNode * arg1, const FlightNode * arg2);"
    ));
    assert!(header.contains(
        "void flight_set_gui_position(const FlightGuiControllerRuntime * arg0, const FlightNode * arg1, uint32_t arg2, double arg3);"
    ));
    for symbol in [
        "flight_connect_gui_signal",
        "flight_connect_gui_focus_interaction",
        "flight_connect_gui_keyboard_interaction",
        "flight_connect_gui_pointer_interaction",
    ] {
        assert!(header.contains(&format!("bool {symbol}(")));
        assert!(shim.contains(&format!("({symbol})")));
    }
}

#[test]
fn tween_specializations_have_typed_c_and_hashlink_handles() {
    let (header, shim) = generated();
    for handle in [
        "FlightColorTween",
        "FlightNode2DTween",
        "FlightNode2DTweenList",
        "FlightTweenColor",
    ] {
        assert!(header.contains(&format!("typedef struct {handle} {handle};")));
        assert!(shim.contains(&format!("_ABSTRACT({handle})")));
    }
    assert!(header.contains(
        "FlightNode2DTween * flight_get_node_2d_tween_list_at(const FlightNode2DTweenList * arg0, size_t arg1);"
    ));
    assert!(header.contains(
        "FlightNode2DTween * flight_create_node_2d_tween(void * arg0, const FlightNode * arg1, double arg2, const char * const * arg3, const double * arg4, size_t arg5, void * arg6);"
    ));
    assert!(header.contains(
        "bool flight_apply_node_2d_tween(void * arg0, const FlightNode * arg1, const char * const * arg2, const double * arg3, size_t arg4);"
    ));
    assert!(header.contains(
        "FlightColorTween * flight_create_color_tween(void * arg0, const FlightTweenColor * arg1, double arg2, uint32_t arg3, void * arg4);"
    ));
}

#[test]
fn node_entity_bindings_share_one_typed_c_and_hashlink_handle() {
    let (header, shim) = generated();
    assert!(header.contains("typedef struct FlightEntityBinding FlightEntityBinding;"));
    assert!(header.contains(
        "bool flight_attach_entity_binding(const FlightNode * arg0, const FlightEntityBinding * arg1);"
    ));
    assert!(
        header
            .contains("FlightEntityBinding * flight_get_entity_binding(const FlightNode * arg0);")
    );
    assert!(shim.contains("_ABSTRACT(FlightEntityBinding)"));
}

#[test]
fn skeleton_json_specializations_cross_with_the_ffi_json_and_frame_handles() {
    let (header, shim) = generated();
    assert!(header.contains("typedef struct FlightDragonBonesFrames FlightDragonBonesFrames;"));
    assert!(shim.contains("_ABSTRACT(FlightDragonBonesFrames)"));
    for symbol in [
        "flight_dragon_bones_frames",
        "flight_number_or",
        "flight_parse_dragon_bones_bone_transform",
        "flight_parse_spine_color",
        "flight_parse_spine_draw_order_timeline",
        "flight_skip_crumb_dragon_bones_group",
        "flight_skip_crumb_spine_timeline_group",
    ] {
        assert!(header.contains(&format!(" {symbol}(")));
        assert!(shim.contains(&format!("({symbol})")));
    }
}

#[test]
fn json_registry_specializations_have_distinct_typed_c_handles() {
    let (header, shim) = generated();
    for handle in ["FlightJsonKindMap", "FlightJsonOrdinalTable"] {
        assert!(header.contains(&format!("typedef struct {handle} {handle};")));
        assert!(shim.contains(&format!("_ABSTRACT({handle})")));
    }
    assert!(header.contains(
        "void * flight_get_json_ordinal_table_entry(const FlightJsonOrdinalTable * arg0, size_t arg1);"
    ));
    assert!(header.contains("FlightJsonKindMap * flight_with_json_kind_map_entry("));
}

// Default shape-bounds handler values compose ShapeBoundsCommand registrations. C holds each one as
// an owned ShapeBoundsCommandHandler and sets it on a command; it never calls one, since the
// argument cursor a handler reads is private to flight-shape.
#[test]
fn shape_bounds_handler_values_cross_as_owned_handler_values() {
    let (header, shim) = generated();
    let wrappers = generated_wrappers();
    let handlers = [
        "default_shape_bounds_cubic_curve_to",
        "default_shape_bounds_draw_circle",
        "default_shape_bounds_draw_ellipse",
        "default_shape_bounds_draw_path",
        "default_shape_bounds_draw_rectangle",
        "default_shape_bounds_draw_rounded_rectangle",
        "default_shape_bounds_expand_point_pairs",
        "default_shape_bounds_line_style",
        "default_shape_bounds_line_to",
        "default_shape_bounds_move_to",
        "default_shape_bounds_quadratic_curve_to",
    ];
    for name in handlers {
        let symbol = format!("flight_{name}");
        assert!(header.contains(&format!("void * {symbol}(void);")));
        assert!(shim.contains(&format!("({symbol})")));
        assert!(wrappers.contains(&format!(
            "pub extern \"C\" fn {symbol}() -> *mut flight_sdk::shape::contract::ShapeBoundsCommandHandler {{\n    let value: flight_sdk::shape::contract::ShapeBoundsCommandHandler = std::sync::Arc::new(flight_sdk::{name});"
        )));
    }
    assert!(wrappers.contains("fn flight_set_shape_bounds_command_fill_bounds(ptr: *mut flight_sdk::ShapeBoundsCommand, present: *const flight_sdk::shape::contract::ShapeBoundsCommandHandler)"));
    assert!(!wrappers.contains("ShapeCommandArgumentCursor"));
}

#[test]
fn owned_string_arrays_have_strict_c_and_hashlink_shapes() {
    let (header, shim) = generated();
    assert_line(
        &header,
        "void flight_set_log_redaction_paths(void * arg0, const char * const * arg1, size_t arg2);",
    );
    assert_line(
        &shim,
        "HL_PRIM void HL_NAME(flight_set_log_redaction_paths)(vbyte * arg0, vbyte * arg1, int arg2) { flight_set_log_redaction_paths((void *)arg0, (const char * const *)arg1, (size_t)arg2); }",
    );
    assert_line(
        &shim,
        "DEFINE_PRIM(_VOID, flight_set_log_redaction_paths, _BYTES _BYTES _I32);",
    );
    let wrappers = generated_wrappers();
    assert!(wrappers.contains("paths_ptr: *const *const std::ffi::c_char"));
    assert!(!wrappers.contains("paths_ptr: *const String"));
}

// Maps cross only with typed semantics: an XML attribute record is a boxed result read by index or
// key, and a String -> usize map parameter is a registered caller-owned count map.
#[test]
fn string_maps_lower_to_typed_records_and_count_maps() {
    let (header, shim) = generated();
    for line in [
        "void * flight_parse_xml_attributes(const char * arg0);",
        "size_t flight_parse_xml_attributes_result_len(void * arg0);",
        "char * flight_parse_xml_attributes_result_get(void * arg0, const char * arg1);",
        "char * flight_parse_xml_attributes_result_get_key(void * arg0, size_t arg1);",
        "char * flight_parse_xml_attributes_result_get_value(void * arg0, size_t arg1);",
        "void flight_parse_xml_attributes_result_free(void * arg0);",
        "bool flight_collect_lottie_counts(void * arg0, const char * arg1);",
        "bool flight_collect_svg_counts(void * arg0, const char * arg1);",
        "void * flight_create_string_count_map(void);",
        "void flight_destroy_string_count_map(void * arg0);",
        "void flight_clear_string_count_map(void * arg0);",
        "size_t flight_get_string_count_map_length(void * arg0);",
        "char * flight_get_string_count_map_key(void * arg0, size_t arg1);",
        "int64_t flight_get_string_count_map_value(void * arg0, const char * arg1);",
    ] {
        assert_line(&header, line);
    }
    assert_line(
        &shim,
        "DEFINE_PRIM(_I64, flight_get_string_count_map_value, _BYTES _BYTES);",
    );
    assert_line(
        &generated_wrappers(),
        "    let Some(values_out) = (unsafe { ffi_string_count_map_values(out) }) else { return Default::default(); };",
    );

    let stats = generated_stats();
    let skip = "no_ts_public_export(parse_style_declarations)";
    assert!(stats.contains(skip), "{skip} must stay skipped");
}

// `set_storage_items` returns a boxed StorageSetItemsResult with typed reads and its own free; the
// failing key is an owned string.
#[test]
fn storage_set_items_result_has_typed_reads_and_a_free() {
    let (header, shim) = generated();
    for line in [
        "void * flight_set_storage_items(void * arg0, const char * const * arg1, const char * const * arg2, size_t arg3, void * arg4);",
        "bool flight_is_storage_set_items_result_ok(void * arg0);",
        "size_t flight_get_storage_set_items_result_completed(void * arg0);",
        "char * flight_get_storage_set_items_result_failed_key(void * arg0);",
        "int32_t flight_get_storage_set_items_result_reason(void * arg0);",
        "void flight_free_storage_set_items_result(void * arg0);",
    ] {
        assert_line(&header, line);
    }
    for line in [
        "DEFINE_PRIM(_BOOL, flight_is_storage_set_items_result_ok, _BYTES);",
        "DEFINE_PRIM(_BYTES, flight_get_storage_set_items_result_failed_key, _BYTES);",
        "DEFINE_PRIM(_I32, flight_get_storage_set_items_result_reason, _BYTES);",
        "DEFINE_PRIM(_VOID, flight_free_storage_set_items_result, _BYTES);",
    ] {
        assert_line(&shim, line);
    }
}

// Exact mutable collectors cross as registered caller-owned handles; Ref values come back as owned
// clones released by the Ref's own free.
#[test]
fn registered_collectors_return_owned_ref_clones() {
    let (header, shim) = generated();
    for line in [
        "void flight_get_bitmap_font_pages(void * arg0, void * arg1);",
        "void * flight_create_optional_texture_atlas_list(void);",
        "void flight_destroy_optional_texture_atlas_list(void * arg0);",
        "void flight_clear_optional_texture_atlas_list(void * arg0);",
        "size_t flight_get_optional_texture_atlas_list_length(void * arg0);",
        "void * flight_get_optional_texture_atlas_list_item(void * arg0, size_t arg1);",
        "void flight_free_texture_atlas_ref(void * arg0);",
        "void flight_build_texture_atlas_region_index(void * arg0, void * arg1);",
        "void * flight_create_texture_atlas_region_map(void);",
        "void flight_destroy_texture_atlas_region_map(void * arg0);",
        "void flight_clear_texture_atlas_region_map(void * arg0);",
        "size_t flight_get_texture_atlas_region_map_length(void * arg0);",
        "char * flight_get_texture_atlas_region_map_key(void * arg0, size_t arg1);",
        "void * flight_get_texture_atlas_region_map_value(void * arg0, const char * arg1);",
        "void flight_free_texture_atlas_region_ref(void * arg0);",
        "bool flight_collect_rive_core_type_counts(void * arg0, const uint8_t * arg1, size_t arg2, void * arg3);",
        "void * flight_create_u64_count_map(void);",
        "void flight_destroy_u64_count_map(void * arg0);",
        "void flight_clear_u64_count_map(void * arg0);",
        "size_t flight_get_u64_count_map_length(void * arg0);",
        "bool flight_get_u64_count_map_key(void * arg0, size_t arg1, void * arg2);",
        "int64_t flight_get_u64_count_map_value(void * arg0, uint64_t arg1);",
    ] {
        assert_line(&header, line);
    }
    assert_line(
        &shim,
        "DEFINE_PRIM(_BYTES, flight_get_texture_atlas_region_map_value, _BYTES _BYTES);",
    );
}

// Approved returned closures cross as callable, independently freeable disposer handles. The one
// retained-clock disposer has an exact callback-shape approval; frame-rate returns a connection.
#[test]
fn returned_disposers_lower_to_callable_handles() {
    let (header, shim) = generated();
    for line in [
        "void * flight_reveal_scene3d_resources_on_resolve(void * arg0, void * arg1, void * arg2, void * arg3);",
        "void * flight_enable_scene3d_resource_failure_guards(void * arg0, void * arg1, double (*arg2)(void *), void * arg3, void (*arg4)(void *));",
        "void * flight_connect_signal_at_frame_rate(void * arg0, double arg1, void (*arg2)(void *, double), void * arg3, void (*arg4)(void *));",
        "bool flight_call_disposer(void * arg0);",
        "void flight_free_disposer(void * arg0);",
    ] {
        assert_line(&header, line);
    }
    assert_line(&shim, "DEFINE_PRIM(_BOOL, flight_call_disposer, _BYTES);");
    assert_line(
        &generated_wrappers(),
        "    return Box::into_raw(Box::new(FfiDisposer { dispose }));",
    );
    assert!(header.contains("flight_call_disposer on the returned handle"));
    assert_line(
        &shim,
        "DEFINE_PRIM(_BYTES, flight_connect_signal_at_frame_rate, _BYTES _F64 _BYTES _BYTES _BYTES);",
    );
    assert_line(
        &shim,
        "DEFINE_PRIM(_BYTES, flight_enable_scene3d_resource_failure_guards, _BYTES _BYTES _BYTES _BYTES _BYTES);",
    );
    // The disposer lowering is allowlisted by function name: exactly these wrappers return it.
    let disposer_names = [
        "flight_connect_focus_navigation",
        "flight_connect_input_to_interaction",
        "flight_enable_scene3d_resource_failure_guards",
        "flight_reveal_scene3d_resources_on_resolve",
        "flight_connect_unit_signal_debounced",
        "flight_connect_unit_signal_throttled",
        "flight_connect_f64_signal_debounced",
        "flight_connect_f64_signal_throttled",
        "flight_connect_connectivity_connection_type_signal_debounced",
        "flight_connect_connectivity_connection_type_signal_throttled",
        "flight_connect_bool_signal_debounced",
        "flight_connect_bool_signal_throttled",
        "flight_connect_i32_signal_debounced",
        "flight_connect_i32_signal_throttled",
        "flight_connect_f32_signal_debounced",
        "flight_connect_f32_signal_throttled",
        "flight_connect_app_memory_pressure_signal_debounced",
        "flight_connect_app_memory_pressure_signal_throttled",
        "flight_connect_app_lifecycle_state_signal_debounced",
        "flight_connect_app_lifecycle_state_signal_throttled",
        "flight_connect_power_thermal_state_signal_debounced",
        "flight_connect_power_thermal_state_signal_throttled",
        "flight_connect_usize_signal_debounced",
        "flight_connect_usize_signal_throttled",
        "flight_connect_screen_permission_state_signal_debounced",
        "flight_connect_screen_permission_state_signal_throttled",
        "flight_connect_u32_signal_debounced",
        "flight_connect_u32_signal_throttled",
    ];
    let wrappers = generated_wrappers();
    let disposer_wrappers: Vec<&str> = wrappers
        .lines()
        .filter(|line| line.starts_with("pub unsafe extern \"C\" fn flight_"))
        .filter(|line| line.ends_with("-> *mut FfiDisposer {"))
        .map(|line| line.split('(').next().unwrap())
        .collect();
    let expected_wrappers: Vec<String> = disposer_names
        .iter()
        .map(|name| format!("pub unsafe extern \"C\" fn {name}"))
        .collect();
    assert_eq!(disposer_wrappers, expected_wrappers);
    for name in disposer_names {
        assert!(
            header
                .lines()
                .any(|line| line.starts_with(&format!("void * {name}("))),
            "{name} must return an opaque callable disposer handle in C"
        );
        assert!(
            shim.contains(&format!("DEFINE_PRIM(_BYTES, {name},")),
            "{name} must return the same callable disposer handle in HashLink"
        );
    }
}

#[test]
fn native_contract_docs_stay_attached_to_native_symbols() {
    let (header, shim) = generated();
    let lent_carrier_contract = format!(
        "/* {} */",
        super::flight_ffi_host_seam_test::host_seam::LENT_CARRIER_CONTRACT,
    );
    for (comment, ownership, prototype, hl_prim) in [
        (
            "Connects callback_fn(callback_ctx, accumulated_ms) to a FrameTick signal at a reduced frame rate and returns an owned connection; NULL source or callback_fn returns NULL without calling release_fn. Teardown matches flight_connect_*_signal: release_fn(callback_ctx) runs exactly once, with no signal lock held, when flight_free_signal_connection or flight_disconnect_signal_connection disconnects it, the source is cleared, or the last handle to the source is dropped; the callback never runs after it. Callbacks run on the emitting thread, and the connection reports disconnected as soon as it is torn down, even while a callback already running on another thread finishes.",
            Some("Caller owns the return value; call flight_free_signal_connection when done."),
            "void * flight_connect_signal_at_frame_rate(void * arg0, double arg1, void (*arg2)(void *, double), void * arg3, void (*arg4)(void *));",
            "HL_PRIM vbyte * HL_NAME(flight_connect_signal_at_frame_rate)(vbyte * arg0, double arg1, vbyte * arg2, vbyte * arg3, vbyte * arg4) { return (vbyte *)flight_connect_signal_at_frame_rate((void *)arg0, (double)arg1, (void (*)(void *, double))arg2, (void *)arg3, (void (*)(void *))arg4); }",
        ),
        (
            "Handler and error contexts are retained until flight_clear_geolocation_watch(id); each nullable release callback then receives its context exactly once, when the host drops that callback, and the caller must keep a context alive until it is released.",
            None,
            "int32_t flight_watch_geolocation_position(void * arg0, void (*arg1)(void *, void *), void * arg2, void (*arg3)(void *), void * arg4, void (*arg5)(void *, uint32_t), void * arg6, void (*arg7)(void *));",
            "HL_PRIM int HL_NAME(flight_watch_geolocation_position)(vbyte * arg0, vbyte * arg1, vbyte * arg2, vbyte * arg3, vbyte * arg4, vbyte * arg5, vbyte * arg6, vbyte * arg7) { return (int)flight_watch_geolocation_position((void *)arg0, (void (*)(void *, void *))arg1, (void *)arg2, (void (*)(void *))arg3, (void *)arg4, (void (*)(void *, uint32_t))arg5, (void *)arg6, (void (*)(void *))arg7); }",
        ),
        (
            "data_kind tag: 0 means bytes; 1 means UTF-8 text; all other tags are invalid.",
            None,
            "void flight_write_file_atomic(const void * arg0, const char * arg1, uint32_t arg2, const uint8_t * arg3, size_t arg4, void * arg5, void (*arg6)(void *, bool, char *), void * arg7);",
            "HL_PRIM void HL_NAME(flight_write_file_atomic)(vbyte * arg0, vbyte * arg1, int arg2, vbyte * arg3, int arg4, vbyte * arg5, vbyte * arg6, vbyte * arg7) { flight_write_file_atomic((const void *)arg0, (const char *)arg1, (uint32_t)arg2, (const uint8_t *)arg3, (size_t)arg4, (void *)arg5, (void (*)(void *, bool, char *))arg6, (void *)arg7); }",
        ),
        (
            "Segment kind: 0 move, 1 line, 2 quadratic, 3 cubic, 4 close; unused coordinates are zero. The path is visited as it was when the call began. Callback and context are valid only until this function returns and must not be retained.",
            None,
            "bool flight_for_each_path_segment(void * arg0, bool (*arg1)(void *, uint32_t, double, double, double, double, double, double), void * arg2);",
            "HL_PRIM bool HL_NAME(flight_for_each_path_segment)(vbyte * arg0, vbyte * arg1, vbyte * arg2) { return (bool)flight_for_each_path_segment((void *)arg0, (bool (*)(void *, uint32_t, double, double, double, double, double, double))arg1, (void *)arg2); }",
        ),
        (
            "Callback and context are valid only until this function returns and must not be retained. The callback output buffer is valid only for the callback duration and must not be retained.",
            Some(
                "Caller owns the return value; call flight_build_particle_color_curve_result_free when done.",
            ),
            "void * flight_build_particle_color_curve(bool (*arg0)(void *, float, float *), void * arg1, int32_t arg2);",
            "HL_PRIM vbyte * HL_NAME(flight_build_particle_color_curve)(vbyte * arg0, vbyte * arg1, int arg2) { return (vbyte *)flight_build_particle_color_curve((bool (*)(void *, float, float *))arg0, (void *)arg1, (int32_t)arg2); }",
        ),
        (
            "Callback and context are valid only until this function returns and must not be retained. The borrowed diagnostic-list handle is valid only for the callback duration and must not be retained or destroyed.",
            None,
            "bool flight_collect_import_diagnostics(void * arg0, bool (*arg1)(void *, void *), void * arg2);",
            "HL_PRIM bool HL_NAME(flight_collect_import_diagnostics)(vbyte * arg0, vbyte * arg1, vbyte * arg2) { return (bool)flight_collect_import_diagnostics((void *)arg0, (bool (*)(void *, void *))arg1, (void *)arg2); }",
        ),
        (
            "Callback and context are valid only until this function returns and must not be retained. The borrowed requirement-list handle is valid only for the callback duration and must not be retained or destroyed.",
            Some("Caller owns the return value; call flight_free_requirement_set when done."),
            "void * flight_collect_scene2d_requirements(bool (*arg0)(void *, void *), void * arg1);",
            "HL_PRIM vbyte * HL_NAME(flight_collect_scene2d_requirements)(vbyte * arg0, vbyte * arg1) { return (vbyte *)flight_collect_scene2d_requirements((bool (*)(void *, void *))arg0, (void *)arg1); }",
        ),
    ] {
        let comment = format!("/* {comment} */");
        let ownership = ownership.map_or_else(String::new, |text| format!("/* {text} */\n"));
        let header_contract = format!("{comment}\n{ownership}{prototype}");
        let guarded_header_contract =
            format!("{comment}\n{lent_carrier_contract}\n{ownership}{prototype}");
        assert!(
            header.contains(&header_contract) || header.contains(&guarded_header_contract),
            "contract comment drifted from C prototype:\n{header_contract}"
        );
        let shim_contract = format!("{comment}\n{hl_prim}");
        let guarded_shim_contract = format!("{comment}\n{lent_carrier_contract}\n{hl_prim}");
        assert!(
            shim.contains(&shim_contract) || shim.contains(&guarded_shim_contract),
            "contract comment drifted from HashLink primitive:\n{shim_contract}"
        );
    }
}

// By-value ownership follows the Rust signature: a `Copy` value is copied, a Ref/Arc handle is
// cloned from the caller's borrowed handle, and any other value consumes an FFI-owned box. The C
// header notes each non-obvious transfer. A by-value type whose ownership cannot be proven (a
// generic container, or a type no generated function returns owned) is a skip, never a `ptr::read`.
#[test]
fn by_value_parameters_follow_rust_ownership() {
    let (header, shim) = generated();
    let wrappers = generated_wrappers();
    assert!(!wrappers.contains("std::ptr::read("));
    for line in [
        "void flight_release_vector2(void * arg0 /* ownership transferred; do not use or free after call */);",
        "void * flight_share_bitmap(void * arg0 /* ownership transferred; do not use or free after call */);",
        "void * flight_create_bitmap_region(void * arg0, int32_t arg1, int32_t arg2, int32_t arg3, int32_t arg4);",
        "void * flight_ease_invert(void * arg0 /* cloned; caller retains its handle */);",
        "void flight_register_particle_format(void * arg0, const char * arg1, void * arg2 /* cloned; caller retains its handle */);",
    ] {
        assert_line(&header, line);
    }
    // Notes never reach the HashLink shim's registrations.
    assert_line(&shim, "DEFINE_PRIM(_VOID, flight_release_vector2, _BYTES);");
    // A required owned handle is taken first and NULL is refused without panicking into C.
    assert_line(
        &wrappers,
        "    let ffi_owned_v = if v.is_null() { None } else { Some(*unsafe { Box::from_raw(v) }) };",
    );
    assert_line(
        &wrappers,
        "    let Some(ffi_owned_v) = ffi_owned_v else { return; };",
    );
    assert!(!wrappers.contains("must be an owned"));
    assert_line(&wrappers, "    flight_sdk::release_vector2(ffi_owned_v);");
    assert_line(
        &wrappers,
        "pub unsafe extern \"C\" fn flight_get_bitmap_pixel_channel(source: *const std::ffi::c_void, x: u32, y: u32, channel: u32) -> u8 {",
    );
    // Every consumed parameter carries a transfer note on its wrapper.
    let mut notes: Vec<&str> = Vec::new();
    let mut current_notes: Vec<&str> = Vec::new();
    let mut transfers = 0;
    for line in wrappers.lines() {
        if let Some(note) = line.strip_prefix("#[doc = \"ffi-param ") {
            notes.push(note);
        } else if line.starts_with("pub unsafe extern \"C\" fn flight_") {
            current_notes = std::mem::take(&mut notes);
        } else if let Some(rest) = line.split("*unsafe { Box::from_raw(").nth(1) {
            let parameter = rest
                .split(')')
                .next()
                .unwrap()
                .split(" as ")
                .next()
                .unwrap();
            if parameter.starts_with("__") {
                continue;
            }
            transfers += 1;
            assert!(
                current_notes
                    .iter()
                    .any(|note| note.starts_with(&format!("{parameter}: ownership transferred"))),
                "{parameter} is consumed without a transfer note"
            );
        }
    }
    assert!(transfers > 0);
    let stats = generated_stats();
    assert!(stats.contains("no_ts_public_export(create_tray_animation_state)"));
    for recovered in [
        "unmapped_param(ParticleFormatCodec)",
        "unmapped_param(TargetRef)",
    ] {
        assert!(!stats.contains(recovered), "{recovered} must be recovered");
    }
    assert!(header.contains(" flight_register_particle_format("));
    assert!(wrappers.contains("codec: *const flight_sdk::ParticleFormatCodec"));
    assert!(wrappers.contains("unsafe { (*codec).clone() }"));
    assert!(!header.contains(" flight_send_ipc_message("));
    assert!(stats.contains("ownership_policy_skip(send_ipc_message)"));
    assert!(header.contains(" flight_write_binary_file_chunks("));
}

// Public-function enums whose crate roots do not re-export them cross as exact `u32`
// discriminants named through the crate's contract module; `Option<enum>` keeps the -1 sentinel.
#[test]
fn contract_lane_enums_cross_as_u32_discriminants() {
    let (header, shim) = generated();
    let wrappers = generated_wrappers();
    for line in [
        "bool flight_append_morph_shape_begin_gradient_fill(const FlightNode * arg0, uint32_t arg1, void * arg2, void * arg3, int32_t arg4, int32_t arg5);",
        "bool flight_append_morph_shape_line_gradient_style(const FlightNode * arg0, uint32_t arg1, void * arg2, void * arg3, int32_t arg4, int32_t arg5);",
    ] {
        assert_line(&header, line);
    }
    assert_line(
        &shim,
        "DEFINE_PRIM(_BOOL, flight_append_morph_shape_begin_gradient_fill, _BYTES _I32 _BYTES _BYTES _I32 _I32);",
    );
    assert!(wrappers.contains(
        "ffi_enum_from_u32!(raw, [flight_sdk::shape::contract::SpreadMethod::Pad, flight_sdk::shape::contract::SpreadMethod::Reflect, flight_sdk::shape::contract::SpreadMethod::Repeat])"
    ));
    let stats = generated_stats();
    assert!(!stats.contains("SpreadMethod"));
    assert!(
        stats.contains("no_ts_public_export(get_spritesheet_parse_diagnostic_severity_string)")
    );
}

#[test]
fn byte_reader_inventory_is_complete_and_ts_gated() {
    let wrappers = generated_wrappers();
    let header = generated().0;
    for symbol in [
        "flight_create_byte_reader",
        "flight_has_byte_reader_bytes",
        "flight_read_byte_reader_u8",
        "flight_read_byte_reader_u16",
        "flight_read_byte_reader_u24",
        "flight_read_byte_reader_u24_big_endian",
        "flight_read_byte_reader_u32",
        "flight_read_byte_reader_u32_big_endian",
        "flight_read_byte_reader_u64",
        "flight_skip_byte_reader",
        "flight_create_spine_binary_reader",
        "flight_has_spine_binary_bytes",
        "flight_is_spine_binary_reader_overrun",
        "flight_read_spine_binary_boolean",
        "flight_read_spine_binary_byte",
        "flight_read_spine_binary_float",
        "flight_read_spine_binary_int",
        "flight_read_spine_binary_signed_varint",
        "flight_read_spine_binary_string",
        "flight_read_spine_binary_unsigned_short",
        "flight_read_spine_binary_varint",
        "flight_skip_spine_binary_bytes",
        "flight_skip_spine_binary_curve_frames",
        "flight_skip_spine_binary_curve_tag",
    ] {
        assert!(
            wrappers.contains(&format!("fn {symbol}(")),
            "missing {symbol}"
        );
        assert!(header.contains(&format!(" {symbol}(")), "missing {symbol}");
    }
    // This Rust contract member is deliberately absent from the package's TypeScript root.
    assert!(!wrappers.contains("flight_report_spine_binary_crumb"));
    assert!(wrappers.contains("flight_read_spine_binary_string_reference"));
    let stats = generated_stats();
    assert!(!stats.contains("unmapped_param(&mut ByteReader"));
    assert!(!stats.contains("unmapped_param(&ByteReader"));
    assert!(!stats.contains("unmapped_return(&'static [EffectInput])"));
    assert!(!stats.contains("unmapped_return(&'static [&'static str])"));
    assert!(!stats.contains("unmapped_param(&[Option<String>])"));
}

// An async wrapper owns what its future reads: plain-data parse options are cloned synchronously,
// before the future exists, so the caller may release its own copy as soon as the call returns.
#[test]
fn async_loaders_own_clones_of_plain_data_parse_options() {
    let wrappers = generated_wrappers();
    for (symbol, capture) in [
        (
            "flight_load_scene3d_document_from_awd2_url(",
            "let ffi_async_arg_2 = (unsafe { &*parse }).clone();",
        ),
        (
            "flight_load_scene3d_document_from_obj_url(",
            "let ffi_async_arg_2 = (if materials.is_null() { None } else { Some(unsafe { &*materials }) }).cloned();",
        ),
    ] {
        let body = wrappers
            .split(&format!("pub unsafe extern \"C\" fn {symbol}"))
            .nth(1)
            .unwrap_or_else(|| panic!("missing {symbol}"));
        let captured = body
            .find(capture)
            .unwrap_or_else(|| panic!("{symbol} capture"));
        let future = body.find("Box::pin(async move").unwrap();
        assert!(
            captured < future,
            "{symbol} must clone before its future exists"
        );
    }
    let stats = generated_stats();
    assert!(!stats.contains("async_uncapturable_argument(parse: &Awd2ParseOptions)"));
    assert!(!stats.contains("async_uncapturable_argument(materials: Option<&ObjMaterialLibrary>)"));
}

// Every caller-supplied enum is checked against its own variants before the enum exists: a direct
// enum rejects any other value, and `Option<enum>` reads only -1 as None. No wrapper transmutes a C
// integer into an enum, and an async wrapper checks inside its existing panic boundary.
#[test]
fn enum_parameters_are_checked_before_conversion() {
    let wrappers = generated_wrappers();
    assert!(!wrappers.contains("transmute::<u32"));
    assert!(!wrappers.contains("transmute::<i32"));
    assert_line(
        &wrappers,
        "    let winding_enum = match winding { -1 => None, raw => match u32::try_from(raw).ok().and_then(|raw| ffi_enum_from_u32!(raw, [flight_sdk::PathWinding::NonZero, flight_sdk::PathWinding::EvenOdd])) { Some(value) => Some(value), None => panic!(\"winding must be -1 or a PathWinding discriminant, got {}\", winding) } };",
    );
    assert_line(
        &wrappers,
        "    let type_enum = match ffi_enum_from_u32!(r#type, [flight_sdk::HapticNotificationType::Success, flight_sdk::HapticNotificationType::Warning, flight_sdk::HapticNotificationType::Error]) { Some(value) => value, None => panic!(\"type must be a HapticNotificationType discriminant, got {}\", r#type) };",
    );
    let async_wrapper = wrappers
        .split("pub unsafe extern \"C\" fn flight_can_access_file(")
        .nth(1)
        .unwrap();
    let boundary = async_wrapper.find("catch_unwind").unwrap();
    let conversion = async_wrapper.find("let mode_enum = ").unwrap();
    assert!(
        boundary < conversion,
        "the async enum check must run inside catch_unwind"
    );
    let (header, _) = generated();
    assert_line(&header, "void * flight_create_path(int32_t arg0);");
}

fn assert_line(text: &str, line: &str) {
    assert!(
        text.lines().any(|candidate| candidate == line),
        "missing generated line:\n{line}"
    );
}

fn generated() -> (String, String) {
    let out_dir = Path::new(env!("OUT_DIR"));
    let header = fs::read_to_string(out_dir.join("flight_ffi.h")).unwrap();
    let shim = fs::read_to_string(out_dir.join("flight_hl.c")).unwrap();
    return (header, shim);
}

fn generated_stats() -> String {
    return fs::read_to_string(Path::new(env!("OUT_DIR")).join("ffi_stats.txt")).unwrap();
}

fn numeric_fields(line: &str, prefix: &str) -> Vec<usize> {
    let fields = line
        .strip_prefix(prefix)
        .unwrap_or_else(|| panic!("expected {prefix:?}, got {line:?}"));
    return fields
        .split_whitespace()
        .filter_map(|field| field.trim_end_matches(',').parse().ok())
        .collect();
}

fn generated_wrappers() -> String {
    return fs::read_to_string(Path::new(env!("OUT_DIR")).join("ffi_generated.rs")).unwrap();
}

// A refused enum return reads as the enum's own declared default, so a missing capability never
// names the first real variant: an absent platform is Unknown, not Web. An enum without a declared
// default keeps the zero refusal.
#[test]
fn enum_returns_refuse_with_the_enum_declared_default() {
    let (header, _) = generated();
    let wrappers = generated_wrappers();
    // Each wrapper whose refusal moved off the enum's first discriminant, with the declared default
    // it now returns and that value's discriminant. BitmapFontEncoding's default is Raster, so a
    // NULL font reads Raster (1) where it read Msdf (0).
    for (function, declaration, enum_name, variant, discriminant) in [
        (
            "flight_get_platform_name",
            "uint32_t flight_get_platform_name(void * arg0);",
            "PlatformName",
            "Unknown",
            6,
        ),
        (
            "flight_get_platform_kind",
            "uint32_t flight_get_platform_kind(void * arg0);",
            "PlatformKind",
            "Unknown",
            3,
        ),
        (
            "flight_get_platform_engine",
            "uint32_t flight_get_platform_engine(void * arg0);",
            "PlatformEngine",
            "Unknown",
            3,
        ),
        (
            "flight_get_platform_runtime",
            "uint32_t flight_get_platform_runtime(void * arg0);",
            "PlatformRuntime",
            "Unknown",
            5,
        ),
        (
            "flight_parse_user_agent_name",
            "uint32_t flight_parse_user_agent_name(const char * arg0);",
            "PlatformName",
            "Unknown",
            6,
        ),
        (
            "flight_parse_user_agent_engine",
            "uint32_t flight_parse_user_agent_engine(const char * arg0);",
            "PlatformEngine",
            "Unknown",
            3,
        ),
        (
            "flight_get_bitmap_font_encoding",
            "uint32_t flight_get_bitmap_font_encoding(void * arg0);",
            "BitmapFontEncoding",
            "Raster",
            1,
        ),
    ] {
        let body_start = wrappers
            .find(&format!("pub unsafe extern \"C\" fn {function}("))
            .unwrap_or_else(|| panic!("{function} is generated"));
        let body =
            &wrappers[body_start..body_start + wrappers[body_start..].find("\n}\n").unwrap()];
        assert!(
            body.contains(&format!(
                "return flight_sdk::{enum_name}::default() as u32;"
            )),
            "{function} refuses with {enum_name}::default()"
        );
        let contract = format!(
            "/* A refused argument (NULL, or a handle that names nothing live) returns {enum_name} {variant} ({discriminant}), the enum's declared default. */"
        );
        let at = header
            .find(&format!("\n{declaration}\n"))
            .unwrap_or_else(|| panic!("{declaration} is declared"));
        let preamble = &header[..at];
        let comments = &preamble[preamble.rfind(";\n").unwrap()..];
        assert!(
            comments.lines().any(|line| line == contract),
            "{function} documents its refusal value: {contract}"
        );
    }
    let start = wrappers
        .find("pub unsafe extern \"C\" fn flight_get_gizmo_mode(")
        .unwrap();
    let body = &wrappers[start..start + wrappers[start..].find("\n}\n").unwrap()];
    assert!(body.contains("return Default::default();"));
}

// The entity runtime-write explanation is a diagnostics query, so a slot discriminant that names no
// variant is refused with NULL, as its header contract states, rather than panicking across the C
// boundary. Every other checked enum argument keeps its programmer-error panic.
#[test]
fn explain_entity_runtime_write_refuses_an_unknown_slot() {
    let wrappers = generated_wrappers();
    let start = wrappers
        .find("pub unsafe extern \"C\" fn flight_explain_entity_runtime_write(")
        .unwrap();
    let body = &wrappers[start..start + wrappers[start..].find("\n}\n").unwrap()];
    assert!(
        body.contains("None => { return std::ptr::null_mut(); }"),
        "{body}"
    );
    assert!(!body.contains("panic!"), "{body}");
    assert!(
        wrappers.contains("None => panic!(\"kind must be a "),
        "other enum arguments still panic"
    );
    let (header, _) = generated();
    assert!(header.contains(
        "/* An enum argument that names no variant returns NULL. */\n/* Caller owns the return value; call flight_free_entity_runtime_write_explanation when done. */\nvoid * flight_explain_entity_runtime_write(uint32_t arg0);"
    ));
}

// A plain struct a wrapper takes by pointer and that derives Default gets an owned default
// constructor; entities and runtime state never do, and a name a wrapper already owns is kept.
#[test]
fn enum_variant_constructors_lower_each_single_value_variant() {
    let (header, _) = generated();
    assert_line(
        &header,
        "void * flight_create_collision_shape_2d_from_circle(void * arg0);",
    );
    assert_line(
        &header,
        "void * flight_create_timeline_frame_arg_from_frame(int32_t arg0);",
    );
    assert_line(
        &header,
        "void * flight_create_timeline_frame_arg_from_label(const char * arg0);",
    );
    let wrappers = generated_wrappers();
    assert_line(
        &wrappers,
        "pub unsafe extern \"C\" fn flight_create_collision_shape_3d_from_sphere(value: *const flight_sdk::CollisionSphere3D) -> *mut flight_sdk::CollisionShape3D {",
    );
    assert_line(
        &wrappers,
        "    let out: flight_sdk::CollisionShape2D = flight_sdk::CollisionShape2D::Circle(unsafe { &*value }.clone());",
    );
    // A mixed value/handle union lowers its value arms, and a shared-handle arm takes a new
    // reference to a handle C can already hold. An arm whose handle C cannot hold stays unlowered.
    assert!(wrappers.contains("fn flight_create_collision_collider_shape_3d_from_built_in("));
    assert_line(
        &wrappers,
        "    let out: flight_sdk::CollisionColliderShape3D = flight_sdk::CollisionColliderShape3D::TriangleMesh(unsafe { &*(value as *const flight_sdk::Ref<flight_sdk::CollisionTriangleMesh3D>) }.clone());",
    );
    assert_line(
        &wrappers,
        "    let out: flight_sdk::CollisionColliderShape3D = flight_sdk::CollisionColliderShape3D::Heightfield(unsafe { &*(value as *const flight_sdk::Ref<flight_sdk::CollisionHeightfield3D>) }.clone());",
    );
    assert!(wrappers.contains("fn flight_get_collision_collider_shape_3d_heightfield("));
    assert_line(
        &wrappers,
        "    let out: flight_sdk::ShapeCommandToken = flight_sdk::ShapeCommandToken::Texture(unsafe { &*(value as *const flight_sdk::Ref<flight_sdk::Texture>) }.clone());",
    );
    let stats = generated_stats();
    assert!(stats.contains(
        "  not lowered: WgpuRenderTarget::Screen(Ref<WgpuScreenRenderTarget>): C has no producer of the handle"
    ));
    assert!(!stats.contains("not lowered: CollisionColliderShape3D::"));
    assert!(!wrappers.contains("fn flight_create_wgpu_render_target_from_screen("));
    assert!(!stats.contains("mixed value/handle union"));
    assert!(stats.contains("  variant constructor: flight_create_collision_shape_2d_from_circle"));
}

// A handle or id spelled as `pub type X = <scalar>` crosses by value as that scalar: push returns
// the style-entry handle as an int32_t, and has and pop take it back the same way.
#[test]
fn scalar_type_aliases_cross_by_value() {
    let (header, _) = generated();
    for line in [
        "int32_t flight_push_status_bar_style_entry(void * arg0, void * arg1, void * arg2, void * arg3, void * arg4, void * arg5, void * arg6);",
        "bool flight_has_status_bar_style_entry(void * arg0, void * arg1, int32_t arg2);",
        "void flight_pop_status_bar_style_entry(void * arg0, void * arg1, int32_t arg2);",
    ] {
        assert_line(&header, line);
    }
    let wrappers = generated_wrappers();
    assert!(!wrappers.contains("flight_sdk::StatusBarStyleEntryHandle"));
    assert!(!wrappers.contains("flight_sdk::SpatialObjectId"));
}

#[test]
fn trait_bound_generics_project_onto_each_dyn_upcast_implementer() {
    let (header, _) = generated();
    assert_line(
        &header,
        "void flight_add_physics_3d_joint_physics_3d_hinge_joint(void * arg0, void * arg1);",
    );
    assert_line(
        &header,
        "void * flight_upcast_physics_3d_hinge_joint(void * arg0);",
    );
    let wrappers = generated_wrappers();
    assert_line(
        &wrappers,
        "    flight_sdk::add_physics_3d_joint::<flight_sdk::Physics3DHingeJoint>(unsafe { &mut *world }, unsafe { &*(joint as *const flight_sdk::Ref<flight_sdk::Physics3DHingeJoint>) });",
    );
    let stats = generated_stats();
    assert!(stats.contains(
        "  declared: flight_add_physics_3d_joint_physics_3d_slider_joint = flight-physics3d::add_physics_3d_joint<T = Physics3DSliderJoint>"
    ));
    assert!(stats.contains(
        "FFI dyn upcasts: Physics3DJoint: 7 upcasts to Physics3DJointRef, released by flight_free_physics3_djoint_ref"
    ));
}

#[test]
fn physics2d_joint_implementers_upcast_to_the_erased_joint_handle() {
    let (header, _) = generated();
    assert_line(
        &header,
        "void * flight_upcast_physics_2d_weld_joint(void * arg0);",
    );
    assert_line(
        &header,
        "void flight_add_physics2d_joint(void * arg0, void * arg1);",
    );
    let stats = generated_stats();
    assert!(stats.contains(
        "FFI dyn upcasts: Physics2DJoint: 9 upcasts to Physics2DJointRef, released by flight_free_physics2_djoint_ref"
    ));
}

#[test]
fn i32_id_lists_cross_as_the_plain_vec_handle() {
    let (header, _) = generated();
    assert_line(&header, "void * flight_vec_i32_create(void);");
    assert_line(
        &header,
        "void flight_query_spatial_point_2d(void * arg0, void * arg1, double arg2, double arg3);",
    );
    let wrappers = generated_wrappers();
    assert_line(
        &wrappers,
        "pub unsafe extern \"C\" fn flight_query_spatial_point_2d(out: *mut FfiVecHandle<i32>, index: *mut flight_sdk::SpatialIndex2D, x: f64, y: f64) {",
    );
    assert_line(
        &wrappers,
        "    let Some(out_values) = (unsafe { ffi_vec_i32_values(out) }) else { return; };",
    );
    assert!(!wrappers.contains("as *mut Vec<i32>"));
}

#[test]
fn options_without_a_derived_default_take_only_representable_required_fields() {
    let (header, _) = generated();
    assert_line(&header, "void * flight_create_bin_pack_options(void);");
    assert_line(
        &header,
        "void * flight_create_camera_3d_options(double arg0, double arg1, void * arg2);",
    );
    assert_line(
        &header,
        "void * flight_create_interaction_pointer_options(void);",
    );
    let wrappers = generated_wrappers();
    assert_line(
        &wrappers,
        "    let value = flight_sdk::Camera3DOptions { far, near, near_clip_plane: None, projection };",
    );
    // A required field C holds only as its shared handle (a canonical Camera2D or SelectionState,
    // a Ref-only Scene2D) crosses as that opaque handle, which the options clone.
    assert_line(
        &header,
        "void * flight_create_gizmo_create_options(void * arg0, void * arg1, void * arg2, void * arg3, double arg4, double arg5);",
    );
    assert_line(
        &wrappers,
        "    let camera: flight_sdk::Ref<flight_sdk::Camera2D> = unsafe { &*(camera as *const flight_sdk::Ref<flight_sdk::Camera2D>) }.clone();",
    );
}

#[test]
fn kind_aliases_cross_as_c_text() {
    let (header, shim) = generated();
    assert_line(
        &header,
        "void * flight_get_spritesheet_format(void * arg0, const char * arg1);",
    );
    assert_line(
        &header,
        "void * flight_get_wgpu_quad_material_renderer(void * arg0, const char * arg1);",
    );
    let wrappers = generated_wrappers();
    assert_line(
        &wrappers,
        "    match flight_sdk::get_spritesheet_format(unsafe { &*registry }, &ffi_text_kind.to_string()) {",
    );
    assert!(!wrappers.contains("kind: *const String"));
    // A returned kind is owned C text released with flight_free_string, in every binding.
    assert_line(
        &header,
        "/* Caller owns the return value; call flight_free_string when done. */",
    );
    assert_line(
        &header,
        "char * flight_read_bitmap_font_format_kind(const uint8_t * arg0, size_t arg1);",
    );
    assert_line(
        &wrappers,
        "#[doc = \"flight-ffi ownership|owned-return|flight_free_string|std::ffi::c_char\"]",
    );
    assert_line(
        &shim,
        "DEFINE_PRIM(_BYTES, flight_read_bitmap_font_format_kind, _BYTES _I32);",
    );
    assert!(!header.contains("flight_free_spritesheet_format_kind"));
    let stats = generated_stats();
    assert!(stats.contains("  state seam: flight_create_spritesheet_format_registry\n"));
    assert!(stats.contains("  state seam: flight_create_bitmap_font_format_registry\n"));
    // A marked seam may return a single-level generic instance.
    assert!(stats.contains("  state seam: flight_create_default_tilemap_registry\n"));
    assert_line(
        &header,
        "FlightTilesetRegistry * flight_create_default_tileset_registry(void);",
    );
}

#[test]
fn connectivity_reachability_options_use_the_sdk_constructor_signature() {
    let (header, _) = generated();
    assert_line(
        &header,
        "void * flight_create_connectivity_reachability_options(const char * arg0, float arg1);",
    );
    let stats = generated_stats();
    assert!(stats.contains("  state seam: flight_create_connectivity_reachability_options\n"));
    // The SDK producer constructs the type, so the generated options rule leaves it alone.
    assert!(!stats.contains("options constructor not lowered: ConnectivityReachabilityOptions"));
}

#[test]
fn asset_descriptors_have_one_shared_handle_representation() {
    let (header, _) = generated();
    assert_line(
        &header,
        "void * flight_create_asset_descriptor(const char * arg0, const char * arg1, const char * arg2);",
    );
    assert_line(
        &header,
        "void flight_free_asset_descriptor_ref(void * arg0);",
    );
    let wrappers = generated_wrappers();
    assert!(!wrappers.contains("*const flight_sdk::AssetDescriptor)"));
    assert!(!wrappers.contains("-> *mut flight_sdk::AssetDescriptor "));
}

#[test]
fn statechart_authoring_records_cross_through_typed_lists_into_one_shared_chart() {
    let (header, _) = generated();
    assert_line(
        &header,
        "void * flight_create_statechart(void * arg0, void * arg1);",
    );
    assert_line(&header, "void * flight_vec_statechart_region_create(void);");
    let wrappers = generated_wrappers();
    assert!(!wrappers.contains("*const flight_sdk::Statechart,"));
    assert!(!wrappers.contains("*const flight_sdk::Statechart)"));
    let stats = generated_stats();
    for name in [
        "flight_create_statechart",
        "flight_create_statechart_condition",
        "flight_create_statechart_input",
        "flight_create_statechart_region",
        "flight_create_statechart_state",
        "flight_create_statechart_transition",
    ] {
        assert!(stats.contains(&format!("  state seam: {name}\n")), "{name}");
    }
}

#[test]
fn host_capability_bundles_clone_borrowed_host_capabilities() {
    let wrappers = generated_wrappers();
    assert_line(
        &wrappers,
        "pub unsafe extern \"C\" fn flight_create_resource_loader_context(spawn: *const flight_sdk::HostSpawnCapability, timers: *const flight_sdk::HostTimerCapability) -> *mut flight_sdk::ResourceLoaderContext {",
    );
    assert_line(
        &wrappers,
        "    if spawn.is_null() { return std::ptr::null_mut(); }",
    );
    #[cfg(feature = "host-sdl-services")]
    for (name, ty) in [
        ("spawn", "HostSpawnCapability"),
        ("timers", "HostTimerCapability"),
    ] {
        assert_line(
            &wrappers,
            &format!(
                "    if !ffi_is_registry_token_shaped({name}.addr()) {{ return std::ptr::null_mut(); }}"
            ),
        );
        assert_line(
            &wrappers,
            &format!("    let {name}: flight_sdk::{ty} = lent_{name}.clone();"),
        );
    }
    #[cfg(not(feature = "host-sdl-services"))]
    assert_line(
        &wrappers,
        "    let spawn: flight_sdk::HostSpawnCapability = unsafe { &*spawn }.clone();",
    );
    assert_line(
        &wrappers,
        "    if timers.is_null() { return std::ptr::null_mut(); }",
    );
    // The bundle is host-capability policy until the SDL services section supplies both carriers.
    let graph =
        fs::read_to_string(Path::new(env!("OUT_DIR")).join("ffi_reachability_graph.tsv")).unwrap();
    #[cfg(feature = "host-sdl-services")]
    assert!(graph.contains("function|flight_create_resource_loader_context|surface|reachable|-\n"));
    #[cfg(not(feature = "host-sdl-services"))]
    assert!(graph.contains(
        "function|flight_create_resource_loader_context|surface|policy-exempt|host_capability\n"
    ));
    assert!(!wrappers.contains("fn flight_create_host_"));
}

#[test]
fn known_enum_fields_get_discriminant_accessors() {
    let (header, _) = generated();
    assert_line(
        &header,
        "uint32_t flight_get_asset_load_explanation_status(void * arg0);",
    );
    assert_line(
        &header,
        "bool flight_set_asset_load_explanation_status(void * arg0, uint32_t arg1);",
    );
    assert_line(
        &header,
        "uint32_t flight_get_statechart_condition_comparison(void * arg0);",
    );
    let wrappers = generated_wrappers();
    assert!(wrappers.contains("names no variant returns false and changes nothing"));
}

#[test]
fn c_byte_loaders_hand_each_load_an_owned_completion() {
    let (header, _) = generated();
    assert_line(
        &header,
        "bool flight_register_asset_byte_loader(void * arg0, const char * arg1, void (*arg2)(void *, void *, void *), void * arg3, void (*arg4)(void *));",
    );
    assert_line(&header, "void flight_free_asset_byte_load(void * arg0);");
    let wrappers = generated_wrappers();
    assert!(wrappers.contains(
        "#[doc = \"flight-ffi ownership|owned-callback|flight_free_asset_byte_load|FfiAssetByteLoad\"]"
    ));
}

#[test]
fn default_struct_constructors_cover_plain_pointer_structs_only() {
    let (header, shim) = generated();
    assert_line(&header, "void * flight_create_spot_light_options(void);");
    assert_line(&header, "void flight_free_spot_light_options(void * arg0);");
    assert_line(
        &shim,
        "DEFINE_PRIM(_BYTES, flight_create_spot_light_options, _NO_ARG);",
    );
    let wrappers = generated_wrappers();
    assert_line(
        &wrappers,
        "pub unsafe extern \"C\" fn flight_create_spot_light_options() -> *mut flight_sdk::SpotLightOptions {",
    );
    // A dimension suffix stays one word in the constructor name.
    assert_line(
        &wrappers,
        "pub unsafe extern \"C\" fn flight_create_physics_2d_mass_data() -> *mut flight_sdk::Physics2DMassData {",
    );
    // A type that already has a constructor (`flight_create_velocity2d`) gets no second one.
    assert!(wrappers.contains("fn flight_create_velocity2d("));
    for absent in [
        "fn flight_create_physics2_dmass_data()",
        "fn flight_create_velocity_2d()",
        "fn flight_create_collision_raycast_hit_3d()",
        "fn flight_create_wgpu_render_state_runtime()",
    ] {
        assert!(!wrappers.contains(absent), "{absent}");
    }
    let stats = generated_stats();
    assert!(stats.contains("  default constructor: flight_create_spot_light_options"));
}
