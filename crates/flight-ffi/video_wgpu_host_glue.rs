// This file is included in the feature's generated host section. Host and capability handles are
// registry tokens, never dereferenced. Consumers clone the live carrier for one call; host
// destruction removes the loan token before invalidating callbacks and releasing every session.
pub struct FfiWgpuVideoHostHandle {
    _token_only: [u8; 0],
}

struct FfiWgpuVideoHostEntry {
    capability: usize,
    host: flight_host_video_wgpu::WgpuVideoHost,
}

struct FfiWgpuVideoHostRegistry {
    capabilities: std::collections::BTreeMap<usize, flight_sdk::HostVideoCapability>,
    hosts: std::collections::BTreeMap<usize, FfiWgpuVideoHostEntry>,
}

static FFI_WGPU_VIDEO_HOSTS: std::sync::Mutex<FfiWgpuVideoHostRegistry> =
    std::sync::Mutex::new(FfiWgpuVideoHostRegistry {
        capabilities: std::collections::BTreeMap::new(),
        hosts: std::collections::BTreeMap::new(),
    });

fn ffi_wgpu_video_hosts() -> std::sync::MutexGuard<'static, FfiWgpuVideoHostRegistry> {
    return FFI_WGPU_VIDEO_HOSTS
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
}

fn ffi_with_wgpu_video_host<R>(
    host: *mut FfiWgpuVideoHostHandle,
    body: impl FnOnce(&FfiWgpuVideoHostEntry) -> R,
) -> Option<R> {
    let token = host.addr();
    if !ffi_is_registry_token(token, FFI_WGPU_VIDEO_HOST_TOKEN_TAG) {
        return None;
    }
    let registry = ffi_wgpu_video_hosts();
    let entry = registry.hosts.get(&token)?;
    return std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| body(entry))).ok();
}

fn ffi_resolve_wgpu_video_lent_capability(
    handle: *const flight_sdk::HostVideoCapability,
) -> Option<flight_sdk::HostVideoCapability> {
    let token = handle.addr();
    if !ffi_is_registry_token(token, FFI_WGPU_VIDEO_CAPABILITY_TOKEN_TAG) {
        return None;
    }
    return ffi_wgpu_video_hosts().capabilities.get(&token).cloned();
}

#[doc = "flight-ffi section|FLIGHT_HOST_VIDEO_WGPU"]
#[doc = "flight-ffi contract|Creates a bounded WGPU-only native Y4M video owner with independent provider identity, native HTTP transport, host-owned Blob object URLs and video-only codec owner. GL textures, audio and streaming codecs remain unsupported. Returns an owned opaque registry token, or NULL only when token minting is exhausted or construction panics."]
#[doc = "flight-ffi ownership|owned-return|flight_destroy_wgpu_video_host|FfiWgpuVideoHostHandle"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_create_wgpu_video_host() -> *mut FfiWgpuVideoHostHandle {
    let Ok(mut host) = std::panic::catch_unwind(flight_host_video_wgpu::create_wgpu_video_host)
    else {
        return std::ptr::null_mut();
    };
    let capability = flight_host_video_wgpu::get_wgpu_video_host_capability(&host).clone();
    let (Some(token), Some(capability_token)) = (
        ffi_mint_registry_token(FFI_WGPU_VIDEO_HOST_TOKEN_TAG),
        ffi_mint_registry_token(FFI_WGPU_VIDEO_CAPABILITY_TOKEN_TAG),
    ) else {
        let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            flight_host_video_wgpu::destroy_wgpu_video_host(&mut host);
        }));
        return std::ptr::null_mut();
    };
    let mut registry = ffi_wgpu_video_hosts();
    registry.capabilities.insert(capability_token, capability);
    registry.hosts.insert(
        token,
        FfiWgpuVideoHostEntry {
            capability: capability_token,
            host,
        },
    );
    return std::ptr::without_provenance_mut(token);
}

