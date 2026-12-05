use std::collections::HashMap;
use std::ffi::{CStr, c_void};
use std::sync::atomic::{AtomicUsize, Ordering};

use super::*;

struct Probe {
    calls: AtomicUsize,
    releases: AtomicUsize,
}

// Renames the record's `secret` field to `masked` and keeps every other field: C reads the borrowed
// record through the LogData readers and builds its replacement through the record builder.
extern "C" fn mask_secret(
    ctx: *mut c_void,
    record: *const flight_sdk::LogData,
) -> *mut flight_sdk::LogData {
    let probe = unsafe { &*(ctx.cast::<Probe>()) };
    probe.calls.fetch_add(1, Ordering::SeqCst);
    let out = unsafe { flight_create_log_data_from_record() };
    let length = unsafe { flight_get_log_data_record_length(record) };
    for index in 0..length {
        let key = unsafe { flight_get_log_data_record_key(record, index) };
        let value = unsafe { flight_get_log_data_record_value(record, key) };
        assert!(!value.is_null());
        let name = unsafe { CStr::from_ptr(key) };
        let target = if name == c"secret" {
            c"masked".as_ptr()
        } else {
            key.cast_const()
        };
        assert!(unsafe { flight_insert_log_data_record_value(out, target, value) });
        unsafe { flight_free_log_value(value) };
        unsafe { flight_free_string(key) };
    }
    assert!(unsafe { flight_get_log_data_record_key(record, length) }.is_null());
    return out;
}

extern "C" fn decline(
    _ctx: *mut c_void,
    _record: *const flight_sdk::LogData,
) -> *mut flight_sdk::LogData {
    return std::ptr::null_mut();
}

extern "C" fn release(ctx: *mut c_void) {
    let probe = unsafe { &*(ctx.cast::<Probe>()) };
    probe.releases.fetch_add(1, Ordering::SeqCst);
}

fn token_entry() -> flight_sdk::LogEntry {
    let token = HashMap::from([
        (
            "__kind".to_string(),
            flight_sdk::LogValue::Str("token".to_string()),
        ),
        (
            "secret".to_string(),
            flight_sdk::LogValue::Str("hunter2".to_string()),
        ),
    ]);
    return flight_sdk::LogEntry {
        channel: None,
        data: flight_sdk::LogData::Record(HashMap::from([(
            "auth".to_string(),
            flight_sdk::LogValue::Record(token),
        )])),
        level: flight_sdk::LogLevel::Info,
        timestamp_ms: 1.0,
    };
}

#[test]
fn c_log_serializer_replaces_its_kind_and_releases_its_context_once() {
    let probe = Probe {
        calls: AtomicUsize::new(0),
        releases: AtomicUsize::new(0),
    };
    let ctx = std::ptr::from_ref(&probe).cast_mut().cast::<c_void>();
    let state_ptr = unsafe { flight_create_log_state() };
    let state = unsafe { &*(state_ptr.cast::<flight_sdk::LogStateRef>()) };

    unsafe {
        flight_register_log_serializer(state_ptr, c"token".as_ptr(), None, ctx, Some(release))
    };
    assert_eq!(
        probe.releases.load(Ordering::SeqCst),
        0,
        "a NULL callback never retains its context"
    );

    unsafe {
        flight_register_log_serializer(
            state_ptr,
            c"token".as_ptr(),
            Some(mask_secret),
            ctx,
            Some(release),
        )
    };
    let formatted = flight_sdk::create_json_log_formatter(state)(&token_entry());
    assert_eq!(probe.calls.load(Ordering::SeqCst), 1);
    assert!(formatted.contains("\"masked\":\"hunter2\""), "{formatted}");
    assert!(!formatted.contains("\"secret\""), "{formatted}");

    unsafe {
        flight_register_log_serializer(
            state_ptr,
            c"token".as_ptr(),
            Some(decline),
            ctx,
            Some(release),
        )
    };
    assert_eq!(
        probe.releases.load(Ordering::SeqCst),
        1,
        "replacing a serializer releases it once"
    );
    let formatted = flight_sdk::create_json_log_formatter(state)(&token_entry());
    assert!(
        formatted.contains("\"secret\":\"hunter2\""),
        "a NULL result keeps the record: {formatted}"
    );

    unsafe { flight_clear_log_serializers(state_ptr) };
    assert_eq!(
        probe.releases.load(Ordering::SeqCst),
        2,
        "clearing releases the serializer once"
    );

    unsafe {
        flight_register_log_serializer(
            state_ptr,
            c"token".as_ptr(),
            Some(mask_secret),
            ctx,
            Some(release),
        )
    };
    unsafe { flight_free_log_state_ref(state_ptr.cast()) };
    assert_eq!(
        probe.releases.load(Ordering::SeqCst),
        3,
        "freeing the state releases its serializer once"
    );
    assert_eq!(probe.calls.load(Ordering::SeqCst), 1);
}
