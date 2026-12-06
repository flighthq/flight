// This file is included in the feature's generated host section.
// The registry of live native platform hosts and of the platform capability each one lends to C. A
// host handle and a lent capability handle are registry tokens (registry_tokens.rs), never
// dereferenced: a consumer resolves a capability handle to a clone of the capability for the length
// of the call. Destroying a host removes both handles, so a handle used afterwards, or one forged,
// stale or of another family, resolves to nothing and the consumer returns its refusal value (the
// platform enums' `Unknown`). Calls may come from any thread: one registry lock serializes them.
pub struct FfiNativePlatformHostHandle {
    _token_only: [u8; 0],
}

struct FfiNativePlatformHostEntry {
    _host: flight_host_platform_native::NativePlatformHost,
    capability: usize,
}

struct FfiNativePlatformHostRegistry {
    hosts: std::collections::BTreeMap<usize, FfiNativePlatformHostEntry>,
    lent: std::collections::BTreeMap<usize, flight_sdk::HostPlatformCapability>,
}

static FFI_NATIVE_PLATFORM_HOSTS: std::sync::Mutex<FfiNativePlatformHostRegistry> =
    std::sync::Mutex::new(FfiNativePlatformHostRegistry {
        hosts: std::collections::BTreeMap::new(),
        lent: std::collections::BTreeMap::new(),
    });

// A critical section only inserts, removes or reads plain values and clones, so a lock poisoned by a
// contained panic still guards a consistent registry and is recovered.
fn ffi_native_platform_hosts() -> std::sync::MutexGuard<'static, FfiNativePlatformHostRegistry> {
    return FFI_NATIVE_PLATFORM_HOSTS
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
}

fn ffi_resolve_native_platform_lent_capability(
    handle: *const flight_sdk::HostPlatformCapability,
) -> Option<flight_sdk::HostPlatformCapability> {
    let token = handle.addr();
    if !ffi_is_registry_token(token, FFI_NATIVE_PLATFORM_CAPABILITY_TOKEN_TAG) {
        return None;
    }
    return ffi_native_platform_hosts().lent.get(&token).cloned();
}

#[doc = "flight-ffi section|FLIGHT_HOST_PLATFORM_NATIVE"]
#[doc = "flight-ffi contract|Creates a native platform identity host and returns an owned opaque host; release it with flight_destroy_native_platform_host. Its capability reports the compile-time target (the OS name and kind, architecture, pointer width, byte order and the native runtime) and what the running OS reports (on Linux, the kernel release and build and the os-release distribution). A target Flight has no platform name for, and any field the OS does not report, reads as unknown. Creation reads nothing; it returns NULL only when the handle sequence is exhausted. The handle is a registry token, never a pointer to memory: a destroyed, unknown, forged or other-family handle makes every host call fail closed."]
#[doc = "flight-ffi ownership|owned-return|flight_destroy_native_platform_host|FfiNativePlatformHostHandle"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_create_native_platform_host() -> *mut FfiNativePlatformHostHandle {
    let Ok(host) =
        std::panic::catch_unwind(flight_host_platform_native::create_native_platform_host)
    else {
        return std::ptr::null_mut();
    };
    let capability =
        flight_host_platform_native::get_native_platform_host_capability(&host).clone();
    let (Some(token), Some(lent)) = (
        ffi_mint_registry_token(FFI_NATIVE_PLATFORM_HOST_TOKEN_TAG),
        ffi_mint_registry_token(FFI_NATIVE_PLATFORM_CAPABILITY_TOKEN_TAG),
    ) else {
        return std::ptr::null_mut();
    };
    let mut registry = ffi_native_platform_hosts();
    registry.lent.insert(lent, capability);
    registry.hosts.insert(
        token,
        FfiNativePlatformHostEntry {
            _host: host,
            capability: lent,
        },
    );
    return std::ptr::without_provenance_mut(token);
}

#[doc = "flight-ffi section|FLIGHT_HOST_PLATFORM_NATIVE"]
#[doc = "flight-ffi contract|Destroys a native platform host and retires its lent capability, after which the platform readers given that capability refuse with unknown. NULL, an already destroyed, unknown or foreign handle is ignored."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_destroy_native_platform_host(
    host: *mut FfiNativePlatformHostHandle,
) {
    let token = host.addr();
    if !ffi_is_registry_token(token, FFI_NATIVE_PLATFORM_HOST_TOKEN_TAG) {
        return;
    }
    let mut registry = ffi_native_platform_hosts();
    let Some(entry) = registry.hosts.remove(&token) else {
        return;
    };
    registry.lent.remove(&entry.capability);
}

#[doc = "flight-ffi section|FLIGHT_HOST_PLATFORM_NATIVE"]
#[doc = "flight-ffi contract|Lends the host's platform capability for the platform readers (flight_get_platform_name, flight_get_platform_kind, flight_get_platform_info and the rest). Returns NULL for a destroyed, unknown or foreign host."]
#[doc = "flight-ffi ownership|borrowed|the host is not destroyed; flight_destroy_native_platform_host retires it"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_get_native_platform_host_capability(
    host: *mut FfiNativePlatformHostHandle,
) -> *const flight_sdk::HostPlatformCapability {
    let token = host.addr();
    if !ffi_is_registry_token(token, FFI_NATIVE_PLATFORM_HOST_TOKEN_TAG) {
        return std::ptr::null();
    }
    return ffi_native_platform_hosts()
        .hosts
        .get(&token)
        .map_or(std::ptr::null(), |entry| {
            std::ptr::without_provenance(entry.capability)
        });
}
