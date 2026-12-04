use super::*;

#[test]
fn skeleton_json_specializations_use_owned_values_and_real_diagnostics() {
    unsafe {
        let number = flight_create_json_value(c"2.5".as_ptr());
        assert_eq!(flight_number_or(number, 7.0), 2.5);
        assert_eq!(flight_number_or(std::ptr::null(), 7.0), 7.0);
        flight_free_json_value(number);

        let packed = flight_create_json_value(c"\"11223344\"".as_ptr());
        assert_eq!(flight_parse_spine_color(packed), 0x11223344);
        flight_free_json_value(packed);

        let input = flight_create_json_value(c"{\"x\":3,\"y\":4}".as_ptr());
        let transform = flight_parse_dragon_bones_bone_transform(input);
        assert!(!transform.is_null());
        assert_eq!(((*transform).x, (*transform).y), (3.0, 4.0));
        flight_free_dragon_bones_bone_transform(transform);
        flight_free_json_value(input);

        let diagnostics = flight_create_import_diagnostic_list();
        let input = flight_create_json_value(c"[{\"duration\":2},null]".as_ptr());
        let frames = flight_dragon_bones_frames(input, diagnostics);
        flight_free_json_value(input);
        assert_eq!(flight_get_dragon_bones_frames_len(frames), 2);
        assert!(flight_get_dragon_bones_frames_json_at(frames, 2).is_null());
        let json = flight_get_dragon_bones_frames_json_at(frames, 0);
        let recovered = flight_get_dragon_bones_frames_json_at(frames, 1);
        flight_free_dragon_bones_frames(frames);
        assert!(!json.is_null() && !recovered.is_null());
        assert_eq!(
            std::ffi::CStr::from_ptr(json).to_bytes(),
            br#"{"duration":2}"#
        );
        flight_free_string(json);
        assert_eq!(std::ffi::CStr::from_ptr(recovered).to_bytes(), b"{}");
        flight_free_string(recovered);

        assert_eq!(flight_get_import_diagnostic_list_length(diagnostics), 1);
        let recovery_kind = flight_get_import_diagnostic_list_kind(diagnostics, 0);
        assert!(!recovery_kind.is_null());
        assert_eq!(
            std::ffi::CStr::from_ptr(recovery_kind).to_bytes(),
            b"dragonbones.malformed-frame-recovered"
        );
        flight_free_string(recovery_kind);

        let input = flight_create_json_value(c"{\"part\":{}}".as_ptr());
        let prior = flight_get_import_diagnostic_list_length(diagnostics);
        flight_skip_crumb_dragon_bones_group(diagnostics, input, c"dragon-omitted".as_ptr());
        flight_skip_crumb_spine_timeline_group(diagnostics, input, c"spine-omitted".as_ptr());
        assert_eq!(
            flight_get_import_diagnostic_list_length(diagnostics),
            prior + 2
        );
        let kind = flight_get_import_diagnostic_list_kind(diagnostics, prior + 1);
        assert_eq!(std::ffi::CStr::from_ptr(kind).to_bytes(), b"spine-omitted");
        flight_free_string(kind);
        flight_free_json_value(input);
        flight_destroy_import_diagnostic_list(diagnostics);
    }
}

#[test]
fn skeleton_json_specialization_maps_spine_draw_order_over_setup_slot_names() {
    unsafe {
        let input = flight_create_json_value(
            c"[{\"time\":1,\"offsets\":[{\"slot\":\"a\",\"offset\":2}]}]".as_ptr(),
        );
        let names = [c"a".as_ptr(), std::ptr::null(), c"c".as_ptr()];
        let timeline = flight_parse_spine_draw_order_timeline(
            input,
            names.as_ptr(),
            names.len(),
            std::ptr::null_mut(),
        );
        flight_free_json_value(input);
        assert!(!timeline.is_null());
        assert_eq!((*timeline).times, [1.0]);
        assert_eq!((*timeline).orderings, [2.0, 0.0, 1.0]);
        flight_free_skeleton2_ddraw_order_timeline(timeline);
    }
}

