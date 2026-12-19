// This file is included in the feature's generated host section.
// The registry of live net hosts and of the HTTP capability each one lends to C. A host handle and a
// lent capability handle are registry tokens (registry_tokens.rs), never dereferenced: a consumer
// resolves a capability handle to a clone of the capability, which shares the host's connection
// pool for the length of the call. Destroying a host removes its handles before it shuts the pool
// down, so a handle used afterwards, or one forged, stale or of another family, resolves to nothing
// and the consumer returns its failure value. A request already in flight holds its own clone and
// resolves as `host destroyed`. Net host calls may come from any thread: one registry lock
// serializes them, and each request runs on its own worker thread, where its completion callback
// runs.
pub struct FfiNetHostHandle {
    _token_only: [u8; 0],
}

struct FfiNetHostEntry {
    host: flight_host_net::NetHost,
    capability: usize,
}

struct FfiNetHostRegistry {
    hosts: std::collections::BTreeMap<usize, FfiNetHostEntry>,
    lent: std::collections::BTreeMap<usize, flight_sdk::HostNetCapability>,
    owned_cookies: std::collections::BTreeSet<usize>,
}

static FFI_NET_HOSTS: std::sync::Mutex<FfiNetHostRegistry> =
    std::sync::Mutex::new(FfiNetHostRegistry {
        hosts: std::collections::BTreeMap::new(),
        lent: std::collections::BTreeMap::new(),
        owned_cookies: std::collections::BTreeSet::new(),
    });

// A critical section only inserts, removes or reads plain values and clones, so a lock poisoned by a
// contained panic still guards a consistent registry and is recovered.
fn ffi_net_hosts() -> std::sync::MutexGuard<'static, FfiNetHostRegistry> {
    return FFI_NET_HOSTS
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
}

// Runs `body` with the live host `host` names, under the registry lock and inside a panic boundary;
// `None` for NULL, a handle of another family, a handle no live host holds, or a contained panic.
fn ffi_with_net_host<R>(
    host: *mut FfiNetHostHandle,
    body: impl FnOnce(&FfiNetHostEntry) -> R,
) -> Option<R> {
    let token = host.addr();
    if !ffi_is_registry_token(token, FFI_NET_HOST_TOKEN_TAG) {
        return None;
    }
    let registry = ffi_net_hosts();
    let entry = registry.hosts.get(&token)?;
    return std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| body(entry))).ok();
}

fn ffi_resolve_net_lent_capability(
    handle: *const flight_sdk::HostNetCapability,
) -> Option<flight_sdk::HostNetCapability> {
    let token = handle.addr();
    if !ffi_is_registry_token(token, FFI_NET_CAPABILITY_TOKEN_TAG) {
        return None;
    }
    return ffi_net_hosts().lent.get(&token).cloned();
}

fn ffi_net_owned_c_string(text: &str) -> *mut std::ffi::c_char {
    return std::ffi::CString::new(text.replace('\0', ""))
        .map_or(std::ptr::null_mut(), std::ffi::CString::into_raw);
}

const FFI_NET_HOST_RESPONSE_REASONS: [flight_host_net::NetHostResponseExplanationReason; 12] = [
    flight_host_net::NetHostResponseExplanationReason::Aborted,
    flight_host_net::NetHostResponseExplanationReason::Timeout,
    flight_host_net::NetHostResponseExplanationReason::HostDestroyed,
    flight_host_net::NetHostResponseExplanationReason::InvalidRequest,
    flight_host_net::NetHostResponseExplanationReason::UnsupportedScheme,
    flight_host_net::NetHostResponseExplanationReason::HostNotFound,
    flight_host_net::NetHostResponseExplanationReason::ConnectionFailed,
    flight_host_net::NetHostResponseExplanationReason::RedirectRejected,
    flight_host_net::NetHostResponseExplanationReason::TooManyRedirects,
    flight_host_net::NetHostResponseExplanationReason::TlsFailure,
    flight_host_net::NetHostResponseExplanationReason::ProtocolError,
    flight_host_net::NetHostResponseExplanationReason::NetworkError,
];

