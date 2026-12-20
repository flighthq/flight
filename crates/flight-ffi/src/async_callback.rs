// Drives a provider future across the C ABI without an executor. The future is polled inline on the
// calling thread; a future that is already resolved completes its callback before the FFI function
// returns. A pending future is re-polled on whichever thread wakes its `Waker` (the host provider
// that settles it), so the callback runs on that thread. Flight's provider futures are runtime-
// agnostic `Pin<Box<dyn Future + Send>>` values, so no host runtime is required beyond the provider
// eventually waking the future it returned.
use std::any::Any;
use std::future::Future;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::pin::Pin;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::task::{Context, Poll, Wake, Waker};

#[cfg(test)]
mod tests {
    use std::future::{Future, ready};

    use crate::host_loan_test_support::HostLoanForTest;
    use std::pin::Pin;
    use std::sync::mpsc::channel;
    use std::sync::{Arc, Mutex};
    use std::task::{Context, Poll, Waker};

    use super::*;

    // A provider-shaped future settled later by whoever holds the shared slot.
    struct Deferred {
        slot: Arc<Mutex<(Option<u32>, Option<Waker>)>>,
    }

    impl Future for Deferred {
        type Output = u32;

        fn poll(self: Pin<&mut Self>, context: &mut Context<'_>) -> Poll<u32> {
            let mut slot = self.slot.lock().unwrap();
            if let Some(value) = slot.0.take() {
                return Poll::Ready(value);
            }
            slot.1 = Some(context.waker().clone());
            return Poll::Pending;
        }
    }

    fn block_on<F: Future>(future: F) -> F::Output {
        let mut future = Box::pin(future);
        let mut context = Context::from_waker(Waker::noop());
        loop {
            if let Poll::Ready(value) = future.as_mut().poll(&mut context) {
                return value;
            }
        }
    }

    fn take_c_string(text: *mut std::ffi::c_char) -> String {
        assert!(!text.is_null());
        return unsafe { std::ffi::CString::from_raw(text) }
            .into_string()
            .unwrap();
    }

    mod drive_ffi_async {
        use super::*;

        #[test]
        fn completes_a_ready_future_before_returning() {
            let done = Arc::new(Mutex::new(None));
            let sink = Arc::clone(&done);
            drive_ffi_async(Box::pin(async move {
                *sink.lock().unwrap() = Some(ready(7u32).await);
            }));
            assert_eq!(*done.lock().unwrap(), Some(7));
        }

        #[test]
        fn completes_a_pending_future_on_the_waking_thread() {
            let slot = Arc::new(Mutex::new((None, None)));
            let future = Deferred {
                slot: Arc::clone(&slot),
            };
            let (sender, receiver) = channel();
            drive_ffi_async(Box::pin(async move {
                let value = future.await;
                sender.send((value, std::thread::current().id())).unwrap();
            }));
            assert!(receiver.try_recv().is_err());
            let settler = std::thread::spawn(move || {
                let waker = {
                    let mut slot = slot.lock().unwrap();
                    slot.0 = Some(42);
                    slot.1.take().unwrap()
                };
                waker.wake();
                return std::thread::current().id();
            });
            let settler_id = settler.join().unwrap();
            let (value, completed_on) = receiver.recv().unwrap();
            assert_eq!(value, 42);
            assert_eq!(completed_on, settler_id);
        }
    }

    // What one `complete_fn` call delivered to its `complete_ctx`.
    struct Completion {
        calls: u32,
        value: *mut std::ffi::c_void,
        error: *mut std::ffi::c_char,
    }

    extern "C" fn record_completion<T>(
        ctx: *mut std::ffi::c_void,
        value: *mut T,
        error: *mut std::ffi::c_char,
    ) {
        let completion = unsafe { &mut *(ctx as *mut Completion) };
        completion.calls += 1;
        completion.value = value as *mut std::ffi::c_void;
        completion.error = error;
    }

    fn completion() -> Completion {
        return Completion {
            calls: 0,
            value: std::ptr::null_mut(),
            error: std::ptr::null_mut(),
        };
    }

    fn completion_ctx(completion: &mut Completion) -> *mut std::ffi::c_void {
        return completion as *mut Completion as *mut std::ffi::c_void;
    }

    fn file_bytes() -> Box<[u8]> {
        return vec![10u8, 20, 30, 40, 50].into_boxed_slice();
    }

