use super::{HostFeature, HostWrapper};

pub(crate) const FEATURE: HostFeature = HostFeature {
    feature: "host-ipc-unix",
    feature_env: "CARGO_FEATURE_HOST_IPC_UNIX",
    crate_dir: "flight-host-ipc-unix",
    guard: "FLIGHT_HOST_IPC_UNIX",
    handle: "FfiUnixIpcHostHandle",
    c_handle: "FlightUnixIpcHost",
    lowerings: &[
        ("close_unix_ipc_target", "flight_close_unix_ipc_target"),
        ("create_unix_ipc_host", "flight_create_unix_ipc_host"),
        ("destroy_unix_ipc_host", "flight_destroy_unix_ipc_host"),
        (
            "duplicate_unix_ipc_target",
            "flight_duplicate_unix_ipc_target",
        ),
        ("poll_unix_ipc_message", "flight_poll_unix_ipc_message"),
        ("send_unix_ipc_message_to", "flight_send_unix_ipc_message_to"),
    ],
    lent_carriers: &[],
    excluded: &[
        (
            "get_unix_ipc_message_capability",
            "the C subscription operations resolve the capability from the live Unix IPC host token",
        ),
        (
            "get_unix_ipc_send_capability",
            "the C send operation resolves the capability from its bound Unix IPC endpoint token",
        ),
    ],
    token_names: &[
        "FFI_UNIX_IPC_HOST_TOKEN_TAG",
        "FFI_UNIX_IPC_TARGET_TOKEN_TAG",
        "FFI_UNIX_IPC_SUBSCRIPTION_TOKEN_TAG",
    ],
    support: SUPPORT,
    wrappers: WRAPPERS,
    guard_consumers: None,
};

const SUPPORT: &str = r#"
pub struct FfiUnixIpcHostHandle {
    _token_only: [u8; 0],
}

pub type FfiUnixIpcTargetHandle = flight_host_ipc_unix::UnixIpcTarget;

pub struct FfiUnixIpcMessageSubscription {
    _token_only: [u8; 0],
}

struct FfiUnixIpcRegistry {
    hosts: std::collections::BTreeMap<usize, std::sync::Arc<flight_host_ipc_unix::UnixIpcHost>>,
    subscriptions: std::collections::BTreeMap<usize, flight_sdk::IpcUnsubscribe>,
    targets: std::collections::BTreeMap<usize, std::sync::Arc<flight_host_ipc_unix::UnixIpcTarget>>,
}

static FFI_UNIX_IPC: std::sync::Mutex<FfiUnixIpcRegistry> =
    std::sync::Mutex::new(FfiUnixIpcRegistry {
        hosts: std::collections::BTreeMap::new(),
        subscriptions: std::collections::BTreeMap::new(),
        targets: std::collections::BTreeMap::new(),
    });

fn ffi_unix_ipc() -> std::sync::MutexGuard<'static, FfiUnixIpcRegistry> {
    FFI_UNIX_IPC.lock().unwrap_or_else(std::sync::PoisonError::into_inner)
}

unsafe fn ffi_unix_ipc_arguments(arguments: *const serde_json::Value) -> Option<flight_sdk::IpcArguments> {
    let values = match unsafe { arguments.as_ref() } {
        None => &[][..],
        Some(serde_json::Value::Array(values)) => values.as_slice(),
        Some(_) => return None,
    };
    Some(values.iter().map(|value| {
        (!value.is_null()).then(|| Box::new(value.clone()) as Box<dyn std::any::Any + Send + Sync>)
    }).collect())
}