#[doc = "flight-ffi section|FLIGHT_HOST_VIDEO_WGPU"]
#[doc = "flight-ffi contract|Copies at most the owner's encoded-byte limit into a readable video/x-yuv4mpeg Blob. The returned handle is ordinary Arc<Blob> ownership accepted by flight_load_video_resource_from_blob; the owner retains a separate clone only while an object URL is live. NULL bytes are accepted only with length zero. NULL, stale, forged or destroyed owners, invalid UTF-8 MIME types and oversized inputs return NULL."]
#[doc = "flight-ffi ownership|owned-return|flight_free_wgpu_video_blob|std::sync::Arc<flight_sdk::Blob>"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_create_wgpu_video_blob_from_bytes(
    host: *mut FfiWgpuVideoHostHandle,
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
    let blob = ffi_with_wgpu_video_host(host, |entry| {
        flight_host_video_wgpu::create_wgpu_video_blob(&entry.host, mime_type, bytes)
    })
    .flatten();
    return blob.map_or(std::ptr::null_mut(), |blob| Box::into_raw(Box::new(blob)));
}

#[doc = "flight-ffi section|FLIGHT_HOST_VIDEO_WGPU"]
#[doc = "flight-ffi contract|Releases one caller-owned WGPU video Blob handle. NULL is a no-op. A live host object URL, if any, keeps its own Arc clone until resource revocation or host shutdown."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_free_wgpu_video_blob(
    blob: *mut std::sync::Arc<flight_sdk::Blob>,
) {
    if !blob.is_null() {
        unsafe { drop(Box::from_raw(blob)) };
    }
}

#[doc = "flight-ffi section|FLIGHT_HOST_VIDEO_WGPU"]
#[doc = "flight-ffi contract|Destroys the video owner now. Its capability loan stops resolving first, then retained callbacks fail closed, every live decoded session is released exactly once, and the nested HTTP and codec owners shut down. NULL, stale, forged and foreign handles are no-ops, so repeated destroy is safe."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_destroy_wgpu_video_host(host: *mut FfiWgpuVideoHostHandle) {
    let token = host.addr();
    if !ffi_is_registry_token(token, FFI_WGPU_VIDEO_HOST_TOKEN_TAG) {
        return;
    }
    let mut entry = {
        let mut registry = ffi_wgpu_video_hosts();
        let Some(entry) = registry.hosts.remove(&token) else {
            return;
        };
        registry.capabilities.remove(&entry.capability);
        entry
    };
    let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        flight_host_video_wgpu::destroy_wgpu_video_host(&mut entry.host);
    }));
}

#[doc = "flight-ffi section|FLIGHT_HOST_VIDEO_WGPU"]
#[doc = "flight-ffi contract|Lends the live owner's HostVideoCapability. Every call returns the same registry token. Consumers clone the carrier for one call; after host destruction, or for NULL, stale, forged and foreign handles, the token resolves to no carrier and the consumer fails closed."]
#[doc = "flight-ffi ownership|borrowed|the host is not destroyed; flight_destroy_wgpu_video_host frees it"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_get_wgpu_video_host_capability(
    host: *mut FfiWgpuVideoHostHandle,
) -> *const flight_sdk::HostVideoCapability {
    return ffi_with_wgpu_video_host(host, |entry| entry.capability)
        .map_or(std::ptr::null(), std::ptr::without_provenance);
}

#[doc = "flight-ffi section|FLIGHT_HOST_VIDEO_WGPU"]
#[doc = "flight-ffi contract|Returns whether host no longer names a live WGPU video owner: true after destroy and for NULL, stale, forged or foreign handles."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_is_wgpu_video_host_destroyed(
    host: *mut FfiWgpuVideoHostHandle,
) -> bool {
    return ffi_with_wgpu_video_host(host, |entry| {
        flight_host_video_wgpu::is_wgpu_video_host_destroyed(&entry.host)
    })
    .unwrap_or(true);
}