    // A file system whose binary reads answer `file_bytes()` (or the requested range of it), except
    // for `/missing` (absent) and `/panic` (the provider panics before returning a future).
    fn binary_host() -> flight_sdk::HostFileSystemCapability {
        return flight_sdk::HostFileSystemCapability {
            provider: Arc::new(()),
            append_text_file: None,
            can_access_file: None,
            copy: None,
            directory_exists: None,
            file_exists: None,
            get_file_system_usage: None,
            make_directory: None,
            open_file_read_stream: None,
            open_file_write_stream: None,
            read_binary_file: Some(Arc::new(|path, _signal| {
                if path == "/panic" {
                    flight_sdk::throw_type_error("provider failed");
                }
                let bytes = (path != "/missing").then(file_bytes);
                return Box::pin(ready(Ok(bytes)));
            })),
            read_binary_file_range: Some(Arc::new(|_path, offset, length, _signal| {
                let bytes = file_bytes()[offset..offset + length]
                    .to_vec()
                    .into_boxed_slice();
                return Box::pin(ready(Ok(Some(bytes))));
            })),
            read_directory: None,
            read_directory_recursive: None,
            read_text_file: None,
            remove_directory: None,
            remove_file: None,
            rename: None,
            stat_file: None,
            write_binary_file: None,
            write_file_atomic: None,
            write_text_file: None,
        };
    }

    // Reads a delivered `Box<[u8]>` result through the generated len/get helpers, then frees it.
    fn take_bytes<T>(
        result: *mut std::ffi::c_void,
        len: unsafe extern "C" fn(*const std::ffi::c_void) -> usize,
        get: unsafe extern "C" fn(*const std::ffi::c_void, usize) -> *const u8,
        free: unsafe extern "C" fn(*mut T),
    ) -> Vec<u8> {
        assert!(!result.is_null());
        let count = unsafe { len(result) };
        assert!(unsafe { get(result, count) }.is_null());
        let base = unsafe { get(result, 0) };
        let bytes = unsafe { std::slice::from_raw_parts(base, count) }.to_vec();
        unsafe { free(result.cast()) };
        return bytes;
    }

    // How a test font host's futures settle.
    #[derive(Clone, Copy)]
    enum FontHostAnswer {
        Fulfil,
        Reject,
        // Never settles and drops its waker, as a host that discards a pending operation does.
        Discard,
    }

