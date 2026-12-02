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

        flight_free_skeleton2_d(clone);
        flight_free_skeleton2_d(skeleton);
    }
}

#[test]
fn animation_target_registry_reaches_kind_and_draw_order_consumers() {
    unsafe {
        let registry = flight_create_skeleton_2d_animation_target_registry();
        assert!(!registry.is_null());
        let kinds = Box::into_raw(Box::new(Vec::<String>::new()));

        flight_get_skeleton_2d_animation_target_binder_kinds(kinds.cast(), registry);
        assert_eq!((*kinds).len(), 2);
        flight_register_skeleton_2d_draw_order_animation_binder(registry);
        flight_get_skeleton_2d_animation_target_binder_kinds(kinds.cast(), registry);
        assert_eq!((*kinds).len(), 3);
        flight_unregister_skeleton_2d_draw_order_animation_binder(registry);
        flight_get_skeleton_2d_animation_target_binder_kinds(kinds.cast(), registry);
        assert_eq!((*kinds).len(), 2);

        drop(Box::from_raw(kinds));
        flight_free_skeleton_2d_animation_target_registry(registry);
    }
}
