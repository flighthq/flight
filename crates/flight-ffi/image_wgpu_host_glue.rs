// This file is included in the feature's generated host section. Host, capability and resolver
// handles are registry tokens, never dereferenced. Consumers clone a live carrier for one call;
// host destruction removes both loan tokens before invalidating the host callbacks.
pub struct FfiWgpuImageHostHandle {
    _token_only: [u8; 0],
}

struct FfiWgpuImageHostEntry {
    capability: usize,
    host: flight_host_image_wgpu::WgpuImageHost,
    readback: usize,
    resolver: usize,
}

struct FfiWgpuImageHostRegistry {
    capabilities: std::collections::BTreeMap<usize, flight_sdk::HostImageCapability>,
    hosts: std::collections::BTreeMap<usize, FfiWgpuImageHostEntry>,
    readbacks: std::collections::BTreeMap<usize, flight_sdk::HostBitmapReadbackCapability>,
    resolvers: std::collections::BTreeMap<usize, flight_sdk::ImageResolverState>,
}

static FFI_WGPU_IMAGE_HOSTS: std::sync::Mutex<FfiWgpuImageHostRegistry> =
    std::sync::Mutex::new(FfiWgpuImageHostRegistry {
        capabilities: std::collections::BTreeMap::new(),
        hosts: std::collections::BTreeMap::new(),
        readbacks: std::collections::BTreeMap::new(),
        resolvers: std::collections::BTreeMap::new(),
    });

fn ffi_wgpu_image_hosts() -> std::sync::MutexGuard<'static, FfiWgpuImageHostRegistry> {
    return FFI_WGPU_IMAGE_HOSTS
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
}

fn ffi_with_wgpu_image_host<R>(
    host: *mut FfiWgpuImageHostHandle,
    body: impl FnOnce(&FfiWgpuImageHostEntry) -> R,
) -> Option<R> {
    let token = host.addr();
    if !ffi_is_registry_token(token, FFI_WGPU_IMAGE_HOST_TOKEN_TAG) {
        return None;
    }
    let registry = ffi_wgpu_image_hosts();
    let entry = registry.hosts.get(&token)?;
    return std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| body(entry))).ok();
}

fn ffi_resolve_wgpu_image_lent_capability(
    handle: *const flight_sdk::HostImageCapability,
) -> Option<flight_sdk::HostImageCapability> {
    let token = handle.addr();
    if !ffi_is_registry_token(token, FFI_WGPU_IMAGE_CAPABILITY_TOKEN_TAG) {
        return None;
    }
    return ffi_wgpu_image_hosts().capabilities.get(&token).cloned();
}

fn ffi_resolve_wgpu_image_lent_resolver(
    handle: *const flight_sdk::ImageResolverState,
) -> Option<flight_sdk::ImageResolverState> {
    let token = handle.addr();
    if !ffi_is_registry_token(token, FFI_WGPU_IMAGE_RESOLVER_TOKEN_TAG) {
        return None;
    }
    return ffi_wgpu_image_hosts().resolvers.get(&token).cloned();
}

fn ffi_resolve_wgpu_image_lent_readback(
    handle: *const flight_sdk::HostBitmapReadbackCapability,
) -> Option<flight_sdk::HostBitmapReadbackCapability> {
    let token = handle.addr();
    if !ffi_is_registry_token(token, FFI_WGPU_IMAGE_READBACK_TOKEN_TAG) {
        return None;
    }
    return ffi_wgpu_image_hosts().readbacks.get(&token).cloned();
}

#[doc = "flight-ffi section|FLIGHT_HOST_IMAGE_WGPU"]
#[doc = "flight-ffi contract|Creates a WGPU-only native image host with its own provider identity and resolver state. The owner reuses bounded native HTTP and PNG/JPEG owners with their defaults, exposes no GL payload and no surface bridge, and returns an owned opaque registry token. Returns NULL only when token minting is exhausted or construction panics."]
#[doc = "flight-ffi ownership|owned-return|flight_destroy_wgpu_image_host|FfiWgpuImageHostHandle"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_create_wgpu_image_host() -> *mut FfiWgpuImageHostHandle {
    let Ok(mut host) = std::panic::catch_unwind(flight_host_image_wgpu::create_wgpu_image_host)
    else {
        return std::ptr::null_mut();
    };
    let capability = flight_host_image_wgpu::get_wgpu_image_host_capability(&host).clone();
    let readback =
        flight_host_image_wgpu::get_wgpu_image_host_bitmap_readback_capability(&host).clone();
    let resolver = flight_host_image_wgpu::get_wgpu_image_host_resolver_state(&host).clone();
    let (Some(token), Some(capability_token), Some(readback_token), Some(resolver_token)) = (
        ffi_mint_registry_token(FFI_WGPU_IMAGE_HOST_TOKEN_TAG),
        ffi_mint_registry_token(FFI_WGPU_IMAGE_CAPABILITY_TOKEN_TAG),
        ffi_mint_registry_token(FFI_WGPU_IMAGE_READBACK_TOKEN_TAG),
        ffi_mint_registry_token(FFI_WGPU_IMAGE_RESOLVER_TOKEN_TAG),
    ) else {
        let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            flight_host_image_wgpu::destroy_wgpu_image_host(&mut host);
        }));
        return std::ptr::null_mut();
    };
    let mut registry = ffi_wgpu_image_hosts();
    registry.capabilities.insert(capability_token, capability);
    registry.readbacks.insert(readback_token, readback);
    registry.resolvers.insert(resolver_token, resolver);
    registry.hosts.insert(
        token,
        FfiWgpuImageHostEntry {
            capability: capability_token,
            host,
            readback: readback_token,
            resolver: resolver_token,
        },
    );
    return std::ptr::without_provenance_mut(token);
}