    fn font_host(answer: FontHostAnswer) -> flight_sdk::HostFontLoadingCapability {
        fn settle<T: Send + 'static>(
            answer: FontHostAnswer,
            value: T,
        ) -> Pin<Box<dyn Future<Output = Result<T, flight_sdk::Unknown>> + Send>> {
            return match answer {
                FontHostAnswer::Fulfil => Box::pin(ready(Ok(value))),
                FontHostAnswer::Reject => {
                    let reason: flight_sdk::Unknown = Some(Arc::new("no such face".to_string()));
                    Box::pin(ready(Err(reason)))
                }
                FontHostAnswer::Discard => Box::pin(std::future::pending()),
            };
        }
        return flight_sdk::HostFontLoadingCapability {
            add_font_face: Arc::new(|_face| {}),
            check_font_face: Arc::new(|_font| false),
            create_font_face: Arc::new(|_family, _source| unreachable!("no test creates a face")),
            load_font_face: Arc::new(move |_face| settle(answer, ())),
            load_font_faces: Arc::new(move |_font| settle(answer, Vec::new())),
            provider: Arc::new(()),
            when_ready: Arc::new(move || settle(answer, ())),
        };
    }

    // Lends a fresh named resource to one load call and reports what its completion delivered.
    fn load_by_name(
        host: Option<&flight_sdk::HostFontLoadingCapability>,
    ) -> (*mut flight_sdk::FontResource, Completion) {
        let out = unsafe { crate::flight_create_font_resource() };
        let family = std::ffi::CString::new("Synthetic").unwrap();
        assert!(unsafe { crate::flight_set_font_resource_family(out, family.as_ptr()) });
        let mut done = completion();
        let host = host.map_or(std::ptr::null(), |host| host.lend_for_test());
        unsafe {
            crate::flight_load_font_resource_from_name(
                host,
                out,
                Some(record_completion::<flight_sdk::FontResource>),
                completion_ctx(&mut done),
            );
        }
        return (out, done);
    }

    mod flight_load_font_resource_from_name {
        use super::*;

        #[test]
        fn hands_the_lent_out_back_when_the_load_fulfils() {
            let host = font_host(FontHostAnswer::Fulfil);
            let (out, done) = load_by_name(Some(&host));
            assert_eq!(done.calls, 1);
            assert_eq!(done.value, out as *mut std::ffi::c_void);
            assert!(done.error.is_null());
            unsafe { crate::flight_free_font_resource(out) };
        }

        #[test]
        fn hands_the_lent_out_back_with_the_reason_when_the_load_rejects() {
            let host = font_host(FontHostAnswer::Reject);
            let (out, done) = load_by_name(Some(&host));
            assert_eq!(done.calls, 1);
            assert_eq!(done.value, out as *mut std::ffi::c_void);
            assert_eq!(take_c_string(done.error), "no such face");
            unsafe { crate::flight_free_font_resource(out) };
        }

        #[test]
        fn completes_once_with_the_lent_out_when_the_host_discards_the_load() {
            let host = font_host(FontHostAnswer::Discard);
            let (out, done) = load_by_name(Some(&host));
            assert_eq!(done.calls, 1);
            assert_eq!(done.value, out as *mut std::ffi::c_void);
            assert_eq!(
                take_c_string(done.error),
                "the operation was dropped before it settled"
            );
            unsafe { crate::flight_free_font_resource(out) };
        }

        #[test]
        fn refuses_a_null_host_without_touching_out() {
            let (out, done) = load_by_name(None);
            assert_eq!(done.calls, 1);
            assert!(done.value.is_null());
            assert_eq!(take_c_string(done.error), "invalid argument");
            unsafe { crate::flight_free_font_resource(out) };
        }
    }

    // What one unit `complete_fn` call delivered.
    struct ReadyCompletion {
        calls: u32,
        value: bool,
        error: *mut std::ffi::c_char,
    }

    extern "C" fn record_ready(
        ctx: *mut std::ffi::c_void,
        value: bool,
        error: *mut std::ffi::c_char,
    ) {
        let completion = unsafe { &mut *(ctx as *mut ReadyCompletion) };
        completion.calls += 1;
        completion.value = value;
        completion.error = error;
    }

    fn when_ready(host: &flight_sdk::HostFontLoadingCapability) -> ReadyCompletion {
        let mut done = ReadyCompletion {
            calls: 0,
            value: true,
            error: std::ptr::null_mut(),
        };
        unsafe {
            crate::flight_when_fonts_ready(
                host.lend_for_test(),
                Some(record_ready),
                &mut done as *mut ReadyCompletion as *mut std::ffi::c_void,
            );
        }
        return done;
    }

    mod flight_when_fonts_ready {
        use super::*;

        #[test]
        fn completes_true_without_an_error_when_the_host_is_ready() {
            let done = when_ready(&font_host(FontHostAnswer::Fulfil));
            assert_eq!(done.calls, 1);
            assert!(done.value);
            assert!(done.error.is_null());
        }

        #[test]
        fn completes_false_with_the_reason_when_readiness_rejects() {
            let done = when_ready(&font_host(FontHostAnswer::Reject));
            assert_eq!(done.calls, 1);
            assert!(!done.value);
            assert_eq!(take_c_string(done.error), "no such face");
        }

        #[test]
        fn completes_false_once_when_the_host_discards_the_wait() {
            let done = when_ready(&font_host(FontHostAnswer::Discard));
            assert_eq!(done.calls, 1);
            assert!(!done.value);
            assert_eq!(
                take_c_string(done.error),
                "the operation was dropped before it settled"
            );
        }
    }

    // An `async fn` lowered through owned captures: the future owns every argument, so a caller
    // may release its own copies as soon as the call returns; the completion runs exactly once.
    mod flight_write_clipboard_text {
        use super::*;

        struct BoolCompletion {
            calls: u32,
            value: bool,
            error: *mut std::ffi::c_char,
        }

        extern "C" fn record_bool(
            ctx: *mut std::ffi::c_void,
            value: bool,
            error: *mut std::ffi::c_char,
        ) {
            let completion = unsafe { &mut *(ctx as *mut BoolCompletion) };
            completion.calls += 1;
            completion.value = value;
            completion.error = error;
        }

        // A text capability whose write is settled later through `slot`, recording what it was given.
        fn deferred_text_host(
            written: Arc<Mutex<Vec<String>>>,
            slot: Arc<Mutex<(Option<u32>, Option<Waker>)>>,
        ) -> flight_sdk::HostClipboardTextCapability {
            let unused = || -> flight_sdk::ClipboardBoolFuture { Box::pin(ready(Ok(false))) };
            return flight_sdk::HostClipboardTextCapability {
                clear: Arc::new(unused),
                has_text: Arc::new(unused),
                read_text: Arc::new(|| {
                    Box::pin(ready(Err(flight_sdk::FlightError {
                        kind: flight_sdk::FlightErrorKind::TypeError,
                        message: "denied".to_string(),
                    })))
                }),
                write_text: Arc::new(move |text| {
                    written.lock().unwrap().push(text);
                    let future = Deferred {
                        slot: Arc::clone(&slot),
                    };
                    Box::pin(async move { Ok(future.await == 1) })
                }),
            };
        }

        #[test]
        fn completes_once_after_the_caller_released_its_arguments() {
            let written = Arc::new(Mutex::new(Vec::new()));
            let slot = Arc::new(Mutex::new((None, None)));
            let host = Box::new(deferred_text_host(Arc::clone(&written), Arc::clone(&slot)));
            let mut completion = BoolCompletion {
                calls: 0,
                value: false,
                error: std::ptr::null_mut(),
            };
            let text = std::ffi::CString::new("copied").unwrap();
            unsafe {
                crate::flight_write_clipboard_text(
                    host.lend_for_test(),
                    text.as_ptr(),
                    Some(record_bool),
                    &mut completion as *mut BoolCompletion as *mut std::ffi::c_void,
                );
            }
            // The pending future owns its own clone of the capability and the text.
            drop(text);
            drop(host);
            assert_eq!(completion.calls, 0);
            let waker = {
                let mut slot = slot.lock().unwrap();
                slot.0 = Some(1);
                slot.1.take().unwrap()
            };
            waker.wake();
            assert_eq!(completion.calls, 1);
            assert!(completion.value);
            assert!(completion.error.is_null());
            assert_eq!(*written.lock().unwrap(), ["copied"]);
        }

        #[test]
        fn refuses_invalid_text_and_a_null_completion_without_calling_the_host() {
            let written = Arc::new(Mutex::new(Vec::new()));
            let slot = Arc::new(Mutex::new((None, None)));
            let host = deferred_text_host(Arc::clone(&written), slot);
            let mut completion = BoolCompletion {
                calls: 0,
                value: true,
                error: std::ptr::null_mut(),
            };
            let invalid: [std::ffi::c_char; 2] = [-1i8 as std::ffi::c_char, 0];
            unsafe {
                crate::flight_write_clipboard_text(
                    host.lend_for_test(),
                    invalid.as_ptr(),
                    Some(record_bool),
                    &mut completion as *mut BoolCompletion as *mut std::ffi::c_void,
                );
            }
            assert_eq!(completion.calls, 1);
            assert!(!completion.value);
            assert_eq!(take_c_string(completion.error), "invalid argument");
            let text = std::ffi::CString::new("ignored").unwrap();
            unsafe {
                crate::flight_write_clipboard_text(
                    host.lend_for_test(),
                    text.as_ptr(),
                    None,
                    std::ptr::null_mut(),
                );
            }
            assert!(written.lock().unwrap().is_empty());
        }

        #[test]
        fn completes_a_rejection_with_its_error_and_no_value() {
            let host = deferred_text_host(
                Arc::new(Mutex::new(Vec::new())),
                Arc::new(Mutex::new((None, None))),
            );
            let mut completion = completion();
            unsafe {
                crate::flight_read_clipboard_text(
                    host.lend_for_test(),
                    Some(record_completion::<std::ffi::c_char>),
                    completion_ctx(&mut completion),
                );
            }
            assert_eq!(completion.calls, 1);
            assert!(completion.value.is_null());
            assert_eq!(take_c_string(completion.error), "TypeError: denied");
        }
    }

    mod flight_read_binary_file {
        use super::*;

        #[test]
        fn completes_a_construction_panic_once_with_its_error() {
            let host = binary_host();
            let mut completion = completion();
            unsafe {
                crate::flight_read_binary_file(
                    host.lend_for_test(),
                    c"/panic".as_ptr(),
                    std::ptr::null(),
                    Some(record_completion),
                    completion_ctx(&mut completion),
                );
            }
            assert_eq!(completion.calls, 1);
            assert!(completion.value.is_null());
            assert_eq!(
                take_c_string(completion.error),
                "TypeError: provider failed"
            );
        }

        #[test]
        fn delivers_a_null_result_for_an_absent_file() {
            let host = binary_host();
            let mut completion = completion();
            unsafe {
                crate::flight_read_binary_file(
                    host.lend_for_test(),
                    c"/missing".as_ptr(),
                    std::ptr::null(),
                    Some(record_completion),
                    completion_ctx(&mut completion),
                );
            }
            assert_eq!(completion.calls, 1);
            assert!(completion.value.is_null());
            assert!(completion.error.is_null());
            assert_eq!(
                unsafe { crate::flight_read_binary_file_result_len(completion.value) },
                0
            );
        }

        #[test]
        fn delivers_bytes_readable_through_the_result_helpers() {
            let host = binary_host();
            let mut completion = completion();
            unsafe {
                crate::flight_read_binary_file(
                    host.lend_for_test(),
                    c"/a".as_ptr(),
                    std::ptr::null(),
                    Some(record_completion),
                    completion_ctx(&mut completion),
                );
            }
            assert_eq!(completion.calls, 1);
            assert!(completion.error.is_null());
            let bytes = take_bytes(
                completion.value,
                crate::flight_read_binary_file_result_len,
                crate::flight_read_binary_file_result_get,
                crate::flight_read_binary_file_result_free,
            );
            assert_eq!(bytes, [10, 20, 30, 40, 50]);
        }
    }

    mod flight_read_binary_file_range {
        use super::*;

        #[test]
        fn delivers_the_requested_range() {
            let host = binary_host();
            let mut completion = completion();
            unsafe {
                crate::flight_read_binary_file_range(
                    host.lend_for_test(),
                    c"/a".as_ptr(),
                    1,
                    3,
                    std::ptr::null(),
                    Some(record_completion),
                    completion_ctx(&mut completion),
                );
            }
            assert_eq!(completion.calls, 1);
            assert!(completion.error.is_null());
            let bytes = take_bytes(
                completion.value,
                crate::flight_read_binary_file_range_result_len,
                crate::flight_read_binary_file_range_result_get,
                crate::flight_read_binary_file_range_result_free,
            );
            assert_eq!(bytes, [20, 30, 40]);
        }
    }

    mod flight_read_dialog_handle_binary_file {
        use super::*;

        #[test]
        fn reads_a_path_backed_handle_through_the_host() {
            let host = binary_host();
            let handle = flight_sdk::create_file_dialog_handle(
                flight_sdk::FileDialogHandleKind::File,
                "a",
                Some("/a"),
                None,
            );
            let mut completion = completion();
            unsafe {
                crate::flight_read_dialog_handle_binary_file(
                    host.lend_for_test(),
                    &handle as *const flight_sdk::Ref<flight_sdk::FileDialogHandle>
                        as *const std::ffi::c_void,
                    std::ptr::null(),
                    Some(record_completion),
                    completion_ctx(&mut completion),
                );
            }
            assert_eq!(completion.calls, 1);
            assert!(completion.error.is_null());
            let bytes = take_bytes(
                completion.value,
                crate::flight_read_dialog_handle_binary_file_result_len,
                crate::flight_read_dialog_handle_binary_file_result_get,
                crate::flight_read_dialog_handle_binary_file_result_free,
            );
            assert_eq!(bytes, file_bytes().to_vec());
        }
    }

    mod flight_set_tray_icon_context_menu {
        use super::*;

        #[test]
        fn completes_an_invalid_ref_slice_once_with_its_error() {
            let host = flight_sdk::HostTrayMenuCapability {
                provider: Arc::new(()),
                set: Arc::new(|_tray, _items| {
                    unreachable!("an invalid slice never reaches the host")
                }),
            };
            let tray: flight_sdk::Ref<flight_sdk::TrayIcon> =
                Arc::new(std::sync::RwLock::new(flight_sdk::allocate_entity()));
            let mut completion = completion();
            completion.value = std::ptr::dangling_mut::<u8>() as *mut std::ffi::c_void;
            // A null element array that claims two items: the Ref-slice binding asserts on it.
            unsafe {
                crate::flight_set_tray_icon_context_menu(
                    &host,
                    &tray as *const flight_sdk::Ref<flight_sdk::TrayIcon>
                        as *const std::ffi::c_void,
                    std::ptr::null(),
                    2,
                    Some(record_completion),
                    completion_ctx(&mut completion),
                );
            }
            assert_eq!(completion.calls, 1);
            assert!(completion.value.is_null());
            assert!(!completion.error.is_null());
            assert_eq!(
                take_c_string(completion.error),
                "null Ref slice must have length zero"
            );
        }
    }

    mod get_ffi_async_error_string {
        use super::*;

        #[test]
        fn formats_kind_and_message() {
            let error = flight_sdk::FlightError {
                kind: flight_sdk::FlightErrorKind::NotSupportedError,
                message: "no host".to_string(),
            };
            assert_eq!(
                take_c_string(get_ffi_async_error_string(&error)),
                "NotSupportedError: no host"
            );
        }
    }

    mod settle_ffi_async {
        use super::*;

        fn settle_panic(raise: impl FnOnce() + Send + 'static) -> String {
            let future = async move {
                raise();
                return 0u32;
            };
            let Err(error) = block_on(settle_ffi_async(future)) else {
                panic!("a panicking future settles as an error");
            };
            return take_c_string(error);
        }

        #[test]
        fn passes_a_settled_output_through() {
            assert_eq!(block_on(settle_ffi_async(ready(5u32))).ok(), Some(5));
        }

        #[test]
        fn settles_a_typed_panic_as_its_error_string() {
            let text = settle_panic(|| flight_sdk::throw_type_error("bad path"));
            assert_eq!(text, "TypeError: bad path");
        }

        #[test]
        fn settles_a_thrown_abort_reason_as_its_string() {
            let text = settle_panic(|| {
                let reason: flight_sdk::Unknown = Some(Arc::new("aborted".to_string()));
                std::panic::panic_any(reason);
            });
            assert_eq!(text, "aborted");
        }

        #[test]
        fn settles_a_message_panic_as_its_text() {
            assert_eq!(settle_panic(|| panic!("broken host")), "broken host");
        }
    }
}