fn ffi_subscribe_unix_ipc_message(
    host: *const FfiUnixIpcHostHandle,
    channel: *const std::ffi::c_char,
    callback_fn: Option<extern "C" fn(*mut std::ffi::c_void, *const serde_json::Value)>,
    callback_ctx: *mut std::ffi::c_void,
    release_fn: Option<extern "C" fn(*mut std::ffi::c_void)>,
    once: bool,
) -> *mut FfiUnixIpcMessageSubscription {
    let host = ffi_unix_ipc().hosts.get(&host.addr()).cloned();
    let (Some(host), Some(callback_fn)) = (host, callback_fn) else {
        return std::ptr::null_mut();
    };
    let Some(channel) = (unsafe { ffi_c_str(channel) }) else {
        return std::ptr::null_mut();
    };
    let Some(token) = ffi_mint_registry_token(FFI_UNIX_IPC_SUBSCRIPTION_TOKEN_TAG) else {
        return std::ptr::null_mut();
    };
    let guard = FfiSignalCallbackRelease { ctx: callback_ctx as usize, release: release_fn };
    let listener: flight_sdk::IpcMessageListener = std::sync::Arc::new(move |arguments| {
        let arguments = serde_json::Value::Array(arguments.iter().map(|argument| {
            argument.as_ref()
                .and_then(|value| value.downcast_ref::<serde_json::Value>())
                .cloned()
                .unwrap_or(serde_json::Value::Null)
        }).collect());
        callback_fn(guard.ctx(), &arguments);
    });
    let capability = flight_host_ipc_unix::get_unix_ipc_message_capability(&host);
    let stop = if once {
        flight_sdk::once_ipc_message(capability, channel, listener)
    } else {
        flight_sdk::on_ipc_message(capability, channel, listener)
    };
    ffi_unix_ipc().subscriptions.insert(token, stop);
    std::ptr::without_provenance_mut(token)
}
"#;

