use std::ffi::{CStr, c_void};
use std::sync::atomic::{AtomicUsize, Ordering};

use super::*;

struct Probe {
    census_calls: AtomicUsize,
    detect_calls: AtomicUsize,
    releases: AtomicUsize,
}

// The analyzer claims any document whose JSON text names an `acmeRig` field.
extern "C" fn detect_acme(ctx: *mut c_void, record: *const serde_json::Value) -> bool {
    let probe = unsafe { &*(ctx.cast::<Probe>()) };
    probe.detect_calls.fetch_add(1, Ordering::SeqCst);
    let text = unsafe { flight_get_json_value_text(record) };
    let claimed = unsafe { CStr::from_ptr(text) }
        .to_str()
        .unwrap()
        .contains("\"acmeRig\"");
    unsafe { flight_free_string(text) };
    return claimed;
}

extern "C" fn census_acme(
    ctx: *mut c_void,
    record: *const serde_json::Value,
    counts: *mut FfiStringCountMap,
) {
    let probe = unsafe { &*(ctx.cast::<Probe>()) };
    probe.census_calls.fetch_add(1, Ordering::SeqCst);
    assert!(!record.is_null());
    assert_eq!(unsafe { flight_get_string_count_map_length(counts) }, 0);
    assert!(unsafe { flight_set_string_count_map_value(counts, c"bones".as_ptr(), 2) });
    assert!(unsafe { flight_set_string_count_map_value(counts, c"bones".as_ptr(), 3) });
    assert!(!unsafe { flight_set_string_count_map_value(counts, std::ptr::null(), 1) });
}

extern "C" fn release(ctx: *mut c_void) {
    let probe = unsafe { &*(ctx.cast::<Probe>()) };
    probe.releases.fetch_add(1, Ordering::SeqCst);
}

#[test]
fn c_analyzer_detects_and_counts_its_format_and_releases_each_context_once() {
    // The analyzer registry is process-wide, so this test owns a format no other test registers.
    let probe: &'static Probe = Box::leak(Box::new(Probe {
        census_calls: AtomicUsize::new(0),
        detect_calls: AtomicUsize::new(0),
        releases: AtomicUsize::new(0),
    }));
    let ctx = std::ptr::from_ref(probe).cast_mut().cast::<c_void>();
    let format = c"acme-rig".as_ptr();

    unsafe {
        flight_register_skeleton_2d_json_analyzer(
            format,
            Some(detect_acme),
            ctx,
            Some(release),
            None,
            ctx,
            Some(release),
        )
    };
    assert_eq!(
        probe.releases.load(Ordering::SeqCst),
        0,
        "a refused registration retains nothing"
    );

    unsafe {
        flight_register_skeleton_2d_json_analyzer(
            format,
            Some(detect_acme),
            ctx,
            Some(release),
            Some(census_acme),
            ctx,
            Some(release),
        )
    };
    let analysis = flight_sdk::analyze_skeleton_2d_json(r#"{"acmeRig":{"bones":[1,2,3]}}"#)
        .expect("the C analyzer claims its document");
    assert_eq!(analysis.format, "acme-rig");
    assert_eq!(analysis.counts.get("bones"), Some(&3));
    assert_eq!(probe.census_calls.load(Ordering::SeqCst), 1);
    assert!(flight_sdk::analyze_skeleton_2d_json(r#"{"other":true}"#).is_none());
    assert_eq!(
        probe.census_calls.load(Ordering::SeqCst),
        1,
        "an unclaimed document is never counted"
    );
    assert!(probe.detect_calls.load(Ordering::SeqCst) >= 2);

    assert!(unsafe { flight_unregister_skeleton_2d_json_analyzer(format) });
    assert_eq!(
        probe.releases.load(Ordering::SeqCst),
        2,
        "each context is released once"
    );
    assert!(flight_sdk::analyze_skeleton_2d_json(r#"{"acmeRig":{}}"#).is_none());
}