#[doc = "flight-ffi section|FLIGHT_HOST_NET"]
#[doc = "flight-ffi contract|Creates a native HTTP host with its own connection pool (options NULL takes flight_create_net_host_options defaults) and returns an owned opaque host; release it with flight_destroy_net_host. options is borrowed for this call only. Creation opens no connection; it returns NULL only when the handle sequence is exhausted or the host panics. The handle is a registry token, never a pointer to memory: a destroyed, unknown, forged or other-family handle makes every host call fail closed. Net host calls may come from any thread: one registry lock serializes them, and each request runs on its own worker thread, where its completion callback runs."]
#[doc = "flight-ffi ownership|owned-return|flight_destroy_net_host|FfiNetHostHandle"]
#[doc = "flight-ffi nullable|options"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_create_net_host(
    options: *const flight_host_net::NetHostOptions,
) -> *mut FfiNetHostHandle {
    let options = unsafe { options.as_ref() }.copied();
    let Ok(mut host) =
        std::panic::catch_unwind(|| flight_host_net::create_net_host(options.as_ref()))
    else {
        return std::ptr::null_mut();
    };
    let capability = flight_host_net::get_net_host_capability(&host).clone();
    let (Some(token), Some(lent)) = (
        ffi_mint_registry_token(FFI_NET_HOST_TOKEN_TAG),
        ffi_mint_registry_token(FFI_NET_CAPABILITY_TOKEN_TAG),
    ) else {
        let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            flight_host_net::destroy_net_host(&mut host);
        }));
        return std::ptr::null_mut();
    };
    let mut registry = ffi_net_hosts();
    registry.lent.insert(lent, capability);
    registry.hosts.insert(
        token,
        FfiNetHostEntry {
            host,
            capability: lent,
        },
    );
    return std::ptr::without_provenance_mut(token);
}

#[doc = "flight-ffi section|FLIGHT_HOST_NET"]
#[doc = "flight-ffi contract|Creates an owned font URL fetch capability for flight_load_font_resource_from_url_with_fetch and flight_load_font_resource_from_urls_with_fetch: each URL is fetched with one GET through the host's HTTP pool, and a transport failure or non-2xx status rejects that source so the next one is tried. Release it with flight_free_net_host_font_url_fetch_capability. The capability shares the host's shutdown, so after flight_destroy_net_host every fetch through it rejects without touching the network. Returns NULL for a destroyed, unknown or foreign host."]
#[doc = "flight-ffi ownership|owned-return|flight_free_net_host_font_url_fetch_capability|flight_sdk::HostFontUrlFetchCapability"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_create_net_host_font_url_fetch_capability(
    host: *mut FfiNetHostHandle,
) -> *mut flight_sdk::HostFontUrlFetchCapability {
    return ffi_with_net_host(host, |entry| {
        flight_host_net::create_net_host_font_url_fetch_capability(&entry.host)
    })
    .map_or(std::ptr::null_mut(), |capability| Box::into_raw(Box::new(capability)));
}

#[doc = "flight-ffi section|FLIGHT_HOST_NET"]
#[doc = "flight-ffi contract|Creates an owned reachability capability for flight_detect_connectivity_reachability that probes through the host's HTTP pool: a HEAD request, reachable on a 2xx status with its latency in milliseconds; an abort, transport failure, or expired or invalid timeout reports reachable false with latency -1. Release it with flight_free_net_host_reachability_capability. The capability shares the host's shutdown, so after flight_destroy_net_host a probe through it resolves as unreachable without touching the network. Returns NULL for a destroyed, unknown or foreign host."]
#[doc = "flight-ffi ownership|owned-return|flight_free_net_host_reachability_capability|flight_sdk::HostConnectivityReachabilityCapability"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_create_net_host_reachability_capability(
    host: *mut FfiNetHostHandle,
) -> *mut flight_sdk::HostConnectivityReachabilityCapability {
    return ffi_with_net_host(host, |entry| {
        flight_host_net::create_net_host_reachability_capability(&entry.host)
    })
    .map_or(std::ptr::null_mut(), |capability| Box::into_raw(Box::new(capability)));
}

