use std::ffi::{c_char, c_void};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};

use super::*;

struct Probe {
    calls: AtomicUsize,
    releases: Arc<AtomicUsize>,
    text: Mutex<Vec<u8>>,
}

extern "C" fn measure(
    ctx: *mut c_void,
    text: *const c_char,
    text_len: usize,
    format: *const c_void,
) -> f32 {
    let probe = unsafe { &*(ctx.cast::<Probe>()) };
    let text = unsafe { std::slice::from_raw_parts(text.cast::<u8>(), text_len) };
    *probe.text.lock().unwrap() = text.to_vec();
    probe.calls.fetch_add(1, Ordering::SeqCst);

    let mut size = 0.0;
    assert!(unsafe { flight_get_text_format_size(format, &mut size) });
    size * text_len as f32
}

extern "C" fn release(ctx: *mut c_void) {
    let probe = unsafe { Box::from_raw(ctx.cast::<Probe>()) };
    probe.releases.fetch_add(1, Ordering::SeqCst);
}

#[test]
fn retained_measurement_callback_releases_after_its_last_clone() {
    let releases = Arc::new(AtomicUsize::new(0));
    let probe = Box::new(Probe {
        calls: AtomicUsize::new(0),
        releases: releases.clone(),
        text: Mutex::new(Vec::new()),
    });
    let probe_ptr = Box::into_raw(probe);
    let handle = unsafe {
        flight_create_text_measure_function(
            Some(measure),
            probe_ptr.cast::<c_void>(),
            Some(release),
        )
    };
    assert!(!handle.is_null());
    let retained = unsafe { &*handle }.clone();

    unsafe { flight_free_text_measure_function(handle) };
    assert_eq!(releases.load(Ordering::SeqCst), 0);

    let format = flight_sdk::TextFormat {
        size: Some(7.5),
        ..Default::default()
    };
    assert_eq!(retained("a\0é", &format), 30.0);
    let probe = unsafe { &*probe_ptr };
    assert_eq!(probe.calls.load(Ordering::SeqCst), 1);
    assert_eq!(*probe.text.lock().unwrap(), b"a\0\xc3\xa9");
    drop(retained);
    assert_eq!(releases.load(Ordering::SeqCst), 1);
}

#[test]
fn null_callback_retains_nothing() {
    let releases = Arc::new(AtomicUsize::new(0));
    let probe = Box::new(Probe {
        calls: AtomicUsize::new(0),
        releases: releases.clone(),
        text: Mutex::new(Vec::new()),
    });
    let probe_ptr = Box::into_raw(probe);
    let handle = unsafe {
        flight_create_text_measure_function(None, probe_ptr.cast::<c_void>(), Some(release))
    };
    assert!(handle.is_null());
    assert_eq!(releases.load(Ordering::SeqCst), 0);
    unsafe { drop(Box::from_raw(probe_ptr)) };
}
