// This file is included in the feature's generated host section. Host and capability handles are
// registry tokens, never dereferenced. Consumers clone the live carrier for one call; host
// destruction removes the loan token before invalidating callbacks and releasing every session.
pub struct FfiGlVideoHostHandle {
    _token_only: [u8; 0],
}

struct FfiGlVideoHostEntry {
    capability: usize,
    host: flight_host_video_gl::GlVideoHost,
}

struct FfiGlVideoHostRegistry {
    capabilities: std::collections::BTreeMap<usize, flight_sdk::HostVideoCapability>,
    hosts: std::collections::BTreeMap<usize, FfiGlVideoHostEntry>,
}

static FFI_GL_VIDEO_HOSTS: std::sync::Mutex<FfiGlVideoHostRegistry> =
    std::sync::Mutex::new(FfiGlVideoHostRegistry {
        capabilities: std::collections::BTreeMap::new(),
        hosts: std::collections::BTreeMap::new(),
    });

fn ffi_gl_video_hosts() -> std::sync::MutexGuard<'static, FfiGlVideoHostRegistry> {
    return FFI_GL_VIDEO_HOSTS
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
}

fn ffi_with_gl_video_host<R>(
    host: *mut FfiGlVideoHostHandle,
    body: impl FnOnce(&FfiGlVideoHostEntry) -> R,
) -> Option<R> {
    let token = host.addr();
    if !ffi_is_registry_token(token, FFI_GL_VIDEO_HOST_TOKEN_TAG) {
        return None;
    }
    let registry = ffi_gl_video_hosts();
    let entry = registry.hosts.get(&token)?;
    return std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| body(entry))).ok();
}

fn ffi_resolve_gl_video_lent_capability(
    handle: *const flight_sdk::HostVideoCapability,
) -> Option<flight_sdk::HostVideoCapability> {
    let token = handle.addr();
    if !ffi_is_registry_token(token, FFI_GL_VIDEO_CAPABILITY_TOKEN_TAG) {
        return None;
    }
    return ffi_gl_video_hosts().capabilities.get(&token).cloned();
}

// Mints the owner's handle and capability loan and registers both; on token exhaustion the owner is
// destroyed and NULL returned.
fn ffi_register_gl_video_host(
    mut host: flight_host_video_gl::GlVideoHost,
) -> *mut FfiGlVideoHostHandle {
    let capability = flight_host_video_gl::get_gl_video_host_capability(&host).clone();
    let (Some(token), Some(capability_token)) = (
        ffi_mint_registry_token(FFI_GL_VIDEO_HOST_TOKEN_TAG),
        ffi_mint_registry_token(FFI_GL_VIDEO_CAPABILITY_TOKEN_TAG),
    ) else {
        let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            flight_host_video_gl::destroy_gl_video_host(&mut host);
        }));
        return std::ptr::null_mut();
    };
    let mut registry = ffi_gl_video_hosts();
    registry.capabilities.insert(capability_token, capability);
    registry.hosts.insert(
        token,
        FfiGlVideoHostEntry {
            capability: capability_token,
            host,
        },
    );
    return std::ptr::without_provenance_mut(token);
}

#[doc = "flight-ffi section|FLIGHT_HOST_VIDEO_GL"]
#[doc = "flight-ffi contract|Creates a bounded GL native Y4M video owner with independent provider identity, native HTTP transport, host-owned Blob object URLs and video-only codec owner. WGPU textures, audio and streaming codecs remain unsupported. Returns an owned opaque registry token, or NULL only when token minting is exhausted or construction panics."]
#[doc = "flight-ffi ownership|owned-return|flight_destroy_gl_video_host|FfiGlVideoHostHandle"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_create_gl_video_host() -> *mut FfiGlVideoHostHandle {
    let Ok(host) = std::panic::catch_unwind(flight_host_video_gl::create_gl_video_host) else {
        return std::ptr::null_mut();
    };
    return ffi_register_gl_video_host(host);
}

#[doc = "flight-ffi section|FLIGHT_HOST_VIDEO_GL"]
#[doc = "flight-ffi contract|Creates a GL video owner like flight_create_gl_video_host whose stream registry also holds what each of count stream codec registrations adds, run once each, in order, at creation. A registration comes from a provider section, such as flight_create_media_foundation_video_stream_codec_registration (FLIGHT_HOST_MEDIA_FOUNDATION), which decodes H.264 and H.265; a later registration replaces an earlier or built-in entry with the same codec key. registrations and each entry are borrowed for this call only and stay the caller's to free; a NULL entry is skipped, and NULL registrations is accepted only with count 0. Returns an owned opaque registry token, or NULL for NULL registrations with a nonzero count, exhausted token minting, or a construction panic."]
#[doc = "flight-ffi ownership|owned-return|flight_destroy_gl_video_host|FfiGlVideoHostHandle"]
#[doc = "flight-ffi nullable|registrations"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_create_gl_video_host_with_stream_codecs(
    registrations: *const *const std::ffi::c_void,
    count: usize,
) -> *mut FfiGlVideoHostHandle {
    if registrations.is_null() && count != 0 {
        return std::ptr::null_mut();
    }
    let entries = unsafe { ffi_slice_from_raw_parts(registrations, count) };
    let registrations: Vec<flight_video_codec::VideoStreamCodecRegistration> = entries
        .iter()
        .filter_map(|entry| {
            unsafe { entry.cast::<flight_video_codec::VideoStreamCodecRegistration>().as_ref() }
                .cloned()
        })
        .collect();
    let Ok(host) = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        flight_host_video_gl::create_gl_video_host_with_stream_codecs(&registrations)
    })) else {
        return std::ptr::null_mut();
    };
    return ffi_register_gl_video_host(host);
}

