use std::ffi::c_void;
use std::sync::atomic::{AtomicUsize, Ordering};

use super::*;

struct Probe {
    calls: AtomicUsize,
    lent_lists: AtomicUsize,
    releases: AtomicUsize,
}

// A header-only `.skel` declaring `version`: magic, the length-prefixed version string, padding.
fn spine_binary_header(version: &str) -> Vec<u8> {
    let mut bytes = vec![0x8a, 0xd7, 0xc5, 0x11, 0x20, 0xe3, 0x33, 0x57];
    bytes.push((version.len() + 1) as u8);
    bytes.extend(version.bytes());
    bytes.extend([0; 4]);
    return bytes;
}

// Sees the caller's earlier diagnostics through the lent list, appends one by handing the list to
// the built-in parser with unreadable bytes, then answers with an empty import.
extern "C" fn import_empty(
    ctx: *mut c_void,
    bytes: *const u8,
    bytes_len: usize,
    diagnostics: *mut FfiImportDiagnosticList,
) -> *mut flight_sdk::Skeleton2DImport {
    let probe = unsafe { &*(ctx.cast::<Probe>()) };
    probe.calls.fetch_add(1, Ordering::SeqCst);
    assert!(!bytes.is_null() && bytes_len > 8);
    if !diagnostics.is_null() {
        probe.lent_lists.fetch_add(1, Ordering::SeqCst);
        assert_eq!(
            unsafe { flight_get_import_diagnostic_list_length(diagnostics) },
            1
        );
        let unreadable = [1_u8, 2, 3];
        let refused = unsafe {
            flight_parse_spine_skeleton_binary(unreadable.as_ptr(), unreadable.len(), diagnostics)
        };
        assert!(refused.is_null());
        assert_eq!(
            unsafe { flight_get_import_diagnostic_list_length(diagnostics) },
            2
        );
    }
    return Box::into_raw(Box::new(flight_sdk::Skeleton2DImport {
        animations: Vec::new(),
        skeleton: flight_sdk::create_skeleton_2d(Vec::new()),
    }));
}

extern "C" fn refuse(
    ctx: *mut c_void,
    _bytes: *const u8,
    _bytes_len: usize,
    _diagnostics: *mut FfiImportDiagnosticList,
) -> *mut flight_sdk::Skeleton2DImport {
    let probe = unsafe { &*(ctx.cast::<Probe>()) };
    probe.calls.fetch_add(1, Ordering::SeqCst);
    return std::ptr::null_mut();
}

extern "C" fn release(ctx: *mut c_void) {
    let probe = unsafe { &*(ctx.cast::<Probe>()) };
    probe.releases.fetch_add(1, Ordering::SeqCst);
}

#[test]
fn c_spine_binary_parser_borrows_the_callers_diagnostics_and_releases_once() {
    // The registry is process-wide, so this test owns a layout key no other test registers.
    let probe: &'static Probe = Box::leak(Box::new(Probe {
        calls: AtomicUsize::new(0),
        lent_lists: AtomicUsize::new(0),
        releases: AtomicUsize::new(0),
    }));
    let ctx = std::ptr::from_ref(probe).cast_mut().cast::<c_void>();
    let bytes = spine_binary_header("8.6.1");

    unsafe {
        flight_register_spine_skeleton_binary_parser(c"8.6".as_ptr(), None, ctx, Some(release))
    };
    unsafe {
        flight_register_spine_skeleton_binary_parser(
            std::ptr::null(),
            Some(import_empty),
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
        flight_register_spine_skeleton_binary_parser(
            c"8.6.0".as_ptr(),
            Some(import_empty),
            ctx,
            Some(release),
        )
    };
    let mut diagnostics = vec![flight_sdk::ImportDiagnostic {
        detail: None,
        kind: "earlier".to_string(),
        origin: "test".to_string(),
        severity: flight_sdk::ImportDiagnosticSeverity::Skip,
    }];
    let parsed = flight_sdk::parse_spine_skeleton_binary_versioned(&bytes, Some(&mut diagnostics));
    assert!(parsed.is_some());
    assert_eq!(
        diagnostics.len(),
        2,
        "the lent list's entries move back to the caller"
    );
    assert_eq!(diagnostics[0].kind, "earlier");
    assert_eq!(diagnostics[1].kind, "spine.binary-header-unreadable");
    assert_eq!(probe.lent_lists.load(Ordering::SeqCst), 1);
    assert!(flight_sdk::parse_spine_skeleton_binary_versioned(&bytes, None).is_some());
    assert_eq!(
        probe.lent_lists.load(Ordering::SeqCst),
        1,
        "no list is lent when none is collected"
    );

    unsafe {
        flight_register_spine_skeleton_binary_parser(
            c"8.6".as_ptr(),
            Some(refuse),
            ctx,
            Some(release),
        )
    };
    assert_eq!(
        probe.releases.load(Ordering::SeqCst),
        1,
        "replacing a parser releases it once"
    );
    assert!(flight_sdk::parse_spine_skeleton_binary_versioned(&bytes, None).is_none());
    assert_eq!(probe.calls.load(Ordering::SeqCst), 3);
}
