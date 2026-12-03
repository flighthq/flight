use super::*;

fn create_debug_line(x1: f64) -> flight_sdk::Physics3DDebugLine {
    return flight_sdk::Physics3DDebugLine {
        feature: flight_sdk::Physics3DDebugFeature::Joint,
        body_a: 1,
        body_b: 2,
        x0: 0.0,
        y0: 0.0,
        z0: 0.0,
        x1,
        y1: 0.0,
        z1: 0.0,
    };
}

#[test]
fn record_list_elements_lend_their_records_by_index() {
    unsafe {
        let geometry = flight_create_physics_3d_debug_geometry();
        assert!(!geometry.is_null());
        assert_eq!(flight_get_physics3_ddebug_geometry_lines_len(geometry), 0);
        assert!(flight_get_physics3_ddebug_geometry_lines_at(geometry, 0).is_null());

        (*geometry).lines.push(create_debug_line(4.0));
        (*geometry).lines.push(create_debug_line(8.0));
        assert_eq!(flight_get_physics3_ddebug_geometry_lines_len(geometry), 2);
        let second = flight_get_physics3_ddebug_geometry_lines_at(geometry, 1);
        assert_eq!(flight_get_physics3_ddebug_line_x1(second), 8.0);
        assert!(flight_get_physics3_ddebug_geometry_lines_at(geometry, 2).is_null());

        // The mutable lend writes through to the element the list owns.
        let first = flight_get_physics3_ddebug_geometry_lines_at_mut(geometry, 0);
        assert_eq!(flight_set_physics3_ddebug_line_x1(first, 6.5), 6.5);
        assert_eq!((&(*geometry).lines)[0].x1, 6.5);
        assert!(flight_get_physics3_ddebug_geometry_lines_at_mut(geometry, 5).is_null());

        // The C walk: lend two elements and count the list, then write through the first lend.
        let a = flight_get_physics3_ddebug_geometry_lines_at_mut(geometry, 0);
        let b = flight_get_physics3_ddebug_geometry_lines_at_mut(geometry, 1);
        assert_eq!(flight_get_physics3_ddebug_geometry_lines_len(geometry), 2);
        assert_eq!(flight_set_physics3_ddebug_line_x1(a, 1.5), 1.5);
        assert_eq!(flight_set_physics3_ddebug_line_x1(b, 2.5), 2.5);
        assert_eq!(flight_get_physics3_ddebug_line_x1(a), 1.5);
        assert_eq!((&(*geometry).lines)[1].x1, 2.5);

        flight_free_physics3_ddebug_geometry(geometry);
    }
}

#[test]
fn record_list_elements_refuse_null_records() {
    unsafe {
        assert_eq!(
            flight_get_physics3_ddebug_geometry_lines_len(std::ptr::null()),
            0
        );
        assert!(flight_get_physics3_ddebug_geometry_lines_at(std::ptr::null(), 0).is_null());
        assert!(
            flight_get_physics3_ddebug_geometry_lines_at_mut(std::ptr::null_mut(), 0).is_null()
        );
        let result = flight_create_physics_3d_ray_result();
        assert_eq!(flight_get_physics3_dray_result_hits_len(result), 0);
        assert!(flight_get_physics3_dray_result_hits_at(result, 0).is_null());
        flight_free_physics3_dray_result(result);
    }
}

#[test]
fn shared_embedded_records_cross_under_their_owner_lock() {
    unsafe {
        let joint = flight_create_physics_3d_hinge_joint();
        assert!(!joint.is_null());
        assert_eq!(
            flight_set_physics3_dhinge_joint_frames_local_rotation_bw(joint, 0.5),
            0.5
        );
        assert_eq!(
            flight_get_physics3_dhinge_joint_frames_local_rotation_bw(joint),
            0.5
        );
        let concrete = &*(joint as *const flight_sdk::Ref<flight_sdk::Physics3DHingeJoint>);
        assert_eq!(concrete.read().unwrap().frames.local_rotation_bw, 0.5);
        assert_eq!(
            flight_get_physics3_dhinge_joint_frames_local_rotation_ax(std::ptr::null()),
            0.0
        );
        assert_eq!(
            flight_set_physics3_dhinge_joint_frames_local_rotation_ax(std::ptr::null_mut(), 2.0),
            0.0
        );
        flight_free_physics3_dhinge_joint_ref(joint as *mut _);
    }
}