#[doc = "flight-ffi section|FLIGHT_HOST_NET"]
#[doc = "flight-ffi contract|Creates an owned HTTP capability that uses jar on every request and redirect. The capability retains the jar and shares the host connection pool. NULL arguments or an unknown host yield NULL. Release the capability with flight_free_net_host_cookie_capability."]
#[doc = "flight-ffi ownership|owned-return|flight_free_net_host_cookie_capability|flight_sdk::HostNetCapability"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_create_net_host_cookie_capability(
    host: *mut FfiNetHostHandle,
    jar: *const flight_sdk::CookieJar,
) -> *mut flight_sdk::HostNetCapability {
    let Some(jar) = (unsafe { jar.as_ref() }) else {
        return std::ptr::null_mut();
    };
    let Some(capability) = ffi_with_net_host(host, |entry| {
        flight_host_net::create_net_host_cookie_capability(&entry.host, jar)
    }) else {
        return std::ptr::null_mut();
    };
    let Some(token) = ffi_mint_registry_token(FFI_NET_CAPABILITY_TOKEN_TAG) else {
        return std::ptr::null_mut();
    };
    let mut registry = ffi_net_hosts();
    registry.lent.insert(token, capability);
    registry.owned_cookies.insert(token);
    return std::ptr::without_provenance_mut(token);
}

#[doc = "flight-ffi section|FLIGHT_HOST_NET"]
#[doc = "flight-ffi contract|Releases a cookie HTTP capability. Requests already started retain their own access to the jar and to the live host. NULL, unknown, and host-lent capabilities are ignored."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_free_net_host_cookie_capability(
    capability: *mut flight_sdk::HostNetCapability,
) {
    let token = capability.addr();
    let mut registry = ffi_net_hosts();
    if registry.owned_cookies.remove(&token) {
        registry.lent.remove(&token);
    }
}

#[doc = "flight-ffi section|FLIGHT_HOST_NET"]
#[doc = "flight-ffi contract|Creates an owned UDP datagram capability. Release it with flight_free_net_host_socket_datagram_capability. Returns NULL for an unknown or closed net host. The capability refuses new binds when the host closes, and active sockets end receive delivery and report close."]
#[doc = "flight-ffi ownership|owned-return|flight_free_net_host_socket_datagram_capability|flight_sdk::HostSocketDatagramCapability"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_create_net_host_socket_datagram_capability(
    host: *mut FfiNetHostHandle,
) -> *mut flight_sdk::HostSocketDatagramCapability {
    return ffi_with_net_host(host, |entry| {
        flight_host_net::create_net_host_socket_datagram_capability(&entry.host)
    })
    .map_or(std::ptr::null_mut(), |capability| Box::into_raw(Box::new(capability)));
}

#[doc = "flight-ffi section|FLIGHT_HOST_NET"]
#[doc = "flight-ffi contract|Creates an owned socket hostname resolution capability for flight_resolve_socket_hostname. Release it with flight_free_net_host_socket_resolution_capability. Returns NULL for a destroyed, unknown or foreign host. A lookup whose host closes before it finishes returns an error."]
#[doc = "flight-ffi ownership|owned-return|flight_free_net_host_socket_resolution_capability|flight_sdk::HostSocketResolutionCapability"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_create_net_host_socket_resolution_capability(
    host: *mut FfiNetHostHandle,
) -> *mut flight_sdk::HostSocketResolutionCapability {
    return ffi_with_net_host(host, |entry| {
        flight_host_net::create_net_host_socket_resolution_capability(&entry.host)
    })
    .map_or(std::ptr::null_mut(), |capability| Box::into_raw(Box::new(capability)));
}

#[doc = "flight-ffi section|FLIGHT_HOST_NET"]
#[doc = "flight-ffi contract|Creates an owned TCP listener capability sharing this net host's shutdown. Returns NULL for an unknown or closed host. Release it with flight_free_net_host_socket_listener_capability."]
#[doc = "flight-ffi ownership|owned-return|flight_free_net_host_socket_listener_capability|flight_sdk::HostSocketListenerCapability"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_create_net_host_socket_listener_capability(
    host: *mut FfiNetHostHandle,
) -> *mut flight_sdk::HostSocketListenerCapability {
    return ffi_with_net_host(host, |entry| {
        flight_host_net::create_net_host_socket_listener_capability(&entry.host)
    })
    .map_or(std::ptr::null_mut(), |capability| Box::into_raw(Box::new(capability)));
}