#[doc = "flight-ffi section|FLIGHT_HOST_VIDEO_GL"]
#[doc = "flight-ffi contract|Copies at most the owner's encoded-byte limit into a readable video/x-yuv4mpeg Blob. The returned handle is ordinary Arc<Blob> ownership accepted by flight_load_video_resource_from_blob; the owner retains a separate clone only while an object URL is live. NULL bytes are accepted only with length zero. NULL, stale, forged or destroyed owners, invalid UTF-8 MIME types and oversized inputs return NULL."]
#[doc = "flight-ffi ownership|owned-return|flight_free_gl_video_blob|std::sync::Arc<flight_sdk::Blob>"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_create_gl_video_blob_from_bytes(
    host: *mut FfiGlVideoHostHandle,
    mime_type: *const std::ffi::c_char,
    bytes: *const u8,
    length: usize,
) -> *mut std::sync::Arc<flight_sdk::Blob> {
    let Some(mime_type) = (unsafe { ffi_c_str(mime_type) }) else {
        return std::ptr::null_mut();
    };
    if bytes.is_null() && length != 0 {
        return std::ptr::null_mut();
    }
    let bytes = unsafe { ffi_slice_from_raw_parts(bytes, length) };
    let blob = ffi_with_gl_video_host(host, |entry| {
        flight_host_video_gl::create_gl_video_blob(&entry.host, mime_type, bytes)
    })
    .flatten();
    return blob.map_or(std::ptr::null_mut(), |blob| Box::into_raw(Box::new(blob)));
}

#[doc = "flight-ffi section|FLIGHT_HOST_VIDEO_GL"]
#[doc = "flight-ffi contract|Releases one caller-owned GL video Blob handle. NULL is a no-op. A live host object URL, if any, keeps its own Arc clone until resource revocation or host shutdown."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_free_gl_video_blob(
    blob: *mut std::sync::Arc<flight_sdk::Blob>,
) {
    if !blob.is_null() {
        unsafe { drop(Box::from_raw(blob)) };
    }
}

#[doc = "flight-ffi section|FLIGHT_HOST_VIDEO_GL"]
#[doc = "flight-ffi contract|Destroys the video owner now. Its capability loan stops resolving first, then retained callbacks fail closed, every live decoded session is released exactly once, and the nested HTTP and codec owners shut down. NULL, stale, forged and foreign handles are no-ops, so repeated destroy is safe."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_destroy_gl_video_host(host: *mut FfiGlVideoHostHandle) {
    let token = host.addr();
    if !ffi_is_registry_token(token, FFI_GL_VIDEO_HOST_TOKEN_TAG) {
        return;
    }
    let mut entry = {
        let mut registry = ffi_gl_video_hosts();
        let Some(entry) = registry.hosts.remove(&token) else {
            return;
        };
        registry.capabilities.remove(&entry.capability);
        entry
    };
    let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        flight_host_video_gl::destroy_gl_video_host(&mut entry.host);
    }));
}

#[doc = "flight-ffi section|FLIGHT_HOST_VIDEO_GL"]
#[doc = "flight-ffi contract|Lends the live owner's HostVideoCapability. Every call returns the same registry token. Consumers clone the carrier for one call; after host destruction, or for NULL, stale, forged and foreign handles, the token resolves to no carrier and the consumer fails closed."]
#[doc = "flight-ffi ownership|borrowed|the host is not destroyed; flight_destroy_gl_video_host frees it"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_get_gl_video_host_capability(
    host: *mut FfiGlVideoHostHandle,
) -> *const flight_sdk::HostVideoCapability {
    return ffi_with_gl_video_host(host, |entry| entry.capability)
        .map_or(std::ptr::null(), std::ptr::without_provenance);
}

#[doc = "flight-ffi section|FLIGHT_HOST_VIDEO_GL"]
#[doc = "flight-ffi contract|Returns whether host no longer names a live GL video owner: true after destroy and for NULL, stale, forged or foreign handles."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_is_gl_video_host_destroyed(
    host: *mut FfiGlVideoHostHandle,
) -> bool {
    return ffi_with_gl_video_host(host, |entry| {
        flight_host_video_gl::is_gl_video_host_destroyed(&entry.host)
    })
    .unwrap_or(true);
}

#[doc = "flight-ffi section|FLIGHT_HOST_VIDEO_GL"]
#[doc = "flight-ffi contract|Selects the current time of one live VideoResource element owned by this GL video host. A NULL or disposed resource, a non-finite value, or a NULL, stale, forged, destroyed or foreign owner returns false and changes nothing."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_set_gl_video_host_current_time(
    host: *mut FfiGlVideoHostHandle,
    resource: *const flight_sdk::VideoResource,
    value: f64,
) -> bool {
    if resource.is_null() || !value.is_finite() {
        return false;
    }
    let Some(source) = (unsafe { &*resource }).element.clone() else {
        return false;
    };
    return ffi_with_gl_video_host(host, |entry| {
        flight_host_video_gl::set_gl_video_host_current_time(&entry.host, &source, value)
    })
    .unwrap_or(false);
}