const WRAPPERS: &[HostWrapper] = &[
    HostWrapper {
        name: "flight_create_unix_ipc_host",
        surface: true,
        source: r#"#[doc = "flight-ffi contract|Creates a Unix IPC provider with no endpoints. The caller owns the returned token. NULL means no handle could be allocated."]
#[doc = "flight-ffi ownership|owned-return|flight_free_unix_ipc_host|FfiUnixIpcHostHandle"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_create_unix_ipc_host() -> *mut FfiUnixIpcHostHandle {
    let Some(token) = ffi_mint_registry_token(FFI_UNIX_IPC_HOST_TOKEN_TAG) else { return std::ptr::null_mut(); };
    let host = std::sync::Arc::new(flight_host_ipc_unix::create_unix_ipc_host());
    ffi_unix_ipc().hosts.insert(token, host);
    std::ptr::without_provenance_mut(token)
}"#,
    },
    HostWrapper {
        name: "flight_destroy_unix_ipc_host",
        surface: true,
        source: r#"#[doc = "flight-ffi contract|Revokes the provider and closes its endpoint duplicates. Its target tokens still need to be freed. Returns false for NULL, stale, forged, or other-family tokens."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_destroy_unix_ipc_host(host: *mut FfiUnixIpcHostHandle) -> bool {
    let host = ffi_unix_ipc().hosts.remove(&host.addr());
    host.is_some_and(|host| flight_host_ipc_unix::destroy_unix_ipc_host(&host))
}"#,
    },
    HostWrapper {
        name: "flight_free_unix_ipc_host",
        surface: false,
        source: r#"#[doc = "flight-ffi contract|Releases the owned host token and closes its endpoint duplicates. Its target tokens still need to be freed. NULL, stale and unknown host tokens are ignored."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_free_unix_ipc_host(host: *mut FfiUnixIpcHostHandle) {
    unsafe { flight_destroy_unix_ipc_host(host); }
}"#,
    },
    HostWrapper {
        name: "flight_duplicate_unix_ipc_target",
        surface: true,
        source: r#"#[doc = "flight-ffi contract|Duplicates an already-connected Unix stream socket with close-on-exec and returns its provider-bound target token. Attach each stream once. The caller keeps ownership of descriptor on success and failure. The original descriptor may be closed immediately. While this target is live, reserve writes for the provider and reserve reads as well if polling the target. Invalid inputs return NULL."]
#[doc = "flight-ffi ownership|owned-return|flight_free_unix_ipc_target|FfiUnixIpcTargetHandle"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_duplicate_unix_ipc_target(host: *const FfiUnixIpcHostHandle, descriptor: i32) -> *mut FfiUnixIpcTargetHandle {
    let host = ffi_unix_ipc().hosts.get(&host.addr()).cloned();
    let Some(host) = host else { return std::ptr::null_mut(); };
    let Ok(target) = flight_host_ipc_unix::duplicate_unix_ipc_target(&host, descriptor) else { return std::ptr::null_mut(); };
    let Some(token) = ffi_mint_registry_token(FFI_UNIX_IPC_TARGET_TOKEN_TAG) else { return std::ptr::null_mut(); };
    ffi_unix_ipc().targets.insert(token, target);
    std::ptr::without_provenance_mut(token)
}"#,
    },
    HostWrapper {
        name: "flight_on_unix_ipc_message",
        surface: true,
        source: r#"#[doc = "flight-ffi contract|Registers callback_fn(callback_ctx, arguments) for every message on the UTF-8 channel from a target of this host. Poll the target to dispatch. The callback borrows the ordered JSON array during that call and must not retain or free it. A NULL result leaves the context caller-owned. On acceptance, optional release_fn receives the context exactly once after unregister or host destruction and after any callback already selected for delivery has finished. Release can run on the polling, unregistering or destroying thread."]
#[doc = "flight-ffi ownership|owned-return|flight_free_unix_ipc_message_subscription|FfiUnixIpcMessageSubscription"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_on_unix_ipc_message(host: *const FfiUnixIpcHostHandle, channel: *const std::ffi::c_char, callback_fn: Option<extern "C" fn(*mut std::ffi::c_void, *const serde_json::Value)>, callback_ctx: *mut std::ffi::c_void, release_fn: Option<extern "C" fn(*mut std::ffi::c_void)>) -> *mut FfiUnixIpcMessageSubscription {
    ffi_subscribe_unix_ipc_message(host, channel, callback_fn, callback_ctx, release_fn, false)
}"#,
    },
    HostWrapper {
        name: "flight_once_unix_ipc_message",
        surface: true,
        source: r#"#[doc = "flight-ffi contract|Like flight_on_unix_ipc_message, for the next matching message only. The provider unregisters before invoking callback_fn and releases its context after delivery. The caller still owns the returned subscription token and must free it. Free the token before delivery to cancel."]
#[doc = "flight-ffi ownership|owned-return|flight_free_unix_ipc_message_subscription|FfiUnixIpcMessageSubscription"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_once_unix_ipc_message(host: *const FfiUnixIpcHostHandle, channel: *const std::ffi::c_char, callback_fn: Option<extern "C" fn(*mut std::ffi::c_void, *const serde_json::Value)>, callback_ctx: *mut std::ffi::c_void, release_fn: Option<extern "C" fn(*mut std::ffi::c_void)>) -> *mut FfiUnixIpcMessageSubscription {
    ffi_subscribe_unix_ipc_message(host, channel, callback_fn, callback_ctx, release_fn, true)
}"#,
    },
    HostWrapper {
        name: "flight_poll_unix_ipc_message",
        surface: true,
        source: r#"#[doc = "flight-ffi contract|Pumps at most one newline-delimited JSON message from the selected live target issued by host. Returns 1 for a complete valid frame even with no matching listeners, 0 when no complete frame is available or the host or target is busy, and -1 for an invalid endpoint, EOF or a receive error. Malformed frames and frames over 1 MiB retire the provider's duplicate. Partial frames stay buffered and the socket blocking mode is preserved. Callbacks run on this thread and may unregister, send or close the host or target."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_poll_unix_ipc_message(host: *const FfiUnixIpcHostHandle, target: *const FfiUnixIpcTargetHandle) -> i32 {
    let (host, target) = {
        let registry = ffi_unix_ipc();
        (registry.hosts.get(&host.addr()).cloned(), registry.targets.get(&target.addr()).cloned())
    };
    let (Some(host), Some(target)) = (host, target) else { return -1; };
    match flight_host_ipc_unix::poll_unix_ipc_message(&host, &target) {
        Ok(true) => 1,
        Ok(false) => 0,
        Err(_) => -1,
    }
}"#,
    },
    HostWrapper {
        name: "flight_free_unix_ipc_message_subscription",
        surface: false,
        source: r#"#[doc = "flight-ffi contract|Unregisters this listener and releases its owned token. NULL, stale and other-family tokens are ignored. A callback already selected for delivery retains its context until it finishes."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_free_unix_ipc_message_subscription(subscription: *mut FfiUnixIpcMessageSubscription) {
    let stop = ffi_unix_ipc().subscriptions.remove(&subscription.addr());
    if let Some(stop) = stop {
        stop();
    }
}"#,
    },
    HostWrapper {
        name: "flight_close_unix_ipc_target",
        surface: true,
        source: r#"#[doc = "flight-ffi contract|Closes the target's duplicate and makes later sends fail. The caller still owns the token. Returns false for a closed or invalid target."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_close_unix_ipc_target(target: *const FfiUnixIpcTargetHandle) -> bool {
    let target = ffi_unix_ipc().targets.get(&target.addr()).cloned();
    target.is_some_and(|target| flight_host_ipc_unix::close_unix_ipc_target(&target))
}"#,
    },
    HostWrapper {
        name: "flight_free_unix_ipc_target",
        surface: false,
        source: r#"#[doc = "flight-ffi contract|Closes the target and releases its caller-owned token. NULL, stale and unknown tokens are ignored."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_free_unix_ipc_target(target: *mut FfiUnixIpcTargetHandle) {
    let target = ffi_unix_ipc().targets.remove(&target.addr());
    if let Some(target) = target {
        flight_host_ipc_unix::close_unix_ipc_target(&target);
    }
}"#,
    },
    HostWrapper {
        name: "flight_send_unix_ipc_message",
        surface: true,
        source: r#"#[doc = "flight-ffi contract|Sends one ordinary UTF-8 channel and JSON argument array through the sender bound to this endpoint when it was attached. NULL arguments sends an empty array. Invalid inputs and closed endpoints are ignored. The send follows the socket's configured blocking mode and has no completion or delivery status."]
#[doc = "flight-ffi nullable|arguments"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_send_unix_ipc_message(sender: *const FfiUnixIpcTargetHandle, channel: *const std::ffi::c_char, arguments: *const serde_json::Value) {
    let sender = ffi_unix_ipc().targets.get(&sender.addr()).cloned();
    let Some(sender) = sender else { return; };
    let Some(channel) = (unsafe { ffi_c_str(channel) }) else { return; };
    let Some(arguments) = (unsafe { ffi_unix_ipc_arguments(arguments) }) else { return; };
    let capability = flight_host_ipc_unix::get_unix_ipc_send_capability(&sender);
    flight_sdk::send_ipc_message(capability, channel, arguments);
}"#,
    },
    HostWrapper {
        name: "flight_send_unix_ipc_message_to",
        surface: true,
        source: r#"#[doc = "flight-ffi contract|Writes one newline-delimited JSON [channel, arguments] frame to the live target issued by this provider. The UTF-8 channel and JSON array are borrowed; NULL arguments means an empty array. Invalid arguments, foreign or closed targets, and write failures return false. A write failure retires the duplicate."]
#[doc = "flight-ffi nullable|arguments"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_send_unix_ipc_message_to(host: *const FfiUnixIpcHostHandle, target: *const FfiUnixIpcTargetHandle, channel: *const std::ffi::c_char, arguments: *const serde_json::Value) -> bool {
    let (host, target) = {
        let registry = ffi_unix_ipc();
        (registry.hosts.get(&host.addr()).cloned(), registry.targets.get(&target.addr()).cloned())
    };
    let (Some(host), Some(target)) = (host, target) else { return false; };
    let Some(channel) = (unsafe { ffi_c_str(channel) }) else { return false; };
    let Some(arguments) = (unsafe { ffi_unix_ipc_arguments(arguments) }) else { return false; };
    flight_host_ipc_unix::send_unix_ipc_message_to(&host, &target, channel, arguments).is_ok()
}"#,
    },
];