#[doc = "flight-ffi section|FLIGHT_HOST_NET"]
#[doc = "flight-ffi contract|Creates an owned TCP client capability sharing this net host's shutdown. Returns NULL for an unknown or closed host. Release it with flight_free_net_host_socket_tcp_capability."]
#[doc = "flight-ffi ownership|owned-return|flight_free_net_host_socket_tcp_capability|flight_sdk::HostSocketTcpCapability"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_create_net_host_socket_tcp_capability(
    host: *mut FfiNetHostHandle,
) -> *mut flight_sdk::HostSocketTcpCapability {
    return ffi_with_net_host(host, |entry| {
        flight_host_net::create_net_host_socket_tcp_capability(&entry.host)
    })
    .map_or(std::ptr::null_mut(), |capability| Box::into_raw(Box::new(capability)));
}

#[doc = "flight-ffi section|FLIGHT_HOST_NET"]
#[doc = "flight-ffi contract|Creates an owned TLS client capability sharing this net host's shutdown. Connections verify the given server name and trust roots. Returns NULL for a closed, unknown or TLS-disabled host. Release it with flight_free_net_host_socket_tls_capability."]
#[doc = "flight-ffi ownership|owned-return|flight_free_net_host_socket_tls_capability|flight_sdk::HostSocketTlsCapability"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_create_net_host_socket_tls_capability(
    host: *mut FfiNetHostHandle,
) -> *mut flight_sdk::HostSocketTlsCapability {
    return ffi_with_net_host(host, |entry| {
        flight_host_net::create_net_host_socket_tls_capability(&entry.host)
    })
    .flatten()
    .map_or(std::ptr::null_mut(), |capability| Box::into_raw(Box::new(capability)));
}

#[doc = "flight-ffi section|FLIGHT_HOST_NET"]
#[doc = "flight-ffi contract|Returns owned default net host options: 10 idle keep-alive connections and 20 redirects, the Fetch standard's limit. Set fields with the flight_set_net_host_options_* accessors."]
#[doc = "flight-ffi ownership|owned-return|flight_free_net_host_options|flight_host_net::NetHostOptions"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_create_net_host_options() -> *mut flight_host_net::NetHostOptions {
    return Box::into_raw(Box::new(flight_host_net::create_net_host_options()));
}

#[doc = "flight-ffi section|FLIGHT_HOST_NET"]
#[doc = "flight-ffi contract|Destroys the host now. Its handles stop resolving first, so the lent capability used afterwards makes its consumer return its failure value without touching the network. The host's connection pool is then shut down: a request in flight resolves promptly as `host destroyed`. NULL, a destroyed, unknown or foreign handle is a no-op, so destroying twice is safe. A Rust panic inside the host is contained."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_destroy_net_host(host: *mut FfiNetHostHandle) {
    let token = host.addr();
    if !ffi_is_registry_token(token, FFI_NET_HOST_TOKEN_TAG) {
        return;
    }
    let entry = {
        let mut registry = ffi_net_hosts();
        let Some(entry) = registry.hosts.remove(&token) else {
            return;
        };
        registry.lent.remove(&entry.capability);
        entry
    };
    let mut entry = entry;
    let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        flight_host_net::destroy_net_host(&mut entry.host);
    }));
}

