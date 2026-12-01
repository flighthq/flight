// This file is included in the feature's generated host section.
// The registry of live image codecs hosts and of the decode and encode capability groups each one
// lends to C. A host handle and a lent group handle are registry tokens (registry_tokens.rs), never
// dereferenced: a consumer such as flight_decode_image resolves a group handle to a clone of the
// group, whose slots share the host's codec closures for the length of the call. Destroying a host
// removes its handles first, so a handle used afterwards, or one forged, stale or of another family,
// resolves to nothing and the consumer returns its failure value; a closure a call already holds
// fails closed because the host is marked destroyed. Image codecs host calls may come from any
// thread: one registry lock serializes them, and a decode or encode runs on the calling thread and
// completes its callback before it returns.
pub struct FfiImageCodecsHostHandle {
    _token_only: [u8; 0],
}

struct FfiImageCodecsHostEntry {
    host: flight_host_image_codecs::ImageCodecsHost,
    decode: usize,
    encode: usize,
}

struct FfiImageCodecsHostRegistry {
    hosts: std::collections::BTreeMap<usize, FfiImageCodecsHostEntry>,
    decode: std::collections::BTreeMap<usize, flight_sdk::HostImageDecodeCapabilities>,
    encode: std::collections::BTreeMap<usize, flight_sdk::HostImageEncodeCapabilities>,
}

static FFI_IMAGE_CODECS_HOSTS: std::sync::Mutex<FfiImageCodecsHostRegistry> =
    std::sync::Mutex::new(FfiImageCodecsHostRegistry {
        hosts: std::collections::BTreeMap::new(),
        decode: std::collections::BTreeMap::new(),
        encode: std::collections::BTreeMap::new(),
    });

// A critical section only inserts, removes or reads plain values and clones, so a lock poisoned by a
// contained panic still guards a consistent registry and is recovered.
fn ffi_image_codecs_hosts() -> std::sync::MutexGuard<'static, FfiImageCodecsHostRegistry> {
    return FFI_IMAGE_CODECS_HOSTS
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
}

// Runs `body` with the live host `host` names, under the registry lock and inside a panic boundary;
// `None` for NULL, a handle of another family, a handle no live host holds, or a contained panic.
fn ffi_with_image_codecs_host<R>(
    host: *mut FfiImageCodecsHostHandle,
    body: impl FnOnce(&FfiImageCodecsHostEntry) -> R,
) -> Option<R> {
    let token = host.addr();
    if !ffi_is_registry_token(token, FFI_IMAGE_CODECS_HOST_TOKEN_TAG) {
        return None;
    }
    let registry = ffi_image_codecs_hosts();
    let entry = registry.hosts.get(&token)?;
    return std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| body(entry))).ok();
}

fn ffi_resolve_image_codecs_lent_decode(
    handle: *const flight_sdk::HostImageDecodeCapabilities,
) -> Option<flight_sdk::HostImageDecodeCapabilities> {
    let token = handle.addr();
    if !ffi_is_registry_token(token, FFI_IMAGE_CODECS_DECODE_TOKEN_TAG) {
        return None;
    }
    return ffi_image_codecs_hosts().decode.get(&token).cloned();
}

fn ffi_resolve_image_codecs_lent_encode(
    handle: *const flight_sdk::HostImageEncodeCapabilities,
) -> Option<flight_sdk::HostImageEncodeCapabilities> {
    let token = handle.addr();
    if !ffi_is_registry_token(token, FFI_IMAGE_CODECS_ENCODE_TOKEN_TAG) {
        return None;
    }
    return ffi_image_codecs_hosts().encode.get(&token).cloned();
}

fn ffi_image_codecs_owned_c_string(text: &str) -> *mut std::ffi::c_char {
    return std::ffi::CString::new(text.replace('\0', ""))
        .map_or(std::ptr::null_mut(), std::ffi::CString::into_raw);
}

