use std::ffi::c_void;
use std::sync::atomic::{AtomicUsize, Ordering};

use super::*;

#[test]
fn c_clip_guards_keep_their_clock_until_freed_and_refuse_a_duplicate_release() {
    let releases: &'static AtomicUsize = Box::leak(Box::new(AtomicUsize::new(0)));
    let ctx = std::ptr::from_ref(releases).cast_mut().cast::<c_void>();
    let log_state = unsafe { flight_create_log_state() };

    let refused = unsafe { flight_create_clip_guards(log_state, None, ctx, Some(release)) };
    assert!(refused.is_null());
    assert_eq!(
        releases.load(Ordering::SeqCst),
        0,
        "a refused call retains nothing"
    );

    let guards = unsafe { flight_create_clip_guards(log_state, Some(clock), ctx, Some(release)) };
    assert!(!guards.is_null());
    unsafe { flight_free_log_state_ref(log_state.cast()) };
    assert_eq!(
        releases.load(Ordering::SeqCst),
        0,
        "the guards keep their clock"
    );

    let region = unsafe { flight_acquire_clip_region() };
    unsafe { flight_release_guarded_clip_region(guards, region) };
    unsafe { flight_release_guarded_clip_region(guards, region) };
    let first = unsafe { flight_acquire_clip_region() };
    let second = unsafe { flight_acquire_clip_region() };
    let first_ref = unsafe { &*(first as *const flight_sdk::Ref<flight_sdk::ClipRegion>) };
    let region_ref = unsafe { &*(region as *const flight_sdk::Ref<flight_sdk::ClipRegion>) };
    let second_ref = unsafe { &*(second as *const flight_sdk::Ref<flight_sdk::ClipRegion>) };
    assert!(std::sync::Arc::ptr_eq(first_ref, region_ref));
    assert!(
        !std::sync::Arc::ptr_eq(second_ref, region_ref),
        "the duplicate release was not enqueued"
    );
    unsafe { flight_free_clip_region_ref(first.cast()) };
    unsafe { flight_free_clip_region_ref(second.cast()) };
    unsafe { flight_free_clip_region_ref(region.cast()) };

    unsafe { flight_free_clip_guards(guards) };
    assert_eq!(
        releases.load(Ordering::SeqCst),
        1,
        "freeing the guards releases the clock once"
    );
}

// flight-lint: allow(f64) the C clock returns a millisecond operation timestamp
extern "C" fn clock(_ctx: *mut c_void) -> f64 {
    return 0.0;
}

extern "C" fn release(ctx: *mut c_void) {
    let releases = unsafe { &*(ctx.cast::<AtomicUsize>()) };
    releases.fetch_add(1, Ordering::SeqCst);
}
