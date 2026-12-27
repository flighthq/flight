//! The audio resource records C builds and the external-reference fetch it implements.
//!
//! A candidate URL list and a reference list cross as arrays of record handles (see
//! `HANDLE_SLICE_RECORDS`): each record holds owned strings or shared handles C cannot lay out by
//! value. An `AudioResourceFetch` is a C callback that answers asynchronously: each invocation owns
//! one completion, and settling or abandoning it wakes the SDK future the resolver awaits.

/// The `&[T]` record parameters that cross as an array of record handles, each cloned for the call.
pub const HANDLE_SLICE_RECORDS: &[&str] = &["AudioResourceReference", "AudioResourceUrl"];

pub const SOURCE: &str = r#"#[doc = "flight-ffi contract|Creates a caller-owned AudioResourceUrl candidate from a copy of url and, when not NULL, its MIME type. NULL url returns NULL."]
#[doc = "flight-ffi ownership|owned-return|flight_free_audio_resource_url|flight_sdk::AudioResourceUrl"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_create_audio_resource_url(url: *const std::ffi::c_char, type_: *const std::ffi::c_char) -> *mut flight_sdk::AudioResourceUrl {
    let Some(url) = (unsafe { ffi_c_str(url) }) else { return std::ptr::null_mut(); };
    let type_ = (!type_.is_null()).then(|| unsafe { ffi_c_str(type_) }).flatten().map(str::to_owned);
    Box::into_raw(Box::new(flight_sdk::AudioResourceUrl { url: url.to_owned(), type_ }))
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_free_audio_resource_url(source: *mut flight_sdk::AudioResourceUrl) {
    if !source.is_null() {
        unsafe { drop(Box::from_raw(source)); }
    }
}
#[doc = "flight-ffi contract|Creates a caller-owned union payload sharing an embedded reference handle, for flight_create_audio_resource_reference_from_embedded; the caller keeps and still frees its handle. NULL returns NULL."]
#[doc = "flight-ffi ownership|owned-return|flight_free_embedded_audio_resource_reference_value|flight_sdk::EmbeddedAudioResourceReferenceValue"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_create_embedded_audio_resource_reference_value(reference: *const std::ffi::c_void) -> *mut flight_sdk::EmbeddedAudioResourceReferenceValue {
    if reference.is_null() { return std::ptr::null_mut(); }
    let reference = unsafe { &*reference.cast::<flight_sdk::Ref<flight_sdk::EmbeddedAudioResourceReference>>() }.clone();
    Box::into_raw(Box::new(flight_sdk::EmbeddedAudioResourceReferenceValue { reference }))
}
#[doc = "flight-ffi contract|Creates a caller-owned union payload sharing an external reference handle, for flight_create_audio_resource_reference_from_external; the caller keeps and still frees its handle. NULL returns NULL."]
#[doc = "flight-ffi ownership|owned-return|flight_free_external_audio_resource_reference_value|flight_sdk::ExternalAudioResourceReferenceValue"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_create_external_audio_resource_reference_value(reference: *const std::ffi::c_void) -> *mut flight_sdk::ExternalAudioResourceReferenceValue {
    if reference.is_null() { return std::ptr::null_mut(); }
    let reference = unsafe { &*reference.cast::<flight_sdk::Ref<flight_sdk::ExternalAudioResourceReference>>() }.clone();
    Box::into_raw(Box::new(flight_sdk::ExternalAudioResourceReferenceValue { reference }))
}

