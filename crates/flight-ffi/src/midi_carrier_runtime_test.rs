use std::sync::{Arc, RwLock};

use super::*;

#[test]
fn accepted_access_is_cloned_out_of_its_outcome() {
    let access = Arc::new(RwLock::new(flight_sdk::MidiAccess::default()));
    let outcome = Box::into_raw(Box::new(flight_sdk::MidiAccessRequestOutcome {
        access: Some(access.clone()),
        reason: flight_sdk::MidiAccessRequestReason::Accepted,
    }));

    let extracted = unsafe { flight_get_midi_access_request_outcome_access(outcome) }
        as *mut flight_sdk::Ref<flight_sdk::MidiAccess>;
    assert!(!extracted.is_null());
    assert!(Arc::ptr_eq(unsafe { &*extracted }, &access));
    assert_eq!(Arc::strong_count(&access), 3);

    unsafe { flight_free_midi_access_request_outcome(outcome) };
    assert_eq!(Arc::strong_count(&access), 2);
    unsafe { flight_free_midi_access_ref(extracted) };
    assert_eq!(Arc::strong_count(&access), 1);
    assert!(unsafe { flight_get_midi_access_request_outcome_access(std::ptr::null()) }.is_null());
}

#[test]
fn midi_port_variants_keep_their_shared_port_alive() {
    let input = unsafe { flight_create_midi_input_port() }
        as *mut flight_sdk::Ref<flight_sdk::MidiInputPort>;
    let output = unsafe { flight_create_midi_output_port() }
        as *mut flight_sdk::Ref<flight_sdk::MidiOutputPort>;
    assert!(!input.is_null() && !output.is_null());
    assert_eq!(
        unsafe { &*input }.read().unwrap().type_,
        flight_sdk::MidiPortType::Input
    );
    assert_eq!(
        unsafe { &*output }.read().unwrap().type_,
        flight_sdk::MidiPortType::Output
    );

    let input_weak = Arc::downgrade(unsafe { &*input });
    let output_weak = Arc::downgrade(unsafe { &*output });
    let input_variant = unsafe { flight_create_midi_port_from_input(input.cast()) };
    let output_variant = unsafe { flight_create_midi_port_from_output(output.cast()) };
    assert!(!input_variant.is_null() && !output_variant.is_null());

    unsafe { flight_free_midi_input_port_ref(input) };
    unsafe { flight_free_midi_output_port_ref(output) };
    assert!(input_weak.upgrade().is_some());
    assert!(output_weak.upgrade().is_some());
    assert!(matches!(
        unsafe { &*input_variant },
        flight_sdk::MidiPort::Input(_)
    ));
    assert!(matches!(
        unsafe { &*output_variant },
        flight_sdk::MidiPort::Output(_)
    ));

    unsafe { flight_free_midi_port(input_variant) };
    unsafe { flight_free_midi_port(output_variant) };
    assert!(input_weak.upgrade().is_none());
    assert!(output_weak.upgrade().is_none());
    assert!(unsafe { flight_create_midi_port_from_input(std::ptr::null()) }.is_null());
    assert!(unsafe { flight_create_midi_port_from_output(std::ptr::null()) }.is_null());
}
