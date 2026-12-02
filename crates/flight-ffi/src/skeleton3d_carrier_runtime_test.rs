use super::*;

#[test]
fn empty_joint_list_reaches_valid_skeleton_consumers() {
    unsafe {
        let joints = flight_create_empty_skeleton3d_joint_list();
        let guard_state = flight_create_skeleton3d_guard_state();
        assert!(!joints.is_null());
        assert!(!guard_state.is_null());

        let skeleton = flight_create_skeleton3d(
            joints.cast(),
            std::ptr::null(),
            guard_state.cast(),
        );
        assert!(!skeleton.is_null());
        assert!(flight_validate_skeleton3d(skeleton).is_null());

        let clone = flight_clone_skeleton3d(skeleton);
        assert!(!clone.is_null());
        assert!(flight_equals_skeleton3d(skeleton, clone));

        flight_dispose_skeleton3d(clone);
        flight_free_skeleton3_d(clone);
        flight_free_skeleton3_d(skeleton);
        flight_free_skeleton3_dguard_state_ref(guard_state.cast());
        flight_free_node3_dref_vec_ref(joints);
    }
}