type FfiAudioResourceFetchSlot = std::sync::Arc<std::sync::Mutex<(Option<Option<flight_sdk::Ref<flight_sdk::AudioResource>>>, Option<std::task::Waker>)>>;
/// The allocation behind one opaque audio resource fetch completion.
struct FfiAudioResourceFetchCompletion {
    slot: FfiAudioResourceFetchSlot,
}
struct FfiAudioResourceFetchFuture {
    slot: FfiAudioResourceFetchSlot,
}
impl std::future::Future for FfiAudioResourceFetchFuture {
    type Output = Option<flight_sdk::Ref<flight_sdk::AudioResource>>;
    fn poll(self: std::pin::Pin<&mut Self>, cx: &mut std::task::Context<'_>) -> std::task::Poll<Self::Output> {
        let mut slot = self.slot.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
        match slot.0.take() {
            Some(result) => std::task::Poll::Ready(result),
            None => {
                slot.1 = Some(cx.waker().clone());
                std::task::Poll::Pending
            }
        }
    }
}
fn ffi_settle_audio_resource_fetch(completion: *mut std::ffi::c_void, result: Option<flight_sdk::Ref<flight_sdk::AudioResource>>) {
    let completion = unsafe { std::sync::Arc::from_raw(completion.cast::<FfiAudioResourceFetchCompletion>()) };
    let waker = {
        let mut slot = completion.slot.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
        slot.0 = Some(result);
        slot.1.take()
    };
    if let Some(waker) = waker {
        waker.wake();
    }
}
#[doc = "flight-ffi contract|Creates a caller-owned AudioResourceFetch that resolves external audio references through C. Each resolve calls fetch_fn(ctx, reference, signal, completion) synchronously; the shared ExternalAudioResourceReference handle and the signal are borrowed only for that call. The completion is owned by the callback and must be passed to exactly one of flight_complete_audio_resource_fetch, flight_fail_audio_resource_fetch or flight_abandon_audio_resource_fetch, during the call or later on any thread. Every handle and every holder of the fetch share ctx; release, if not NULL, is called with ctx once the last of them drops. A NULL fetch_fn returns NULL and releases nothing."]
#[doc = "flight-ffi ownership|owned-return|flight_free_audio_resource_fetch|flight_sdk::AudioResourceFetch"]
#[doc = "flight-ffi lowering|context|fetch_fn|0"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_create_audio_resource_fetch(fetch_fn: Option<extern "C" fn(*mut std::ffi::c_void, *const std::ffi::c_void, *const flight_sdk::AbortSignal, *mut std::ffi::c_void)>, ctx: *mut std::ffi::c_void, release: Option<extern "C" fn(*mut std::ffi::c_void)>) -> *mut flight_sdk::AudioResourceFetch {
    let Some(fetch_fn) = fetch_fn else { return std::ptr::null_mut(); };
    let guard = FfiSignalCallbackRelease { ctx: ctx.expose_provenance(), release };
    let fetch: flight_sdk::AudioResourceFetch = std::sync::Arc::new(move |reference, signal| {
        let slot: FfiAudioResourceFetchSlot = std::sync::Arc::new(std::sync::Mutex::new((None, None)));
        let completion = std::sync::Arc::into_raw(std::sync::Arc::new(FfiAudioResourceFetchCompletion { slot: slot.clone() })).cast_mut().cast();
        fetch_fn(guard.ctx(), std::ptr::from_ref(&reference).cast(), std::ptr::from_ref(&signal), completion);
        return Box::pin(FfiAudioResourceFetchFuture { slot }) as flight_sdk::AudioResourceFuture;
    });
    Box::into_raw(Box::new(fetch))
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_free_audio_resource_fetch(fetch: *mut flight_sdk::AudioResourceFetch) {
    if !fetch.is_null() {
        unsafe { drop(Box::from_raw(fetch)); }
    }
}
#[doc = "flight-ffi contract|Settles and consumes an audio resource fetch completion with a share of resource (a Ref<AudioResource> handle); the caller keeps and still frees its handle. NULL completion or resource returns false and consumes nothing."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_complete_audio_resource_fetch(completion: *mut std::ffi::c_void, resource: *const std::ffi::c_void) -> bool {
    if completion.is_null() || resource.is_null() { return false; }
    let resource = unsafe { &*resource.cast::<flight_sdk::Ref<flight_sdk::AudioResource>>() }.clone();
    ffi_settle_audio_resource_fetch(completion, Some(resource));
    true
}
#[doc = "flight-ffi contract|Settles and consumes an audio resource fetch completion as failed: the reference records the miss. NULL returns false."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_fail_audio_resource_fetch(completion: *mut std::ffi::c_void) -> bool {
    if completion.is_null() { return false; }
    ffi_settle_audio_resource_fetch(completion, None);
    true
}
#[doc = "flight-ffi contract|Abandons an audio resource fetch: settles it as failed and consumes the completion. NULL is accepted."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_abandon_audio_resource_fetch(completion: *mut std::ffi::c_void) {
    if completion.is_null() { return; }
    ffi_settle_audio_resource_fetch(completion, None);
}
"#;
