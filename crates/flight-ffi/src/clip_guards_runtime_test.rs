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
fn c_clip_guards_retain_their_clock_until_disabled() {
    let releases: &'static AtomicUsize = Box::leak(Box::new(AtomicUsize::new(0)));
    let ctx = std::ptr::from_ref(releases).cast_mut().cast::<c_void>();
    let log_state = unsafe { flight_create_log_state() };

    unsafe { flight_enable_clip_guards(log_state, None, ctx, Some(release)) };
    assert_eq!(
        releases.load(Ordering::SeqCst),
        0,
        "a refused call retains nothing"
    );

    unsafe { flight_enable_clip_guards(log_state, Some(clock), ctx, Some(release)) };
    unsafe { flight_free_log_state_ref(log_state.cast()) };
    assert_eq!(
        releases.load(Ordering::SeqCst),
        0,
        "the guards keep their clock"
    );
    unsafe { flight_disable_clip_guards() };
    assert_eq!(
        releases.load(Ordering::SeqCst),
        1,
        "disabling releases the clock once"
    );
}
