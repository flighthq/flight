use std::ffi::c_void;
use std::sync::atomic::{AtomicUsize, Ordering};

use super::*;

extern "C" fn clock(_ctx: *mut c_void) -> f64 {
    return 0.0;
}

extern "C" fn release(ctx: *mut c_void) {
    let releases = unsafe { &*(ctx.cast::<AtomicUsize>()) };
    releases.fetch_add(1, Ordering::SeqCst);
}

#[test]
fn c_creates_a_fresh_statechart_guard_state_for_enabling_guards() {
    let state = flight_create_statechart_guard_state();
    {
        let state = unsafe { &*state }.read().unwrap();
        assert!(state.chart_ids.is_empty());
        assert_eq!(
            state.next_chart_id, 1,
            "chart ids start at 1, as in TypeScript"
        );
    }

    // A refused call retains nothing, so the clock context is never released.
    let releases = AtomicUsize::new(0);
    let ctx = std::ptr::from_ref(&releases).cast_mut().cast::<c_void>();
    let log_state = unsafe { flight_create_log_state() };
    unsafe {
        flight_enable_statechart_guards(
            std::ptr::null(),
            state.cast(),
            log_state,
            Some(clock),
            ctx,
            Some(release),
        )
    };
    assert_eq!(releases.load(Ordering::SeqCst), 0);

    unsafe { flight_free_log_state_ref(log_state.cast()) };
    unsafe { flight_free_statechart_guard_state_ref(state) };
}
