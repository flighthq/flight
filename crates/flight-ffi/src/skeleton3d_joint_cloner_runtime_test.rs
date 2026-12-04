use super::*;
use std::sync::{Arc, RwLock};

struct CloneLog {
    indices: Vec<usize>,
    refuse_at: Option<usize>,
    flat_at: Option<usize>,
}

extern "C" fn clone_joint(
    ctx: *mut std::ffi::c_void,
    source: *const FlightNode,
    index: usize,
) -> *mut FlightNode {
    let log = unsafe { &mut *(ctx as *mut CloneLog) };
    log.indices.push(index);
    assert!(!source.is_null() && unsafe { &*source }.node3d.is_some());
    if log.refuse_at == Some(index) {
        return std::ptr::null_mut();
    }
    if log.flat_at == Some(index) {
        return Box::into_raw(Box::new(ffi_node_from_concrete(
            flight_sdk::create_display_object(),
        )));
    }
    return Box::into_raw(Box::new(ffi_node_from_concrete_3d(
        flight_sdk::create_particle_emitter_3d(),
    )));
}

fn two_joint_skeleton() -> flight_sdk::Skeleton3D {
    let root = flight_sdk::create_particle_emitter_3d();
    let child = flight_sdk::create_particle_emitter_3d();
    let root_node: flight_sdk::NodeRef = root.clone();
    let child_node: flight_sdk::NodeRef = child.clone();
    flight_sdk::add_node_child(&root_node, &child_node);
    let joints: Vec<flight_sdk::Node3DRef> = vec![root, child];
    return flight_sdk::create_skeleton3d(
        Arc::new(RwLock::new(joints)),
        None,
        &flight_sdk::create_skeleton3d_guard_state(),
    );
}

fn clone_with(skeleton: &flight_sdk::Skeleton3D, log: &mut CloneLog) -> *mut flight_sdk::Skeleton3D {
    return unsafe {
        flight_clone_skeleton3d_joint_hierarchy(
            skeleton,
            Some(clone_joint),
            log as *mut CloneLog as *mut std::ffi::c_void,
        )
    };
}

// Each joint is cloned by the C callback once, in joint order, and the clones are reparented as
// their sources are: the cloned child hangs under the cloned root.
#[test]
fn clones_every_joint_through_the_callback_and_reparents_the_clones() {
    let skeleton = two_joint_skeleton();
    let mut log = CloneLog { indices: Vec::new(), refuse_at: None, flat_at: None };
    let cloned = clone_with(&skeleton, &mut log);
    assert!(!cloned.is_null());
    assert_eq!(log.indices, vec![0, 1]);
    let joints = unsafe { &*cloned }.joints.read().unwrap().clone();
    assert_eq!(joints.len(), 2);
    let source_joints = skeleton.joints.read().unwrap().clone();
    assert!(!Arc::ptr_eq(&joints[0], &source_joints[0]));
    let child: flight_sdk::NodeRef = joints[1].clone();
    let root: flight_sdk::NodeRef = joints[0].clone();
    let parent = flight_sdk::get_node_parent(&child).expect("the cloned child is reparented");
    assert!(Arc::ptr_eq(&parent, &root));
    unsafe { flight_free_skeleton3_d(cloned) };
}

// A NULL clone or a clone that is not a 3D node refuses the whole clone before the SDK runs, and a
// NULL skeleton or callback is refused without calling anything.
#[test]
fn refuses_a_missing_or_flat_clone_and_null_inputs() {
    let skeleton = two_joint_skeleton();
    let mut refused = CloneLog { indices: Vec::new(), refuse_at: Some(1), flat_at: None };
    assert!(clone_with(&skeleton, &mut refused).is_null());
    assert_eq!(refused.indices, vec![0, 1]);
    let mut flat = CloneLog { indices: Vec::new(), refuse_at: None, flat_at: Some(0) };
    assert!(clone_with(&skeleton, &mut flat).is_null());
    assert_eq!(flat.indices, vec![0]);
    let mut untouched = CloneLog { indices: Vec::new(), refuse_at: None, flat_at: None };
    let ctx = &mut untouched as *mut CloneLog as *mut std::ffi::c_void;
    unsafe {
        assert!(flight_clone_skeleton3d_joint_hierarchy(&skeleton, None, ctx).is_null());
        assert!(
            flight_clone_skeleton3d_joint_hierarchy(std::ptr::null(), Some(clone_joint), ctx)
                .is_null()
        );
    }
    assert!(untouched.indices.is_empty());
    assert_eq!(skeleton.joints.read().unwrap().len(), 2);
}