/// The caller's opaque `complete_ctx`, carried into the task. The caller owns it and guarantees it
/// stays valid, and is safe to hand to the callback from the waking thread, until the callback runs.
#[derive(Clone, Copy)]
pub(crate) struct FfiAsyncContext(pub(crate) *mut std::ffi::c_void);

/// A caller-owned `out` record an async wrapper writes through until its completion hands the same
/// pointer back. The wrapper never frees it: the caller keeps ownership and lends it for the call.
pub(crate) struct FfiAsyncOut<T>(pub(crate) *mut T);

impl<T> Clone for FfiAsyncOut<T> {
    fn clone(&self) -> Self {
        return *self;
    }
}

impl<T> Copy for FfiAsyncOut<T> {}

// SAFETY: the caller lends `out` to the operation alone until the completion returns it, so only
// the task that owns this pointer reads or writes the record, on whichever thread polls it.
unsafe impl<T: Send> Send for FfiAsyncOut<T> {}

// A call (not a field read) so an `async move` block captures the whole Send wrapper.
pub(crate) fn get_ffi_async_out<T>(out: &FfiAsyncOut<T>) -> *mut T {
    return out.0;
}

/// Completes an async wrapper's callback if its task is dropped before it settles, as happens when
/// a host drops the waker of a future that never resolves. `disarm` after the regular completion.
pub(crate) struct FfiCompletionGuard<F: FnOnce()>(Option<F>);

