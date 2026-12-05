use super::*;

#[test]
fn c_reads_broadphase_membership_as_an_ascending_copy() {
    let world = unsafe { flight_create_physics_3d_world() };
    let bounds = unsafe { flight_create_spatial_aabb_3d() };
    for body_index in [7, 2, 5] {
        unsafe { flight_publish_physics_3d_broadphase_body(world, body_index, bounds) };
    }
    let out = unsafe { flight_vec_i32_create() };
    unsafe { flight_vec_i32_push(out, &99) };
    unsafe { flight_get_physics_3d_broadphase_body_indices(out, world) };
    let read = |out| -> Vec<i32> {
        let len = unsafe { flight_vec_i32_len(out) };
        return (0..len)
            .map(|index| unsafe { *flight_vec_i32_get(out, index) })
            .collect();
    };
    assert_eq!(read(out), vec![2, 5, 7]);

    unsafe { flight_withdraw_physics_3d_broadphase_body(world, 5) };
    unsafe { flight_get_physics_3d_broadphase_body_indices(out, world) };
    assert_eq!(read(out), vec![2, 7]);

    unsafe { flight_get_physics_3d_broadphase_body_indices(out, std::ptr::null_mut()) };
    assert_eq!(read(out), vec![2, 7]);
    unsafe { flight_get_physics_3d_broadphase_body_indices(std::ptr::null_mut(), world) };

    unsafe { flight_vec_i32_free(out) };
    unsafe { flight_free_spatial_aabb3_d(bounds) };
    unsafe { flight_free_physics3_dworld(world) };
}

#[test]
fn c_writes_through_the_lent_joint_solve_workspace() {
    let joint = unsafe { flight_create_physics_3d_distance_joint() };
    let mut len = usize::MAX;
    let state = unsafe { flight_begin_joint_solve__physics3_ddistance_joint(joint, 4, &mut len) };
    assert!(!state.is_null());
    assert_eq!(len, 4);
    unsafe { std::slice::from_raw_parts_mut(state, len) }.copy_from_slice(&[1.0, 2.0, 3.0, 4.0]);
    let read = unsafe { flight_get_joint_solve_state__physics3_ddistance_joint(joint) };
    assert_eq!(
        unsafe { std::slice::from_raw_parts(read, 4) },
        &[1.0, 2.0, 3.0, 4.0]
    );

    let grown = unsafe { flight_begin_joint_solve__physics3_ddistance_joint(joint, 6, &mut len) };
    assert_eq!(len, 6);
    assert_eq!(
        unsafe { std::slice::from_raw_parts(grown, len) },
        &[1.0, 2.0, 3.0, 4.0, 0.0, 0.0]
    );
    assert!(
        !unsafe {
            flight_begin_joint_solve__physics3_ddistance_joint(joint, 2, std::ptr::null_mut())
        }
        .is_null()
    );

    len = usize::MAX;
    let refused = unsafe {
        flight_begin_joint_solve__physics3_ddistance_joint(std::ptr::null_mut(), 3, &mut len)
    };
    assert!(refused.is_null());
    assert_eq!(len, 0);
    unsafe { flight_free_physics3_ddistance_joint_ref(joint as *mut _) };
}