#[doc = "flight-ffi section|FLIGHT_HOST_NET"]
#[doc = "flight-ffi contract|Explains a response a net host answered with a transport failure (status 0) and returns an owned explanation, or NULL for NULL, for a response with a nonzero status, or for a status text no net host writes. response is a NetResponse handle, as flight_send_net_request completes with, and is borrowed for this call only."]
#[doc = "flight-ffi ownership|owned-return|flight_free_net_host_response_explanation|flight_host_net::NetHostResponseExplanation"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_explain_net_host_response(
    response: *const std::ffi::c_void,
) -> *mut flight_host_net::NetHostResponseExplanation {
    if response.is_null() {
        return std::ptr::null_mut();
    }
    let response =
        unsafe { &*(response as *const flight_sdk::Ref<flight_sdk::NetResponse>) }.clone();
    let explained = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let response = response
            .read()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        return flight_host_net::explain_net_host_response(&response);
    }));
    return match explained {
        Ok(Some(explanation)) => Box::into_raw(Box::new(explanation)),
        _ => std::ptr::null_mut(),
    };
}

#[doc = "flight-ffi section|FLIGHT_HOST_NET"]
#[doc = "flight-ffi contract|Releases owned net host options. NULL is a no-op."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_free_net_host_options(ptr: *mut flight_host_net::NetHostOptions) {
    if !ptr.is_null() {
        unsafe {
            drop(Box::from_raw(ptr));
        }
    }
}

#[doc = "flight-ffi section|FLIGHT_HOST_NET"]
#[doc = "flight-ffi contract|Releases an owned font URL fetch capability. A load already started keeps its own copy and still completes. NULL is a no-op."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_free_net_host_font_url_fetch_capability(
    ptr: *mut flight_sdk::HostFontUrlFetchCapability,
) {
    if !ptr.is_null() {
        unsafe { drop(Box::from_raw(ptr)) };
    }
}

#[doc = "flight-ffi section|FLIGHT_HOST_NET"]
#[doc = "flight-ffi contract|Releases an owned reachability capability. A probe already started keeps its own copy and still completes. NULL is a no-op."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_free_net_host_reachability_capability(
    ptr: *mut flight_sdk::HostConnectivityReachabilityCapability,
) {
    if !ptr.is_null() {
        unsafe { drop(Box::from_raw(ptr)) };
    }
}

#[doc = "flight-ffi section|FLIGHT_HOST_NET"]
#[doc = "flight-ffi contract|Releases an owned UDP datagram capability. Bound sockets retain their host shutdown state independently. NULL is a no-op."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_free_net_host_socket_datagram_capability(
    capability: *mut flight_sdk::HostSocketDatagramCapability,
) {
    if !capability.is_null() {
        unsafe { drop(Box::from_raw(capability)) };
    }
}

#[doc = "flight-ffi section|FLIGHT_HOST_NET"]
#[doc = "flight-ffi contract|Releases an owned hostname resolution capability. A lookup already started retains a copy until completion. NULL is a no-op."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_free_net_host_socket_resolution_capability(
    capability: *mut flight_sdk::HostSocketResolutionCapability,
) {
    if !capability.is_null() {
        unsafe { drop(Box::from_raw(capability)) };
    }
}

#[doc = "flight-ffi section|FLIGHT_HOST_NET"]
#[doc = "flight-ffi contract|Releases an owned TCP listener capability. Existing connections retain their host shutdown state independently. NULL is a no-op."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_free_net_host_socket_listener_capability(
    capability: *mut flight_sdk::HostSocketListenerCapability,
) {
    if !capability.is_null() {
        unsafe { drop(Box::from_raw(capability)) };
    }
}

#[doc = "flight-ffi section|FLIGHT_HOST_NET"]
#[doc = "flight-ffi contract|Releases an owned TCP client capability. Existing connections retain their host shutdown state independently. NULL is a no-op."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_free_net_host_socket_tcp_capability(
    capability: *mut flight_sdk::HostSocketTcpCapability,
) {
    if !capability.is_null() {
        unsafe { drop(Box::from_raw(capability)) };
    }
}

#[doc = "flight-ffi section|FLIGHT_HOST_NET"]
#[doc = "flight-ffi contract|Releases an owned TLS client capability. A started connection retains its host shutdown state independently. NULL is a no-op."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_free_net_host_socket_tls_capability(
    capability: *mut flight_sdk::HostSocketTlsCapability,
) {
    if !capability.is_null() {
        unsafe { drop(Box::from_raw(capability)) };
    }
}