impl<F: FnOnce()> FfiCompletionGuard<F> {
    pub(crate) fn new(on_drop: F) -> Self {
        return Self(Some(on_drop));
    }

    pub(crate) fn disarm(mut self) {
        self.0 = None;
    }
}

impl<F: FnOnce()> Drop for FfiCompletionGuard<F> {
    fn drop(&mut self) {
        if let Some(on_drop) = self.0.take() {
            on_drop();
        }
    }
}

// The error a completion reports when its operation was dropped before it settled.
pub(crate) fn get_ffi_async_dropped_string() -> *mut std::ffi::c_char {
    return into_ffi_async_c_string("the operation was dropped before it settled".to_string());
}

struct FfiAsyncTask {
    future: Mutex<Option<Pin<Box<dyn Future<Output = ()> + Send>>>>,
    // Set by a wake that found the task mid-poll, so the polling thread polls again instead of the
    // wake being lost.
    notified: AtomicBool,
}

/// Starts `task` and keeps it alive until it completes; the task owns its own completion callback.
pub(crate) fn drive_ffi_async(task: Pin<Box<dyn Future<Output = ()> + Send>>) {
    let task = Arc::new(FfiAsyncTask {
        future: Mutex::new(Some(task)),
        notified: AtomicBool::new(false),
    });
    poll_ffi_async_task(&task);
}

