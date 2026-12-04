//! A C-owned thunk and its result on the SDK resource scheduler.

pub const C_HANDLES: &[(&str, &str)] = &[("FfiI32ResourceLoad", "FlightI32ResourceLoad")];

pub const SOURCE: &str = r#"
pub type FfiI32ResourceLoad = flight_sdk::Ref<flight_sdk::ResourceLoadHandle<i32>>;

fn ffi_poll_resource_load<T: Clone>(
    future: &flight_sdk::SharedFuture<flight_sdk::ResourceLoadResult<T>>,
) -> std::task::Poll<flight_sdk::ResourceLoadResult<T>> {
    // Poll a clone so the caller can read the shared result again.
    let future = std::pin::pin!((*future).clone());
    let mut context = std::task::Context::from_waker(std::task::Waker::noop());
    std::future::Future::poll(future, &mut context)
}

#[doc = "flight-ffi contract|Queues load_fn on the resource loader as an integer thunk. The host drives scheduled work and the callback returns the loaded integer. A valid request transfers context ownership to the thunk; release_fn, if supplied, runs once after the loader releases the thunk, including synchronous queue failure. NULL loader or load_fn returns NULL without taking ownership."]
#[doc = "flight-ffi ownership|owned-return|flight_free_i32_resource_load|FfiI32ResourceLoad"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_queue_i32_resource_load(loader: *const flight_sdk::Ref<flight_sdk::ResourceLoader>, load_fn: Option<extern "C" fn(*mut std::ffi::c_void) -> i32>, context: *mut std::ffi::c_void, release_fn: Option<extern "C" fn(*mut std::ffi::c_void)>) -> *mut FfiI32ResourceLoad {
    let Some(loader) = (unsafe { loader.as_ref() }) else { return std::ptr::null_mut(); };
    let Some(load_fn) = load_fn else { return std::ptr::null_mut(); };
    let owner = std::sync::Arc::new(FfiSignalCallbackRelease { ctx: context.expose_provenance(), release: release_fn });
    let input = flight_sdk::ResourceLoadInput::Thunk(flight_sdk::ResourceLoadThunk {
        load: std::sync::Arc::new(move || -> flight_sdk::ResourceLoadFuture<i32> {
            let owner = owner.clone();
            Box::pin(async move { Ok(load_fn(owner.ctx())) })
        }),
    });
    std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| flight_sdk::queue_resource_load(loader, input)))
        .map_or(std::ptr::null_mut(), |handle| Box::into_raw(Box::new(handle)))
}

#[doc = "flight-ffi contract|Polls the scheduled load. Returns 0 for pending, 1 for success, -1 for failure and -2 for a NULL handle. When result is non-NULL, success writes the integer result. Repeated polls return the same settled result."]
#[doc = "flight-ffi nullable|result"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_poll_i32_resource_load(handle: *const FfiI32ResourceLoad, result: *mut i32) -> i32 {
    let Some(handle) = (unsafe { handle.as_ref() }) else { return -2; };
    let promise = handle.read().unwrap_or_else(std::sync::PoisonError::into_inner).promise.clone();
    match ffi_poll_resource_load(&promise) {
        std::task::Poll::Pending => 0,
        std::task::Poll::Ready(Err(_)) => -1,
        std::task::Poll::Ready(Ok(value)) => {
            if let Some(result) = unsafe { result.as_mut() } {
                *result = value;
            }
            1
        }
    }
}

#[doc = "flight-ffi contract|Releases the caller's result handle. The resource loader retains its scheduled work. NULL is accepted."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_free_i32_resource_load(handle: *mut FfiI32ResourceLoad) {
    if !handle.is_null() { drop(unsafe { Box::from_raw(handle) }); }
}
"#;
