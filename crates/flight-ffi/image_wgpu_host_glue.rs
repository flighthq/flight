// This file is included in the feature's generated host section. Host, capability and resolver
// handles are registry tokens, never dereferenced. Consumers clone a live carrier for one call;
// host destruction removes both loan tokens before invalidating the host callbacks.
pub struct FfiWgpuImageHostHandle {
    _token_only: [u8; 0],
}

struct FfiWgpuImageHostEntry {
    capability: usize,
    host: flight_host_image_wgpu::WgpuImageHost,
    resolver: usize,
}

struct FfiWgpuImageHostRegistry {
    capabilities: std::collections::BTreeMap<usize, flight_sdk::HostImageCapability>,
    hosts: std::collections::BTreeMap<usize, FfiWgpuImageHostEntry>,
    resolvers: std::collections::BTreeMap<usize, flight_sdk::ImageResolverState>,
}

static FFI_WGPU_IMAGE_HOSTS: std::sync::Mutex<FfiWgpuImageHostRegistry> =
    std::sync::Mutex::new(FfiWgpuImageHostRegistry {
        capabilities: std::collections::BTreeMap::new(),
        hosts: std::collections::BTreeMap::new(),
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
    let resolver = flight_host_image_wgpu::get_wgpu_image_host_resolver_state(&host).clone();
    let (Some(token), Some(capability_token), Some(resolver_token)) = (
        ffi_mint_registry_token(FFI_WGPU_IMAGE_HOST_TOKEN_TAG),
        ffi_mint_registry_token(FFI_WGPU_IMAGE_CAPABILITY_TOKEN_TAG),
        ffi_mint_registry_token(FFI_WGPU_IMAGE_RESOLVER_TOKEN_TAG),
    ) else {
        let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            flight_host_image_wgpu::destroy_wgpu_image_host(&mut host);
        }));
        return std::ptr::null_mut();
    };
    let mut registry = ffi_wgpu_image_hosts();
    registry.capabilities.insert(capability_token, capability);
    registry.resolvers.insert(resolver_token, resolver);
    registry.hosts.insert(
        token,
        FfiWgpuImageHostEntry {
            capability: capability_token,
            host,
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