// A call (not a field read) so an `async move` block captures the whole Send wrapper.
pub(crate) fn get_ffi_async_context(context: &FfiAsyncContext) -> *mut std::ffi::c_void {
    return context.0;
}

/// A rejected provider future as an owned C string in the JS `String(error)` shape
/// (`"TypeError: message"`), released with `flight_free_string`.
pub(crate) fn get_ffi_async_error_string<E: FfiAsyncRejection>(error: &E) -> *mut std::ffi::c_char {
    return into_ffi_async_c_string(flight_sdk::unknown_to_js_string(&error.to_unknown()));
}

/// The rejection types an async completion reports as its error string.
pub(crate) trait FfiAsyncRejection {
    fn to_unknown(&self) -> flight_sdk::Unknown;
}

impl FfiAsyncRejection for flight_sdk::FlightError {
    fn to_unknown(&self) -> flight_sdk::Unknown {
        return Some(Arc::new(self.clone()));
    }
}

impl FfiAsyncRejection for flight_sdk::Unknown {
    fn to_unknown(&self) -> flight_sdk::Unknown {
        return self.clone();
    }
}

// The error an async wrapper completes with when it refuses an argument before starting.
pub(crate) fn get_ffi_async_refusal_string() -> *mut std::ffi::c_char {
    return into_ffi_async_c_string("invalid argument".to_string());
}

