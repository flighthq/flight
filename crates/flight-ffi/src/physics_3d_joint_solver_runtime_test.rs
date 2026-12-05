use std::sync::Arc;

use super::*;

#[test]
fn c_registers_a_built_in_joint_solver_under_a_new_kind() {
    let world = unsafe { flight_create_physics_3d_world() };
    unsafe { flight_register_built_in_physics_3d_joint_solvers(world) };
    let kind = c"BallAndSocket";
    let built_in = unsafe { flight_get_physics_3d_joint_solver(world, kind.as_ptr()) };
    assert!(!built_in.is_null());
    assert!(unsafe { flight_clone_physics_3d_joint_solver(std::ptr::null()) }.is_null());

    unsafe {
        flight_register_physics_3d_joint_solver(world, c"acme.joint".as_ptr(), std::ptr::null_mut())
    };
    assert!(unsafe { flight_get_physics_3d_joint_solver(world, c"acme.joint".as_ptr()) }.is_null());

    let solver = unsafe { flight_clone_physics_3d_joint_solver(built_in) };
    unsafe { flight_register_physics_3d_joint_solver(world, c"acme.joint".as_ptr(), solver) };
    let registered = unsafe { flight_get_physics_3d_joint_solver(world, c"acme.joint".as_ptr()) };
    assert!(!registered.is_null());
    let (registered, built_in) = unsafe { (&*registered, &*built_in) };
    assert!(Arc::ptr_eq(&registered.prepare, &built_in.prepare));
    assert!(Arc::ptr_eq(&registered.solve, &built_in.solve));
    assert_eq!(registered.uses_body_a, built_in.uses_body_a);

    let spare = unsafe { flight_clone_physics_3d_joint_solver(built_in) };
    unsafe { flight_free_physics_3d_joint_solver(spare) };
    unsafe { flight_free_physics3_dworld(world) };
}