#[doc = "flight-ffi section|FLIGHT_HOST_IMAGE_CODECS"]
#[doc = "flight-ffi contract|Creates a native PNG and JPEG codec host (options NULL takes flight_create_image_codecs_host_options defaults) and returns an owned opaque host; release it with flight_destroy_image_codecs_host. options is borrowed for this call only. Creation performs no native or process-global initialization; it returns NULL only when the handle sequence is exhausted or the host panics. The handle is a registry token, never a pointer to memory: a destroyed, unknown, forged or other-family handle makes every host call fail closed. Image codecs host calls may come from any thread: one registry lock serializes them, and a decode or encode runs on the calling thread and completes its callback before it returns."]
#[doc = "flight-ffi ownership|owned-return|flight_destroy_image_codecs_host|FfiImageCodecsHostHandle"]
#[doc = "flight-ffi nullable|options"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_create_image_codecs_host(
    options: *const flight_host_image_codecs::ImageCodecsHostOptions,
) -> *mut FfiImageCodecsHostHandle {
    let options = unsafe { options.as_ref() }.cloned();
    let Ok(mut host) = std::panic::catch_unwind(|| {
        flight_host_image_codecs::create_image_codecs_host(options.as_ref())
    }) else {
        return std::ptr::null_mut();
    };
    let decode = flight_host_image_codecs::get_image_codecs_host_decode_capabilities(&host).clone();
    let encode = flight_host_image_codecs::get_image_codecs_host_encode_capabilities(&host).clone();
    let (Some(token), Some(decode_token), Some(encode_token)) = (
        ffi_mint_registry_token(FFI_IMAGE_CODECS_HOST_TOKEN_TAG),
        ffi_mint_registry_token(FFI_IMAGE_CODECS_DECODE_TOKEN_TAG),
        ffi_mint_registry_token(FFI_IMAGE_CODECS_ENCODE_TOKEN_TAG),
    ) else {
        let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            flight_host_image_codecs::destroy_image_codecs_host(&mut host);
        }));
        return std::ptr::null_mut();
    };
    let mut registry = ffi_image_codecs_hosts();
    registry.decode.insert(decode_token, decode);
    registry.encode.insert(encode_token, encode);
    registry.hosts.insert(
        token,
        FfiImageCodecsHostEntry {
            host,
            decode: decode_token,
            encode: encode_token,
        },
    );
    return std::ptr::without_provenance_mut(token);
}

#[doc = "flight-ffi section|FLIGHT_HOST_IMAGE_CODECS"]
#[doc = "flight-ffi contract|Returns owned default image codecs host options: 64 MiB encoded input and output, 16384 pixels per dimension and 64 million decoded pixels. Set fields with the flight_set_image_codecs_host_options_* accessors."]
#[doc = "flight-ffi ownership|owned-return|flight_free_image_codecs_host_options|flight_host_image_codecs::ImageCodecsHostOptions"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_create_image_codecs_host_options()
-> *mut flight_host_image_codecs::ImageCodecsHostOptions {
    return Box::into_raw(Box::new(
        flight_host_image_codecs::create_image_codecs_host_options(),
    ));
}

#[doc = "flight-ffi section|FLIGHT_HOST_IMAGE_CODECS"]
#[doc = "flight-ffi contract|Destroys the host now. Its handles stop resolving first, so a lent decode or encode group used afterwards makes its consumer return its failure value; a codec closure a call already holds fails closed. NULL, a destroyed, unknown or foreign handle is a no-op, so destroying twice is safe. A Rust panic inside the host is contained."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_destroy_image_codecs_host(host: *mut FfiImageCodecsHostHandle) {
    let token = host.addr();
    if !ffi_is_registry_token(token, FFI_IMAGE_CODECS_HOST_TOKEN_TAG) {
        return;
    }
    let mut entry = {
        let mut registry = ffi_image_codecs_hosts();
        let Some(entry) = registry.hosts.remove(&token) else {
            return;
        };
        registry.decode.remove(&entry.decode);
        registry.encode.remove(&entry.encode);
        entry
    };
    let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        flight_host_image_codecs::destroy_image_codecs_host(&mut entry.host);
    }));
}