pub(crate) fn get_ffi_async_panic_string(payload: Box<dyn Any + Send>) -> *mut std::ffi::c_char {
    // A thrown `Unknown` (an abort reason) is the rejection value itself; message panics carry text.
    let payload = match payload.downcast::<flight_sdk::Unknown>() {
        Ok(reason) => return into_ffi_async_c_string(flight_sdk::unknown_to_js_string(&reason)),
        Err(payload) => payload,
    };
    let payload = match payload.downcast::<String>() {
        Ok(message) => return into_ffi_async_c_string(*message),
        Err(payload) => payload,
    };
    if let Some(message) = payload.downcast_ref::<&'static str>() {
        return into_ffi_async_c_string((*message).to_string());
    }
    let error = flight_sdk::unknown_from_panic(payload);
    return into_ffi_async_c_string(flight_sdk::unknown_to_js_string(&error));
}

fn into_ffi_async_c_string(text: String) -> *mut std::ffi::c_char {
    return std::ffi::CString::new(text).unwrap_or_default().into_raw();
}

fn poll_ffi_async_task(task: &Arc<FfiAsyncTask>) {
    // A wake publishes `notified` before contending for the lock: either it wins the lock and
    // polls, or the current poller observes the flag after releasing the lock and polls again.
    task.notified.store(true, Ordering::SeqCst);
    loop {
        let Ok(mut slot) = task.future.try_lock() else {
            return;
        };
        task.notified.store(false, Ordering::SeqCst);
        if let Some(future) = slot.as_mut() {
            let waker = Waker::from(Arc::clone(task));
            let mut context = Context::from_waker(&waker);
            if let Poll::Ready(()) = future.as_mut().poll(&mut context) {
                *slot = None;
            }
        }
        let finished = slot.is_none();
        drop(slot);
        if finished || !task.notified.load(Ordering::SeqCst) {
            return;
        }
    }
}

/// Runs a native window host's keep-awake operation after its creator-thread loan was resolved.
#[cfg(any(feature = "host-sdl", feature = "host-winit"))]
pub(crate) fn set_ffi_native_display_keep_awake(
    capability: &flight_sdk::HostPowerKeepAwakeCapability,
    enabled: bool,
) -> bool {
    return catch_unwind(AssertUnwindSafe(|| {
        let mut context = Context::from_waker(Waker::noop());
        if enabled {
            let mut result = flight_sdk::acquire_power_keep_awake(capability, None);
            return matches!(
                result.as_mut().poll(&mut context),
                Poll::Ready(result) if result.reason == flight_sdk::PowerKeepAwakeAcquireReason::Ok
            );
        }
        let mut result = flight_sdk::release_power_keep_awake(capability);
        return matches!(
            result.as_mut().poll(&mut context),
            Poll::Ready(result) if matches!(
                result.reason,
                flight_sdk::PowerKeepAwakeReleaseReason::Ok
                    | flight_sdk::PowerKeepAwakeReleaseReason::Inactive
            )
        );
    }))
    .unwrap_or(false);
}

