use std::ffi::{CStr, c_void};

use super::*;

fn push_state(
    states: *mut FfiVecHandle<flight_sdk::AnimationStateMachineState>,
    tree: *const flight_sdk::Ref<flight_sdk::AnimationBlendTree>,
    name: &CStr,
) {
    let state = unsafe { flight_create_animation_state_machine_state(tree.cast::<c_void>()) };
    assert!(unsafe { flight_set_animation_state_machine_state_name(state, name.as_ptr()) });
    assert!(unsafe { flight_vec_animation_state_machine_state_push(states, state) });
    unsafe { flight_free_animation_state_machine_state(state) };
}

#[test]
fn c_builds_a_named_state_machine_and_transitions_by_state_ref() {
    let tree = unsafe { flight_create_empty_animation_blend_tree_ref() };
    let states = unsafe { flight_vec_animation_state_machine_state_create() };
    push_state(states, tree, c"idle");
    push_state(states, tree, c"run");

    let machine = unsafe {
        flight_create_animation_state_machine(
            states,
            flight_create_state_ref_from_name(c"run".as_ptr()).cast(),
        )
    };
    assert_eq!(
        unsafe { flight_get_animation_state_machine_current_state_index(machine) },
        1
    );
    let defaulted = unsafe { flight_create_animation_state_machine(states, std::ptr::null_mut()) };
    assert_eq!(
        unsafe { flight_get_animation_state_machine_current_state_index(defaulted) },
        0
    );

    let transition = |to_state: *mut flight_sdk::StateRef| unsafe {
        flight_transition_animation_state_machine(
            machine,
            to_state,
            0.5,
            None,
            std::ptr::null_mut(),
            None,
        )
    };
    assert!(
        !transition(std::ptr::null_mut()),
        "a NULL target refuses the call"
    );
    assert!(
        !transition(unsafe { flight_create_state_ref_from_name(c"run".as_ptr()) }),
        "the current state is no transition"
    );
    assert!(transition(unsafe { flight_create_state_ref_from_index(0) }));
    assert!(unsafe { flight_is_animation_state_machine_transitioning(machine) });
    assert!(
        !transition(unsafe { flight_create_state_ref_from_index(0) }),
        "one transition at a time"
    );

    unsafe { flight_free_animation_state_machine(defaulted) };
    unsafe { flight_free_animation_state_machine(machine) };
    unsafe { flight_vec_animation_state_machine_state_free(states) };
    unsafe { flight_free_animation_blend_tree_ref(tree) };
}
