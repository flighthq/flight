use std::ffi::c_void;
use std::sync::{Arc, Mutex};

use futures::channel::oneshot;

use super::*;
use crate::host_loan_test_support::HostLoanForTest;

#[derive(Default)]
struct Completion {
    error: Mutex<Option<String>>,
    value: Mutex<Option<usize>>,
}

extern "C" fn record(ctx: *mut c_void, value: *mut c_void, error: *mut std::ffi::c_char) {
    let completion = unsafe { &*(ctx.cast::<Completion>()) };
    if !error.is_null() {
        let text = unsafe { std::ffi::CStr::from_ptr(error) }
            .to_string_lossy()
            .into_owned();
        unsafe { flight_free_string(error) };
        *completion.error.lock().unwrap() = Some(text);
    }
    *completion.value.lock().unwrap() = Some(value as usize);
}

fn image_resource() -> flight_sdk::Ref<flight_sdk::ImageResource> {
    return flight_sdk::create_image_resource(
        Arc::new(flight_sdk::HostImageSource {
            provider: Arc::new(()),
            handle: Arc::new(()),
        }),
        &flight_sdk::create_image_resolver_state(),
    );
}

// The host parks each load on a channel the test settles later, so the blob load is still in
// flight after C has released its own blob handle.
fn parked_host(
    urls: Arc<Mutex<Vec<String>>>,
    pending: Arc<Mutex<Option<oneshot::Receiver<flight_sdk::Ref<flight_sdk::ImageResource>>>>>,
) -> flight_sdk::HostImageCapability {
    return flight_sdk::HostImageCapability {
        create_image_from_bitmap: None,
        create_image_from_surface: None,
        load_image_from_url: Arc::new(move |url, _, _| {
            urls.lock().unwrap().push(url);
            let receiver = pending.lock().unwrap().take().expect("one parked load");
            return Box::pin(async move { receiver.await.expect("the test settles the load") });
        }),
        provider: Arc::new("provider"),
    };
}

#[test]
fn a_blob_load_succeeds_after_the_caller_releases_its_blob() {
    let (sender, receiver) = oneshot::channel();
    let urls = Arc::new(Mutex::new(Vec::new()));
    let host = parked_host(urls.clone(), Arc::new(Mutex::new(Some(receiver))));
    let completion = Completion::default();
    let ctx = std::ptr::from_ref(&completion).cast_mut().cast::<c_void>();

    let bytes = *b"hello";
    let blob = unsafe {
        flight_create_blob_from_bytes(c"image/png".as_ptr(), bytes.as_ptr(), bytes.len())
    };
    let weak = Arc::downgrade(unsafe { &*blob });
    unsafe {
        flight_load_image_resource_from_blob(
            host.lend_for_test(),
            blob.cast(),
            std::ptr::null(),
            Some(record),
            ctx,
        )
    };
    unsafe { flight_free_blob_ref(blob) };
    assert!(
        completion.value.lock().unwrap().is_none(),
        "the load is still parked"
    );
    assert_eq!(
        *urls.lock().unwrap(),
        vec!["data:image/png;base64,aGVsbG8=".to_string()]
    );

    let resource = image_resource();
    sender.send(resource.clone()).ok().unwrap();
    let value = completion
        .value
        .lock()
        .unwrap()
        .expect("settling the host load completes the call");
    assert!(completion.error.lock().unwrap().is_none());
    let loaded = unsafe { Box::from_raw(value as *mut flight_sdk::Ref<flight_sdk::ImageResource>) };
    assert!(Arc::ptr_eq(&loaded, &resource));
    assert!(
        weak.upgrade().is_none(),
        "the wrapper's own blob share ends with the load"
    );
}
