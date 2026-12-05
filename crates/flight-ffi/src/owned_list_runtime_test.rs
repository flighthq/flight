use std::ffi::c_void;

use super::*;

fn log_message(state: *mut c_void, text: &std::ffi::CStr) {
    let data = unsafe { flight_create_log_data_from_message(text.as_ptr()) };
    let payload = unsafe { flight_create_log_data_or_provider_from_data(data) };
    unsafe { flight_free_log_data(data) };
    unsafe { flight_log_info(state, 1.0, payload, std::ptr::null()) };
}

#[test]
fn c_fans_log_entries_out_to_a_list_of_sinks() {
    let first = unsafe { flight_create_memory_log_sink(4) };
    let second = unsafe { flight_create_memory_log_sink(4) };
    let first_sink = unsafe { flight_get_memory_log_sink_sink(first) };
    let second_sink = unsafe { flight_get_memory_log_sink_sink(second) };

    let sinks = unsafe { flight_create_log_sink_list() };
    assert!(unsafe { flight_push_log_sink_list(sinks, first_sink) });
    assert!(unsafe { flight_push_log_sink_list(sinks, second_sink) });
    assert!(!unsafe { flight_push_log_sink_list(sinks, std::ptr::null()) });
    assert_eq!(unsafe { flight_get_log_sink_list_length(sinks) }, 2);
    assert!(unsafe { flight_create_fanout_log_sink(std::ptr::null_mut()) }.is_null());
    let fanout = unsafe { flight_create_fanout_log_sink(sinks.cast()) };
    assert!(!fanout.is_null());

    let state = unsafe { flight_create_log_state() };
    unsafe { flight_set_log_sink(state, fanout.cast()) };
    log_message(state, c"both");
    for memory in [first, second] {
        let mut entries = Vec::new();
        flight_sdk::get_memory_log_sink_entries(&mut entries, unsafe { &*memory });
        assert_eq!(entries.len(), 1);
    }

    unsafe { flight_free_log_state_ref(state.cast()) };
    unsafe { flight_free_log_sink(fanout) };
    unsafe { flight_free_log_sink(first_sink) };
    unsafe { flight_free_log_sink(second_sink) };
    unsafe { flight_free_memory_log_sink(first) };
    unsafe { flight_free_memory_log_sink(second) };
}

#[test]
fn c_explains_a_capability_slot_with_its_backend_list() {
    let backends = unsafe { flight_create_capability_slot_backend_list() };
    assert!(unsafe {
        flight_push_capability_slot_backend_list(
            backends,
            c"@acme/host-web".as_ptr(),
            c"attachAcmeHost".as_ptr(),
            c"web".as_ptr(),
        )
    });
    assert!(!unsafe {
        flight_push_capability_slot_backend_list(
            backends,
            std::ptr::null(),
            c"x".as_ptr(),
            c"y".as_ptr(),
        )
    });
    assert_eq!(
        unsafe { flight_get_capability_slot_backend_list_length(backends) },
        1
    );

    let explanation = unsafe {
        flight_explain_host_capability_slot(
            c"HostClockCapability".as_ptr(),
            c"time".as_ptr(),
            c"now".as_ptr(),
            false,
            c"timers stall".as_ptr(),
            c"attach a clock".as_ptr(),
            backends.cast(),
        )
    };
    assert!(!explanation.is_null());
    {
        let explanation = unsafe { &*explanation };
        assert!(!explanation.is_present);
        assert!(
            explanation
                .message
                .starts_with("getHostClock: host.time.now is absent")
        );
        assert_eq!(explanation.backends.len(), 1);
        assert_eq!(explanation.backends[0].package_name, "@acme/host-web");
        assert_eq!(explanation.backends[0].entry_point, "attachAcmeHost");
        assert_eq!(explanation.backends[0].platform, "web");
    }
    unsafe { flight_free_host_capability_explanation(explanation) };

    let unused = unsafe { flight_create_capability_slot_backend_list() };
    unsafe { flight_free_capability_slot_backend_list(unused) };
}