#[doc = "flight-ffi section|FLIGHT_HOST_NET"]
#[doc = "flight-ffi contract|Releases an owned net host response explanation. NULL is a no-op."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_free_net_host_response_explanation(
    ptr: *mut flight_host_net::NetHostResponseExplanation,
) {
    if !ptr.is_null() {
        unsafe {
            drop(Box::from_raw(ptr));
        }
    }
}

#[doc = "flight-ffi section|FLIGHT_HOST_NET"]
#[doc = "flight-ffi contract|Lends the host's HTTP capability: the HostNetCapability flight_send_net_request, flight_load_bytes, flight_load_text and every other net consumer take. Every call on a live host returns the same handle. The handle is a registry token, never a pointer: consumers resolve it to the capability the live host still holds, and after flight_destroy_net_host, or for a forged, stale or other-family handle, they return their failure value without sending. Returns NULL for a destroyed, unknown or foreign host."]
#[doc = "flight-ffi ownership|borrowed|the host is not destroyed; flight_destroy_net_host frees it"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_get_net_host_capability(
    host: *mut FfiNetHostHandle,
) -> *const flight_sdk::HostNetCapability {
    return ffi_with_net_host(host, |entry| entry.capability)
        .map_or(std::ptr::null(), std::ptr::without_provenance);
}

#[doc = "flight-ffi section|FLIGHT_HOST_NET"]
#[doc = "flight-ffi contract|Returns the idle keep-alive connections the options keep, or 0 for NULL."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_get_net_host_options_max_idle_connections(
    ptr: *const flight_host_net::NetHostOptions,
) -> u32 {
    return unsafe { ptr.as_ref() }.map_or(0, |options| options.max_idle_connections);
}

#[doc = "flight-ffi section|FLIGHT_HOST_NET"]
#[doc = "flight-ffi contract|Returns the redirects a follow request takes before it fails as `too many redirects`, or 0 for NULL."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_get_net_host_options_redirect_limit(
    ptr: *const flight_host_net::NetHostOptions,
) -> u32 {
    return unsafe { ptr.as_ref() }.map_or(0, |options| options.redirect_limit);
}

#[doc = "flight-ffi section|FLIGHT_HOST_NET"]
#[doc = "flight-ffi contract|Returns why the explained response failed: 0 Aborted, 1 Timeout, 2 HostDestroyed, 3 InvalidRequest, 4 UnsupportedScheme, 5 HostNotFound, 6 ConnectionFailed, 7 RedirectRejected, 8 TooManyRedirects, 9 TlsFailure, 10 ProtocolError, 11 NetworkError; 4294967295 for NULL."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_get_net_host_response_explanation_reason(
    ptr: *const flight_host_net::NetHostResponseExplanation,
) -> u32 {
    return unsafe { ptr.as_ref() }.map_or(u32::MAX, |explanation| explanation.reason as u32);
}

#[doc = "flight-ffi section|FLIGHT_HOST_NET"]
#[doc = "flight-ffi contract|Returns an owned copy of the URL of the explained response, or NULL for NULL."]
#[doc = "flight-ffi ownership|owned-return|flight_free_string|std::ffi::c_char"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_get_net_host_response_explanation_url(
    ptr: *const flight_host_net::NetHostResponseExplanation,
) -> *mut std::ffi::c_char {
    return unsafe { ptr.as_ref() }.map_or(std::ptr::null_mut(), |explanation| {
        ffi_net_owned_c_string(&explanation.url)
    });
}

#[doc = "flight-ffi section|FLIGHT_HOST_NET"]
#[doc = "flight-ffi contract|Returns an owned copy of the canonical status text a net host writes for reason (the discriminants flight_get_net_host_response_explanation_reason returns), or NULL for any other value."]
#[doc = "flight-ffi ownership|owned-return|flight_free_string|std::ffi::c_char"]
#[doc = "flight-ffi enum-param|reason|NetHostResponseExplanationReason"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_get_net_host_response_status_text(
    reason: u32,
) -> *mut std::ffi::c_char {
    return FFI_NET_HOST_RESPONSE_REASONS
        .iter()
        .find(|candidate| **candidate as u32 == reason)
        .map_or(std::ptr::null_mut(), |reason| {
            ffi_net_owned_c_string(flight_host_net::get_net_host_response_status_text(*reason))
        });
}