/// `future` with a panic raised while polling it (Flight's typed-panic rejection, such as an
/// aborted signal) settled as an owned error string instead of unwinding through `extern "C"`.
pub(crate) fn settle_ffi_async<F: Future>(
    future: F,
) -> impl Future<Output = Result<F::Output, *mut std::ffi::c_char>> {
    let mut future = Box::pin(future);
    return std::future::poll_fn(move |context| {
        return match catch_unwind(AssertUnwindSafe(|| future.as_mut().poll(context))) {
            Ok(Poll::Ready(output)) => Poll::Ready(Ok(output)),
            Ok(Poll::Pending) => Poll::Pending,
            Err(payload) => Poll::Ready(Err(get_ffi_async_panic_string(payload))),
        };
    });
}

// SAFETY: the pointer is never dereferenced here; it is only passed back to the caller's callback,
// under the caller's own thread-safety contract for `complete_ctx`.
unsafe impl Send for FfiAsyncContext {}

impl Wake for FfiAsyncTask {
    fn wake(self: Arc<Self>) {
        poll_ffi_async_task(&self);
    }

    fn wake_by_ref(self: &Arc<Self>) {
        poll_ffi_async_task(self);
    }
}

// The request owns the future or its untaken answer. A poll never parks the caller or spawns
// an executor. The host pump settles the provider and the next explicit poll observes it.
#[cfg(feature = "host-sdl-services")]
pub(crate) enum DialogRequest<T> {
    Pending(flight_sdk::DialogProviderFuture<T>),
    Ready(T),
    Failed(std::ffi::CString),
    Taken,
}

#[cfg(feature = "host-sdl-services")]
impl<T> DialogRequest<T> {
    pub(crate) fn poll(&mut self) -> i32 {
        if let Self::Pending(future) = self {
            let mut context = Context::from_waker(Waker::noop());
            let error = match catch_unwind(AssertUnwindSafe(|| future.as_mut().poll(&mut context)))
            {
                Ok(Poll::Pending) => return 0,
                Ok(Poll::Ready(Ok(value))) => {
                    *self = Self::Ready(value);
                    return 1;
                }
                Ok(Poll::Ready(Err(error))) => get_ffi_async_error_string(&error),
                Err(payload) => get_ffi_async_panic_string(payload),
            };
            // Both helpers return ownership via CString::into_raw.
            *self = Self::Failed(unsafe { std::ffi::CString::from_raw(error) });
        }
        match self {
            Self::Pending(_) => 0,
            Self::Ready(_) => 1,
            Self::Failed(_) => 2,
            Self::Taken => 3,
        }
    }

    pub(crate) fn take_result(&mut self) -> *mut T {
        if matches!(self, Self::Ready(_)) {
            if let Self::Ready(value) = std::mem::replace(self, Self::Taken) {
                return Box::into_raw(Box::new(value));
            }
        }
        std::ptr::null_mut()
    }

    pub(crate) fn take_error(&mut self) -> *mut std::ffi::c_char {
        if matches!(self, Self::Failed(_)) {
            if let Self::Failed(error) = std::mem::replace(self, Self::Taken) {
                return error.into_raw();
            }
        }
        std::ptr::null_mut()
    }
}

#[cfg(all(test, feature = "host-sdl-services"))]
mod dialog_request_tests {
    use super::DialogRequest;

    #[test]
    fn pending_can_be_abandoned_and_rejection_can_only_be_taken_once() {
        let mut pending = DialogRequest::<bool>::Pending(Box::pin(std::future::pending()));
        assert_eq!(pending.poll(), 0);
        assert!(pending.take_result().is_null());
        drop(pending);

        let mut failed = DialogRequest::<bool>::Pending(Box::pin(async {
            Err(flight_sdk::FlightError {
                kind: flight_sdk::entity::contract::FlightErrorKind::Error,
                message: "picker refused".to_string(),
            })
        }));
        assert_eq!(failed.poll(), 2);
        assert!(failed.take_result().is_null());
        assert_eq!(failed.poll(), 2);
        let error = failed.take_error();
        assert!(!error.is_null());
        let error = unsafe { std::ffi::CString::from_raw(error) };
        assert!(error.to_string_lossy().contains("picker refused"));
        assert_eq!(failed.poll(), 3);
        assert!(failed.take_error().is_null());
    }
}