#[test]
fn empty_skeleton_reaches_compute_clone_and_equals_consumers() {
    unsafe {
        let skeleton = flight_create_empty_skeleton_2d();
        assert!(!skeleton.is_null());
        flight_compute_skeleton_2d_world_transforms(skeleton);
        flight_compute_skeleton_2d_bone_matrices(skeleton);

        let clone = flight_clone_skeleton_2d(skeleton);
        assert!(!clone.is_null());
        assert!(flight_equals_skeleton_2d(skeleton, clone));

        flight_free_skeleton_2d(clone);
        flight_free_skeleton_2d(skeleton);
    }
}

#[test]
fn animation_target_registry_reaches_kind_and_draw_order_consumers() {
    unsafe {
        let registry = flight_create_skeleton_2d_animation_target_registry();
        assert!(!registry.is_null());
        let kinds = flight_vec_string_create();

        flight_get_skeleton_2d_animation_target_binder_kinds(kinds, registry);
        assert_eq!(flight_vec_string_len(kinds), 2);
        flight_register_skeleton_2d_draw_order_animation_binder(registry);
        flight_get_skeleton_2d_animation_target_binder_kinds(kinds, registry);
        assert_eq!(flight_vec_string_len(kinds), 3);
        flight_unregister_skeleton_2d_draw_order_animation_binder(registry);
        flight_get_skeleton_2d_animation_target_binder_kinds(kinds, registry);
        assert_eq!(flight_vec_string_len(kinds), 2);

        flight_vec_string_free(kinds);
        flight_free_skeleton_2d_animation_target_registry(registry);
    }
}

#[test]
fn concrete_constraints_reach_matching_solver_consumers() {
    unsafe {
        let skeleton = flight_create_empty_skeleton_2d();
        let ik = flight_create_skeleton_2d_ik_constraint();
        let path = flight_create_skeleton_2d_path_constraint();
        let transform = flight_create_skeleton_2d_transform_constraint();

        assert!(!skeleton.is_null());
        assert!(!ik.is_null());
        assert!(!path.is_null());
        assert!(!transform.is_null());
        assert_eq!(
            flight_get_skeleton2_dik_constraint_target_bone_index(ik),
            -1
        );
        assert_eq!(
            flight_get_skeleton2_dpath_constraint_target_slot_index(path),
            -1
        );
        assert_eq!(
            flight_get_skeleton2_dtransform_constraint_target_bone_index(transform),
            -1
        );

        flight_solve_skeleton_2d_ik_constraint__skeleton2_dik_constraint(skeleton, ik);
        flight_solve_skeleton_2d_path_constraint__skeleton2_dpath_constraint(skeleton, path);
        flight_solve_skeleton_2d_transform_constraint__skeleton2_dtransform_constraint(
            skeleton, transform,
        );

        flight_free_skeleton_2d_ik_constraint(ik);
        flight_free_skeleton_2d_path_constraint(path);
        flight_free_skeleton_2d_transform_constraint(transform);
        flight_free_skeleton_2d(skeleton);
    }
}

#[test]
fn point_attachment_reaches_world_space_consumers() {
    unsafe {
        let skeleton = flight_create_empty_skeleton_2d();
        let attachment = flight_create_point_attachment_2d();
        let out = flight_create_vector2(0.0, 0.0);

        assert!(!skeleton.is_null());
        assert!(!attachment.is_null());
        assert!(!out.is_null());
        flight_compute_skeleton_2d_point_attachment_position(out, attachment, skeleton, -1);
        assert_eq!(
            flight_compute_skeleton_2d_point_attachment_rotation(attachment, skeleton, -1),
            0.0
        );

        flight_free_vector2(out);
        flight_free_point_attachment_2d(attachment);
        flight_free_skeleton_2d(skeleton);
    }
}