#[doc = "flight-ffi section|FLIGHT_HOST_IMAGE_CODECS"]
#[doc = "flight-ffi contract|Re-runs the bounded decode of len bytes as mime_type (UTF-8) with options (NULL for none) and returns an owned explanation: Ready when the decode succeeds, or why flight_decode_image on this host's decode group would fail. Nothing is retained. Returns NULL for a destroyed, unknown or foreign host, NULL bytes with a nonzero len, NULL or invalid UTF-8 mime_type, or a contained panic."]
#[doc = "flight-ffi ownership|owned-return|flight_free_image_codecs_host_operation_explanation|flight_host_image_codecs::ImageCodecsHostOperationExplanation"]
#[doc = "flight-ffi nullable|options"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_explain_image_codecs_host_decode(
    host: *mut FfiImageCodecsHostHandle,
    bytes: *const u8,
    len: usize,
    mime_type: *const std::ffi::c_char,
    options: *const flight_sdk::ImageDecodeOptions,
) -> *mut flight_host_image_codecs::ImageCodecsHostOperationExplanation {
    if bytes.is_null() && len != 0 {
        return std::ptr::null_mut();
    }
    let Some(mime_type) = (unsafe { ffi_c_str(mime_type) }) else {
        return std::ptr::null_mut();
    };
    let bytes = unsafe { ffi_slice_from_raw_parts(bytes, len) };
    let options = unsafe { options.as_ref() };
    return ffi_with_image_codecs_host(host, |entry| {
        flight_host_image_codecs::explain_image_codecs_host_decode(
            &entry.host,
            bytes,
            mime_type,
            options,
        )
    })
    .map_or(std::ptr::null_mut(), |explanation| {
        Box::into_raw(Box::new(explanation))
    });
}

#[doc = "flight-ffi section|FLIGHT_HOST_IMAGE_CODECS"]
#[doc = "flight-ffi contract|Re-runs the bounded encode of image as mime_type (UTF-8) with options (NULL for none) and returns an owned explanation: Ready when the encode succeeds, or why flight_encode_image on this host's encode group would fail. image is borrowed for this call only and nothing is retained. Returns NULL for a destroyed, unknown or foreign host, NULL image, NULL or invalid UTF-8 mime_type, or a contained panic."]
#[doc = "flight-ffi ownership|owned-return|flight_free_image_codecs_host_operation_explanation|flight_host_image_codecs::ImageCodecsHostOperationExplanation"]
#[doc = "flight-ffi nullable|options"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_explain_image_codecs_host_encode(
    host: *mut FfiImageCodecsHostHandle,
    image: *const flight_sdk::DecodedImage,
    mime_type: *const std::ffi::c_char,
    options: *const flight_sdk::ImageEncodeOptions,
) -> *mut flight_host_image_codecs::ImageCodecsHostOperationExplanation {
    let Some(image) = (unsafe { image.as_ref() }) else {
        return std::ptr::null_mut();
    };
    let Some(mime_type) = (unsafe { ffi_c_str(mime_type) }) else {
        return std::ptr::null_mut();
    };
    let options = unsafe { options.as_ref() };
    return ffi_with_image_codecs_host(host, |entry| {
        flight_host_image_codecs::explain_image_codecs_host_encode(
            &entry.host,
            image,
            mime_type,
            options,
        )
    })
    .map_or(std::ptr::null_mut(), |explanation| {
        Box::into_raw(Box::new(explanation))
    });
}

#[doc = "flight-ffi section|FLIGHT_HOST_IMAGE_CODECS"]
#[doc = "flight-ffi contract|Releases an owned image codecs host operation explanation. NULL is a no-op."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_free_image_codecs_host_operation_explanation(
    ptr: *mut flight_host_image_codecs::ImageCodecsHostOperationExplanation,
) {
    if !ptr.is_null() {
        unsafe {
            drop(Box::from_raw(ptr));
        }
    }
}

#[doc = "flight-ffi section|FLIGHT_HOST_IMAGE_CODECS"]
#[doc = "flight-ffi contract|Releases owned image codecs host options. NULL is a no-op."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_free_image_codecs_host_options(
    ptr: *mut flight_host_image_codecs::ImageCodecsHostOptions,
) {
    if !ptr.is_null() {
        unsafe {
            drop(Box::from_raw(ptr));
        }
    }
}

