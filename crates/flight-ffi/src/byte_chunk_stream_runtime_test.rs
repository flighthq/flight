use std::ffi::c_void;
use std::sync::atomic::{AtomicUsize, Ordering};

use futures::StreamExt;

use super::*;

struct Source {
    chunks: Vec<&'static [u8]>,
    fail_at_end: bool,
    pulls: AtomicUsize,
    releases: AtomicUsize,
}

extern "C" fn next_chunk(
    ctx: *mut c_void,
    buffer: *mut u8,
    capacity: usize,
    out_len: *mut usize,
) -> i32 {
    let source = unsafe { &*(ctx.cast::<Source>()) };
    let index = source.pulls.fetch_add(1, Ordering::SeqCst);
    let Some(chunk) = source.chunks.get(index) else {
        return if source.fail_at_end { -1 } else { 0 };
    };
    assert!(chunk.len() <= capacity);
    unsafe {
        std::ptr::copy_nonoverlapping(chunk.as_ptr(), buffer, chunk.len());
        *out_len = chunk.len();
    }
    return 1;
}

extern "C" fn release(ctx: *mut c_void) {
    let source = unsafe { &*(ctx.cast::<Source>()) };
    source.releases.fetch_add(1, Ordering::SeqCst);
}

fn source(fail_at_end: bool) -> Source {
    return Source {
        chunks: vec![b"ab", b"", b"cde"],
        fail_at_end,
        pulls: AtomicUsize::new(0),
        releases: AtomicUsize::new(0),
    };
}

fn collect(source: &Source) -> Vec<Result<Vec<u8>, ()>> {
    let ctx = std::ptr::from_ref(source).cast_mut().cast::<c_void>();
    let stream = unsafe { flight_create_byte_chunk_stream(Some(next_chunk), ctx, Some(release)) };
    assert!(!stream.is_null());
    let stream = *unsafe { Box::from_raw(stream) };
    let items = futures::executor::block_on(stream.collect::<Vec<_>>());
    return items
        .into_iter()
        .map(|item| item.map(|chunk| chunk.to_vec()).map_err(|_| ()))
        .collect();
}

#[test]
fn c_pulled_chunks_end_or_fail_once_and_release_on_drop() {
    let ended = source(false);
    assert_eq!(
        collect(&ended),
        vec![Ok(b"ab".to_vec()), Ok(Vec::new()), Ok(b"cde".to_vec())]
    );
    assert_eq!(
        ended.pulls.load(Ordering::SeqCst),
        4,
        "the end is pulled once and never again"
    );
    assert_eq!(ended.releases.load(Ordering::SeqCst), 1);

    let failed = source(true);
    assert_eq!(
        collect(&failed),
        vec![
            Ok(b"ab".to_vec()),
            Ok(Vec::new()),
            Ok(b"cde".to_vec()),
            Err(())
        ]
    );
    assert_eq!(
        failed.pulls.load(Ordering::SeqCst),
        4,
        "an error item ends the stream"
    );
    assert_eq!(failed.releases.load(Ordering::SeqCst), 1);

    let unused = source(false);
    let ctx = std::ptr::from_ref(&unused).cast_mut().cast::<c_void>();
    assert!(unsafe { flight_create_byte_chunk_stream(None, ctx, Some(release)) }.is_null());
    let stream = unsafe { flight_create_byte_chunk_stream(Some(next_chunk), ctx, Some(release)) };
    unsafe { flight_free_byte_chunk_stream(stream) };
    assert_eq!(unused.pulls.load(Ordering::SeqCst), 0);
    assert_eq!(unused.releases.load(Ordering::SeqCst), 1);
}

extern "C" fn record_completion(ctx: *mut c_void, ok: bool, error: *mut std::ffi::c_char) {
    let completed = unsafe { &*(ctx.cast::<AtomicUsize>()) };
    assert!(!ok);
    assert!(!error.is_null(), "a refused call reports why");
    unsafe { flight_free_string(error) };
    completed.fetch_add(1, Ordering::SeqCst);
}

#[test]
fn write_binary_file_chunks_refuses_a_null_stream_through_its_completion() {
    let completed = AtomicUsize::new(0);
    let ctx = std::ptr::from_ref(&completed).cast_mut().cast::<c_void>();
    unsafe {
        flight_write_binary_file_chunks(
            std::ptr::null(),
            c"out.bin".as_ptr(),
            std::ptr::null_mut(),
            std::ptr::null(),
            Some(record_completion),
            ctx,
        )
    };
    assert_eq!(completed.load(Ordering::SeqCst), 1);
}