#[doc = "flight-ffi section|FLIGHT_HOST_NET"]
#[doc = "flight-ffi contract|Returns whether host no longer names a live host: true after flight_destroy_net_host, and for NULL, unknown or foreign handles."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_is_net_host_destroyed(host: *mut FfiNetHostHandle) -> bool {
    return ffi_with_net_host(host, |entry| {
        flight_host_net::is_net_host_destroyed(&entry.host)
    })
    .unwrap_or(true);
}

#[doc = "flight-ffi section|FLIGHT_HOST_NET"]
#[doc = "flight-ffi contract|Sets the idle keep-alive connections the options keep and returns the value set; NULL returns 0 and sets nothing."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_set_net_host_options_max_idle_connections(
    ptr: *mut flight_host_net::NetHostOptions,
    value: u32,
) -> u32 {
    let Some(options) = (unsafe { ptr.as_mut() }) else {
        return 0;
    };
    options.max_idle_connections = value;
    return value;
}

#[doc = "flight-ffi section|FLIGHT_HOST_NET"]
#[doc = "flight-ffi contract|Sets the redirects a follow request takes before it fails as `too many redirects` (0 fails on the first redirect) and returns the value set; NULL returns 0 and sets nothing."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_set_net_host_options_redirect_limit(
    ptr: *mut flight_host_net::NetHostOptions,
    value: u32,
) -> u32 {
    let Some(options) = (unsafe { ptr.as_mut() }) else {
        return 0;
    };
    options.redirect_limit = value;
    return value;
}

#[doc = "flight-ffi section|FLIGHT_HOST_NET"]
#[doc = "flight-ffi contract|Performs a blocking read from a caller-owned TCP or TLS connection into capacity bytes at out. Returns bytes read, zero at end of stream and SIZE_MAX on error or invalid inputs. The connection and buffer must remain live and exclusive for the call. Serialize calls on the same connection. A zero-length read returns zero."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_read_tcp_socket(
    connection: *mut flight_sdk::TcpSocketConnection,
    out: *mut u8,
    capacity: usize,
) -> usize {
    if connection.is_null() || (out.is_null() && capacity != 0) || capacity > isize::MAX as usize {
        return usize::MAX;
    }
    return std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let out = if capacity == 0 {
            &mut []
        } else {
            unsafe { std::slice::from_raw_parts_mut(out, capacity) }
        };
        let connection = unsafe { &mut *connection };
        let readable = &mut connection.readable;
        futures::executor::block_on(flight_sdk::read_readable_stream(out, readable))
            .unwrap_or(usize::MAX)
    })).unwrap_or(usize::MAX);
}

#[doc = "flight-ffi section|FLIGHT_HOST_NET"]
#[doc = "flight-ffi contract|Performs a blocking write from length bytes at data into a caller-owned TCP or TLS connection. Returns bytes written, which may be fewer than requested, or SIZE_MAX on error or invalid inputs. The connection and buffer must remain live for the call. Serialize calls on the same connection."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_write_tcp_socket(
    connection: *mut flight_sdk::TcpSocketConnection,
    data: *const u8,
    length: usize,
) -> usize {
    if connection.is_null() || (data.is_null() && length != 0) || length > isize::MAX as usize {
        return usize::MAX;
    }
    return std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let data = if length == 0 {
            &[]
        } else {
            unsafe { std::slice::from_raw_parts(data, length) }
        };
        let connection = unsafe { &mut *connection };
        let writable = &mut connection.writable;
        futures::executor::block_on(async {
            let count = flight_sdk::write_writable_stream(writable, data).await?;
            if count != 0 {
                flight_sdk::flush_writable_stream(writable).await?;
            }
            Ok::<usize, flight_sdk::FlightError>(count)
        })
        .unwrap_or(usize::MAX)
    })).unwrap_or(usize::MAX);
}