#[doc = "flight-ffi section|FLIGHT_HOST_IMAGE_CODECS"]
#[doc = "flight-ffi contract|Lends the host's decode capability group: the HostImageDecodeCapabilities flight_decode_image, flight_decode_image_premultiplied and every other image decode consumer take, with its PNG and JPEG slots filled. Every call on a live host returns the same handle. The handle is a registry token, never a pointer: consumers resolve it to the group the live host still holds, and after flight_destroy_image_codecs_host, or for a forged, stale or other-family handle, they return their failure value without decoding. Returns NULL for a destroyed, unknown or foreign host."]
#[doc = "flight-ffi ownership|borrowed|the host is not destroyed; flight_destroy_image_codecs_host frees it"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_get_image_codecs_host_decode_capabilities(
    host: *mut FfiImageCodecsHostHandle,
) -> *const flight_sdk::HostImageDecodeCapabilities {
    return ffi_with_image_codecs_host(host, |entry| entry.decode)
        .map_or(std::ptr::null(), std::ptr::without_provenance);
}

#[doc = "flight-ffi section|FLIGHT_HOST_IMAGE_CODECS"]
#[doc = "flight-ffi contract|Lends the host's encode capability group: the HostImageEncodeCapabilities flight_encode_image takes, with its PNG and JPEG slots filled. Every call on a live host returns the same handle. The handle is a registry token, never a pointer: consumers resolve it to the group the live host still holds, and after flight_destroy_image_codecs_host, or for a forged, stale or other-family handle, they return their failure value without encoding. Returns NULL for a destroyed, unknown or foreign host."]
#[doc = "flight-ffi ownership|borrowed|the host is not destroyed; flight_destroy_image_codecs_host frees it"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_get_image_codecs_host_encode_capabilities(
    host: *mut FfiImageCodecsHostHandle,
) -> *const flight_sdk::HostImageEncodeCapabilities {
    return ffi_with_image_codecs_host(host, |entry| entry.encode)
        .map_or(std::ptr::null(), std::ptr::without_provenance);
}

#[doc = "flight-ffi section|FLIGHT_HOST_IMAGE_CODECS"]
#[doc = "flight-ffi contract|Returns an owned copy of the explanation message (empty for Ready), or NULL for NULL."]
#[doc = "flight-ffi ownership|owned-return|flight_free_string|std::ffi::c_char"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_get_image_codecs_host_operation_explanation_message(
    ptr: *const flight_host_image_codecs::ImageCodecsHostOperationExplanation,
) -> *mut std::ffi::c_char {
    return unsafe { ptr.as_ref() }.map_or(std::ptr::null_mut(), |explanation| {
        ffi_image_codecs_owned_c_string(&explanation.message)
    });
}

#[doc = "flight-ffi section|FLIGHT_HOST_IMAGE_CODECS"]
#[doc = "flight-ffi contract|Returns why the explained operation would fail: 0 Ready, 1 Destroyed, 2 UnsupportedMimeType, 3 FormatUnavailable, 4 MalformedInput, 5 InputTooLarge, 6 InvalidQuality, 7 InvalidDimensions, 8 PixelLengthMismatch, 9 ResourceLimitExceeded, 10 UnsupportedPixelFormat, 11 EncodeFailed, 12 OutputTooLarge; 4294967295 for NULL."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_get_image_codecs_host_operation_explanation_reason(
    ptr: *const flight_host_image_codecs::ImageCodecsHostOperationExplanation,
) -> u32 {
    return unsafe { ptr.as_ref() }.map_or(u32::MAX, |explanation| explanation.reason as u32);
}

#[doc = "flight-ffi section|FLIGHT_HOST_IMAGE_CODECS"]
#[doc = "flight-ffi contract|Returns the encoded input and output byte limit, or 0 for NULL."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_get_image_codecs_host_options_max_encoded_bytes(
    ptr: *const flight_host_image_codecs::ImageCodecsHostOptions,
) -> usize {
    return unsafe { ptr.as_ref() }.map_or(0, |options| options.max_encoded_bytes);
}