#[doc = "flight-ffi section|FLIGHT_HOST_IMAGE_WGPU"]
#[doc = "flight-ffi contract|Destroys the image owner now. Its capability and resolver loan tokens stop resolving first, then retained capability callbacks are invalidated before the nested HTTP and codec owners shut down. Completed immutable image resources remain usable. NULL, stale, forged and foreign handles are no-ops, so repeated destroy is safe."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_destroy_wgpu_image_host(host: *mut FfiWgpuImageHostHandle) {
    let token = host.addr();
    if !ffi_is_registry_token(token, FFI_WGPU_IMAGE_HOST_TOKEN_TAG) {
        return;
    }
    let mut entry = {
        let mut registry = ffi_wgpu_image_hosts();
        let Some(entry) = registry.hosts.remove(&token) else {
            return;
        };
        registry.capabilities.remove(&entry.capability);
        registry.readbacks.remove(&entry.readback);
        registry.resolvers.remove(&entry.resolver);
        entry
    };
    let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        flight_host_image_wgpu::destroy_wgpu_image_host(&mut entry.host);
    }));
}

#[doc = "flight-ffi section|FLIGHT_HOST_IMAGE_WGPU"]
#[doc = "flight-ffi contract|Lends the live owner's HostImageCapability. Every call returns the same registry token. Consumers clone the carrier for one call; after host destruction, or for NULL, stale, forged and foreign handles, the token resolves to no carrier and the consumer fails closed."]
#[doc = "flight-ffi ownership|borrowed|the host is not destroyed; flight_destroy_wgpu_image_host frees it"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_get_wgpu_image_host_capability(
    host: *mut FfiWgpuImageHostHandle,
) -> *const flight_sdk::HostImageCapability {
    return ffi_with_wgpu_image_host(host, |entry| entry.capability)
        .map_or(std::ptr::null(), std::ptr::without_provenance);
}

#[doc = "flight-ffi section|FLIGHT_HOST_IMAGE_WGPU"]
#[doc = "flight-ffi contract|Lends the live owner's HostBitmapReadbackCapability. The loan accepts only exact immutable source identities completed by this owner. Consumers clone the carrier for one call; after host destruction, or for NULL, stale, forged and foreign handles, the token resolves to no carrier and the consumer fails closed."]
#[doc = "flight-ffi ownership|borrowed|the host is not destroyed; flight_destroy_wgpu_image_host frees it"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_get_wgpu_image_host_bitmap_readback_capability(
    host: *mut FfiWgpuImageHostHandle,
) -> *const flight_sdk::HostBitmapReadbackCapability {
    return ffi_with_wgpu_image_host(host, |entry| entry.readback)
        .map_or(std::ptr::null(), std::ptr::without_provenance);
}

#[doc = "flight-ffi section|FLIGHT_HOST_IMAGE_WGPU"]
#[doc = "flight-ffi contract|Clones the exact HostImageSource carried by an ImageResource completed by this live owner. A resource from another owner, NULL, stale, forged and foreign handles are refused with NULL. The owned source clone remains valid after the host is destroyed."]
#[doc = "flight-ffi ownership|owned-return|flight_free_wgpu_image_host_source|std::sync::Arc<flight_sdk::HostImageSource>"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_get_wgpu_image_host_source(
    host: *mut FfiWgpuImageHostHandle,
    resource: *const std::ffi::c_void,
) -> *mut std::sync::Arc<flight_sdk::HostImageSource> {
    if resource.is_null() {
        return std::ptr::null_mut();
    }
    return ffi_with_wgpu_image_host(host, |entry| {
        flight_host_image_wgpu::get_wgpu_image_host_source(
            &entry.host,
            unsafe { &*(resource as *const flight_sdk::Ref<flight_sdk::ImageResource>) },
        )
    })
    .flatten()
    .map_or(std::ptr::null_mut(), |source| Box::into_raw(Box::new(source)));
}

#[doc = "flight-ffi section|FLIGHT_HOST_IMAGE_WGPU"]
#[doc = "flight-ffi contract|Releases one caller-owned WGPU image HostImageSource clone. NULL is a no-op."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_free_wgpu_image_host_source(
    source: *mut std::sync::Arc<flight_sdk::HostImageSource>,
) {
    if !source.is_null() {
        unsafe { drop(Box::from_raw(source)) };
    }
}

#[doc = "flight-ffi section|FLIGHT_HOST_IMAGE_WGPU"]
#[doc = "flight-ffi contract|Lends the live owner's matching ImageResolverState. Every call returns the same registry token. Consumers clone the state for one call; after host destruction, or for NULL, stale, forged and foreign handles, the token resolves to no state and the consumer fails closed."]
#[doc = "flight-ffi ownership|borrowed|the host is not destroyed; flight_destroy_wgpu_image_host frees it"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_get_wgpu_image_host_resolver_state(
    host: *mut FfiWgpuImageHostHandle,
) -> *const flight_sdk::ImageResolverState {
    return ffi_with_wgpu_image_host(host, |entry| entry.resolver)
        .map_or(std::ptr::null(), std::ptr::without_provenance);
}

#[doc = "flight-ffi section|FLIGHT_HOST_IMAGE_WGPU"]
#[doc = "flight-ffi contract|Returns whether host no longer names a live WGPU image owner: true after destroy and for NULL, stale, forged or foreign handles."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_is_wgpu_image_host_destroyed(
    host: *mut FfiWgpuImageHostHandle,
) -> bool {
    return ffi_with_wgpu_image_host(host, |entry| {
        flight_host_image_wgpu::is_wgpu_image_host_destroyed(&entry.host)
    })
    .unwrap_or(true);
}
