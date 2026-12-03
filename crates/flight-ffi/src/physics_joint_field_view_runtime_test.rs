use super::*;

#[test]
fn physics_3d_joint_fields_cross_through_the_shared_joint_handle() {
    unsafe {
        let joint = flight_create_physics_3d_distance_joint();
        assert!(!joint.is_null());
        let concrete = joint as *const flight_sdk::Ref<flight_sdk::Physics3DDistanceJoint>;
        let handle = flight_upcast_physics_3d_distance_joint(concrete);
        let other = flight_upcast_physics_3d_distance_joint(concrete);
        assert!(!handle.is_null() && !other.is_null());

        assert_eq!(
            flight_set_physics_3d_joint_local_anchor_ax(handle, 3.0),
            3.0
        );
        assert_eq!(flight_set_physics_3d_joint_break_force(handle, 5.5), 5.5);
        assert!(flight_set_physics_3d_joint_collide_connected(handle, true));
        // Both handles share one joint, and the concrete value sees the writes.
        assert_eq!(flight_get_physics_3d_joint_local_anchor_ax(other), 3.0);
        assert_eq!(flight_get_physics_3d_joint_break_force(other), 5.5);
        assert!(flight_get_physics_3d_joint_collide_connected(other));
        assert_eq!((*concrete).read().unwrap().joint.local_anchor_ax, 3.0);
        // Body indices are world keys, read but never written from C.
        assert_eq!(flight_get_physics_3d_joint_body_a(handle), 0);

        let kind = flight_get_physics_3d_joint_kind(handle);
        assert_eq!(std::ffi::CStr::from_ptr(kind).to_str().unwrap(), "Distance");
        flight_free_string(kind);

        assert_eq!(flight_get_physics_3d_joint_body_a(std::ptr::null()), 0);
        assert_eq!(
            flight_set_physics_3d_joint_break_force(std::ptr::null(), 9.0),
            0.0
        );
        assert!(flight_get_physics_3d_joint_kind(std::ptr::null()).is_null());

        flight_free_physics3_djoint_ref(other);
        flight_free_physics3_djoint_ref(handle);
        flight_free_physics3_ddistance_joint_ref(joint as *mut _);
    }
}

#[test]
fn physics_2d_joint_fields_cross_through_the_shared_joint_handle() {
    unsafe {
        let joint = flight_create_physics2d_distance_joint();
        assert!(!joint.is_null());
        let concrete = joint as *const flight_sdk::Ref<flight_sdk::Physics2DDistanceJoint>;
        let handle = flight_upcast_physics_2d_distance_joint(concrete);
        assert!(!handle.is_null());

        assert_eq!(
            flight_set_physics_2d_joint_local_anchor_ax(handle, 1.25),
            1.25
        );

        assert_eq!(flight_get_physics_2d_joint_local_anchor_ax(handle), 1.25);
        assert_eq!(flight_get_physics_2d_joint_body_b(handle), 0);
        let kind = flight_get_physics_2d_joint_kind(handle);
        assert_eq!(std::ffi::CStr::from_ptr(kind).to_str().unwrap(), "Distance");
        flight_free_string(kind);
        assert_eq!(
            flight_get_physics_2d_joint_break_torque(std::ptr::null()),
            0.0
        );

        flight_free_physics2_djoint_ref(handle);
        flight_free_physics2_ddistance_joint_ref(joint as *mut _);
    }
}
