use std::ffi::{CString, c_void};
use std::future::Future;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::task::{Context, Poll, Wake, Waker};

#[derive(Default)]
struct ImportRecord {
    calls: usize,
    releases: usize,
    source: Vec<u8>,
}

extern "C" fn z_match_document(
    context: *mut c_void,
    source: *const u8,
    source_len: usize,
    _import_context: *const flight_sdk::Scene2DDocumentImportContext,
) -> bool {
    let record = unsafe { &mut *context.cast::<ImportRecord>() };
    record.calls += 1;
    record.source = unsafe { std::slice::from_raw_parts(source, source_len) }.to_vec();
    true
}

extern "C" fn z_import_document(
    context: *mut c_void,
    source: *const u8,
    source_len: usize,
    _import_context: *const flight_sdk::Scene2DDocumentImportContext,
) -> *mut flight_sdk::Ref<flight_sdk::Scene2DDocument> {
    let record = unsafe { &mut *context.cast::<ImportRecord>() };
    record.calls += 1;
    record.source = unsafe { std::slice::from_raw_parts(source, source_len) }.to_vec();
    Box::into_raw(Box::new(flight_sdk::create_scene2d_document()))
}

extern "C" fn z_release_import(context: *mut c_void) {
    unsafe { &mut *context.cast::<ImportRecord>() }.releases += 1;
}

#[test]
fn importer_callbacks_receive_a_slice_and_release_their_contexts() {
    let registry = unsafe { crate::flight_create_scene2d_document_importer_registry() };
    let kind = CString::new("test").unwrap();
    let mut matcher = ImportRecord::default();
    let mut importer = ImportRecord::default();
    unsafe {
        crate::flight_register_scene2d_document_importer(
            registry,
            kind.as_ptr(),
            Some(z_match_document),
            (&mut matcher as *mut ImportRecord).cast(),
            Some(z_release_import),
            Some(z_import_document),
            (&mut importer as *mut ImportRecord).cast(),
            Some(z_release_import),
        );
    }
    let source = b"scene";
    let guard = flight_sdk::create_scene2d_resource_failure_guard_state();
    let document = flight_sdk::create_scene2d_document_from_bytes(
        source,
        unsafe { &*registry },
        None,
        &guard,
    );
    assert!(document.is_some());
    assert_eq!(matcher.calls, 1);
    assert_eq!(matcher.source, source);
    assert_eq!(importer.calls, 1);
    assert_eq!(importer.source, source);
    assert_eq!((matcher.releases, importer.releases), (0, 0));
    unsafe { crate::flight_free_scene2_ddocument_importer_registry(registry) };
    assert_eq!((matcher.releases, importer.releases), (1, 1));
}

#[derive(Default)]
struct FetchRecord {
    completion: *mut c_void,
    immediate: bool,
    releases: usize,
    signal_was_present: bool,
    url: Vec<u8>,
}

extern "C" fn z_fetch_document(
    context: *mut c_void,
    url: *const u8,
    url_len: usize,
    signal: *const c_void,
    _progress: *const c_void,
    completion: *mut c_void,
) {
    let record = unsafe { &mut *context.cast::<FetchRecord>() };
    record.completion = completion;
    record.signal_was_present = !signal.is_null();
    record.url = unsafe { std::slice::from_raw_parts(url, url_len) }.to_vec();
    if record.immediate {
        let bytes = b"immediate";
        assert!(unsafe {
            crate::flight_complete_scene2d_document_fetch(
                completion,
                bytes.as_ptr(),
                bytes.len(),
            )
        });
        record.completion = std::ptr::null_mut();
    }
}

extern "C" fn z_release_fetch(context: *mut c_void) {
    unsafe { &mut *context.cast::<FetchRecord>() }.releases += 1;
}

struct WakeFlag(AtomicBool);

impl Wake for WakeFlag {
    fn wake(self: Arc<Self>) {
        self.0.store(true, Ordering::SeqCst);
    }
}

fn z_poll<T>(future: &mut std::pin::Pin<Box<dyn Future<Output = T> + Send>>, flag: &Arc<WakeFlag>) -> Poll<T> {
    let waker = Waker::from(flag.clone());
    let mut context = Context::from_waker(&waker);
    return future.as_mut().poll(&mut context);
}

#[test]
fn document_fetcher_supports_immediate_and_deferred_completion() {
    let mut immediate = FetchRecord {
        immediate: true,
        ..Default::default()
    };
    let fetcher = unsafe {
        crate::flight_create_scene2d_document_fetcher(
            Some(z_fetch_document),
            (&mut immediate as *mut FetchRecord).cast(),
            Some(z_release_fetch),
        )
    };
    let signal = flight_sdk::create_abort_controller().signal;
    let mut future = unsafe { (&*fetcher)("scene.immediate".to_string(), signal, None) };
    let flag = Arc::new(WakeFlag(AtomicBool::new(false)));
    let Poll::Ready(Some(source)) = z_poll(&mut future, &flag) else {
        panic!("immediate fetch did not settle");
    };
    assert_eq!(&**source.read().unwrap(), b"immediate");
    assert_eq!(immediate.url, b"scene.immediate");
    assert!(immediate.signal_was_present);
    unsafe { crate::flight_free_scene2_ddocument_fetcher(fetcher) };
    assert_eq!(immediate.releases, 1);

    let mut deferred = FetchRecord::default();
    let fetcher = unsafe {
        crate::flight_create_scene2d_document_fetcher(
            Some(z_fetch_document),
            (&mut deferred as *mut FetchRecord).cast(),
            Some(z_release_fetch),
        )
    };
    let signal = flight_sdk::create_abort_controller().signal;
    let mut future = unsafe { (&*fetcher)("scene.deferred".to_string(), signal, None) };
    let flag = Arc::new(WakeFlag(AtomicBool::new(false)));
    assert!(matches!(z_poll(&mut future, &flag), Poll::Pending));
    let bytes = b"deferred";
    assert!(unsafe {
        crate::flight_complete_scene2d_document_fetch(
            deferred.completion,
            bytes.as_ptr(),
            bytes.len(),
        )
    });
    deferred.completion = std::ptr::null_mut();
    assert!(flag.0.load(Ordering::SeqCst));
    let Poll::Ready(Some(source)) = z_poll(&mut future, &flag) else {
        panic!("deferred fetch did not settle");
    };
    assert_eq!(&**source.read().unwrap(), bytes);
    unsafe { crate::flight_free_scene2_ddocument_fetcher(fetcher) };
    assert_eq!(deferred.releases, 1);
}

#[test]
fn scene2d_resources_output_is_valid_before_and_after_resolution() {
    let out = crate::flight_create_scene2d_resources_output();
    assert!(!out.is_null());
    assert!(unsafe { &*out }.resolved.is_empty());
    assert!(unsafe { &*out }.unresolved.is_empty());

    let document = flight_sdk::create_scene2d_document();
    let guard = flight_sdk::create_scene2d_resource_failure_guard_state();
    unsafe {
        crate::flight_resolve_scene2d_resources(
            out,
            std::ptr::from_ref(&document).cast(),
            std::ptr::null(),
            std::ptr::from_ref(&guard).cast(),
        );
    }
    assert!(Arc::ptr_eq(&unsafe { &*out }.document, &document));
    unsafe { crate::flight_free_scene2_dresources(out) };
}
