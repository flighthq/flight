use std::ffi::c_void;
use std::sync::Mutex;
use std::sync::atomic::{AtomicUsize, Ordering};

use super::*;

#[derive(Default)]
struct Provider {
    pending_write: Mutex<Option<usize>>,
    releases: AtomicUsize,
    written: Mutex<Vec<u8>>,
}

extern "C" fn read_text_now(
    _ctx: *mut c_void,
    signal: *const flight_sdk::AbortSignal,
    completion: *mut FfiFileDialogTextCompletion,
) {
    assert!(signal.is_null());
    assert!(unsafe { flight_complete_file_dialog_read_text(completion, c"hello".as_ptr()) });
}

extern "C" fn read_binary_fails(
    _ctx: *mut c_void,
    _signal: *const flight_sdk::AbortSignal,
    completion: *mut FfiFileDialogBytesCompletion,
) {
    assert!(unsafe { flight_fail_file_dialog_read_binary(completion, c"denied".as_ptr()) });
}

// Keeps the completion and settles it later, as an asynchronous provider would.
extern "C" fn write_binary_later(
    ctx: *mut c_void,
    bytes: *const u8,
    len: usize,
    _signal: *const flight_sdk::AbortSignal,
    completion: *mut FfiFileDialogWriteCompletion,
) {
    let provider = unsafe { &*(ctx.cast::<Provider>()) };
    *provider.written.lock().unwrap() = unsafe { std::slice::from_raw_parts(bytes, len) }.to_vec();
    *provider.pending_write.lock().unwrap() = Some(completion as usize);
}

extern "C" fn write_text_abandons(
    _ctx: *mut c_void,
    _text: *const u8,
    _len: usize,
    _signal: *const flight_sdk::AbortSignal,
    completion: *mut FfiFileDialogWriteCompletion,
) {
    unsafe { flight_free_file_dialog_write_completion(completion) };
}

extern "C" fn release(ctx: *mut c_void) {
    let provider = unsafe { &*(ctx.cast::<Provider>()) };
    provider.releases.fetch_add(1, Ordering::SeqCst);
}

#[test]
fn c_supplied_dialog_operations_settle_their_futures() {
    let provider = Provider::default();
    let ctx = std::ptr::from_ref(&provider).cast_mut().cast::<c_void>();
    let operations = unsafe { flight_create_file_dialog_handle_operations() };
    assert!(!unsafe {
        flight_set_file_dialog_handle_operations_read_text(operations, None, ctx, Some(release))
    });
    assert!(unsafe {
        flight_set_file_dialog_handle_operations_read_text(
            operations,
            Some(read_text_now),
            ctx,
            Some(release),
        )
    });
    assert!(unsafe {
        flight_set_file_dialog_handle_operations_read_binary(
            operations,
            Some(read_binary_fails),
            ctx,
            Some(release),
        )
    });
    assert!(unsafe {
        flight_set_file_dialog_handle_operations_write_binary(
            operations,
            Some(write_binary_later),
            ctx,
            Some(release),
        )
    });
    assert!(unsafe {
        flight_set_file_dialog_handle_operations_write_text(
            operations,
            Some(write_text_abandons),
            ctx,
            Some(release),
        )
    });

    {
        let record = unsafe { &*operations };
        let text = futures::executor::block_on((record.read_text.as_ref().unwrap())(None));
        assert_eq!(text.unwrap(), Some("hello".to_string()));
        let failed = futures::executor::block_on((record.read_binary.as_ref().unwrap())(None));
        assert_eq!(failed.unwrap_err().message, "denied");
        let abandoned =
            futures::executor::block_on((record.write_text.as_ref().unwrap())("x", None));
        assert!(abandoned.is_err());

        let write = (record.write_binary.as_ref().unwrap())(b"abc", None);
        let completion = provider.pending_write.lock().unwrap().take().unwrap();
        assert_eq!(*provider.written.lock().unwrap(), b"abc".to_vec());
        let settler = std::thread::spawn(move || {
            let completion = completion as *mut FfiFileDialogWriteCompletion;
            assert!(unsafe { flight_complete_file_dialog_write(completion, true) });
        });
        assert!(futures::executor::block_on(write).unwrap());
        settler.join().unwrap();
    }
    assert_eq!(provider.releases.load(Ordering::SeqCst), 0);

    let handle = unsafe {
        flight_create_file_dialog_handle(
            0,
            c"notes.txt".as_ptr(),
            std::ptr::null(),
            operations.cast(),
        )
    };
    assert!(!handle.is_null());
    unsafe {
        drop(Box::from_raw(
            handle.cast::<flight_sdk::Ref<flight_sdk::FileDialogHandle>>(),
        ))
    };
    assert_eq!(
        provider.releases.load(Ordering::SeqCst),
        4,
        "each operation releases its context once"
    );
    assert!(!unsafe {
        flight_complete_file_dialog_read_text(std::ptr::null_mut(), std::ptr::null())
    });
}
