use super::*;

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