#[doc = "flight-ffi section|FLIGHT_HOST_IMAGE_CODECS"]
#[doc = "flight-ffi contract|Returns the decoded height limit in pixels, or 0 for NULL."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_get_image_codecs_host_options_max_height(
    ptr: *const flight_host_image_codecs::ImageCodecsHostOptions,
) -> usize {
    return unsafe { ptr.as_ref() }.map_or(0, |options| options.max_height);
}

#[doc = "flight-ffi section|FLIGHT_HOST_IMAGE_CODECS"]
#[doc = "flight-ffi contract|Returns the decoded pixel count limit, or 0 for NULL."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_get_image_codecs_host_options_max_pixels(
    ptr: *const flight_host_image_codecs::ImageCodecsHostOptions,
) -> usize {
    return unsafe { ptr.as_ref() }.map_or(0, |options| options.max_pixels);
}

#[doc = "flight-ffi section|FLIGHT_HOST_IMAGE_CODECS"]
#[doc = "flight-ffi contract|Returns the decoded width limit in pixels, or 0 for NULL."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_get_image_codecs_host_options_max_width(
    ptr: *const flight_host_image_codecs::ImageCodecsHostOptions,
) -> usize {
    return unsafe { ptr.as_ref() }.map_or(0, |options| options.max_width);
}

#[doc = "flight-ffi section|FLIGHT_HOST_IMAGE_CODECS"]
#[doc = "flight-ffi contract|Returns whether host no longer names a live host: true after flight_destroy_image_codecs_host, and for NULL, unknown or foreign handles."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_is_image_codecs_host_destroyed(
    host: *mut FfiImageCodecsHostHandle,
) -> bool {
    return ffi_with_image_codecs_host(host, |entry| {
        flight_host_image_codecs::is_image_codecs_host_destroyed(&entry.host)
    })
    .unwrap_or(true);
}

#[doc = "flight-ffi section|FLIGHT_HOST_IMAGE_CODECS"]
#[doc = "flight-ffi contract|Sets the encoded input and output byte limit and returns the value set; NULL returns 0 and sets nothing."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_set_image_codecs_host_options_max_encoded_bytes(
    ptr: *mut flight_host_image_codecs::ImageCodecsHostOptions,
    value: usize,
) -> usize {
    let Some(options) = (unsafe { ptr.as_mut() }) else {
        return 0;
    };
    options.max_encoded_bytes = value;
    return value;
}

#[doc = "flight-ffi section|FLIGHT_HOST_IMAGE_CODECS"]
#[doc = "flight-ffi contract|Sets the decoded height limit in pixels and returns the value set; NULL returns 0 and sets nothing."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_set_image_codecs_host_options_max_height(
    ptr: *mut flight_host_image_codecs::ImageCodecsHostOptions,
    value: usize,
) -> usize {
    let Some(options) = (unsafe { ptr.as_mut() }) else {
        return 0;
    };
    options.max_height = value;
    return value;
}

#[doc = "flight-ffi section|FLIGHT_HOST_IMAGE_CODECS"]
#[doc = "flight-ffi contract|Sets the decoded pixel count limit and returns the value set; NULL returns 0 and sets nothing."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_set_image_codecs_host_options_max_pixels(
    ptr: *mut flight_host_image_codecs::ImageCodecsHostOptions,
    value: usize,
) -> usize {
    let Some(options) = (unsafe { ptr.as_mut() }) else {
        return 0;
    };
    options.max_pixels = value;
    return value;
}

#[doc = "flight-ffi section|FLIGHT_HOST_IMAGE_CODECS"]
#[doc = "flight-ffi contract|Sets the decoded width limit in pixels and returns the value set; NULL returns 0 and sets nothing."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_set_image_codecs_host_options_max_width(
    ptr: *mut flight_host_image_codecs::ImageCodecsHostOptions,
    value: usize,
) -> usize {
    let Some(options) = (unsafe { ptr.as_mut() }) else {
        return 0;
    };
    options.max_width = value;
    return value;
}
