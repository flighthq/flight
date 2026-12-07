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
            "duplicate_unix_ipc_invoke_target",
            "flight_duplicate_unix_ipc_invoke_target",
        ),
        (
            "duplicate_unix_ipc_target",
            "flight_duplicate_unix_ipc_target",
        ),
        ("poll_unix_ipc_message", "flight_poll_unix_ipc_message"),
        (
            "send_unix_ipc_message_to",
            "flight_send_unix_ipc_message_to",
        ),
    ],
    lent_carriers: &[],
    excluded: &[
        (
            "get_unix_ipc_handle_capability",
            "the C invoke registration resolves the capability from its live host token",
        ),
        (
            "get_unix_ipc_invoke_capability",
            "the C invoke operation resolves the capability from its opted-in target token",
        ),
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
        "FFI_UNIX_IPC_INVOKE_REGISTRATION_TOKEN_TAG",
        "FFI_UNIX_IPC_INVOKE_COMPLETION_TOKEN_TAG",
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

pub struct FfiUnixIpcInvokeRegistration {
    _token_only: [u8; 0],
}

pub struct FfiUnixIpcInvokeCompletion {
    _token_only: [u8; 0],
}

struct FfiUnixIpcCompletionGuard(usize);

impl Drop for FfiUnixIpcCompletionGuard {
    fn drop(&mut self) {
        let sender = ffi_unix_ipc().completions.remove(&self.0);
        drop(sender);
    }
}

struct FfiUnixIpcRegistry {
    completions: std::collections::BTreeMap<usize, futures::channel::oneshot::Sender<flight_sdk::IpcInvokeResult>>,
    hosts: std::collections::BTreeMap<usize, std::sync::Arc<flight_host_ipc_unix::UnixIpcHost>>,
    handlers: std::collections::BTreeMap<usize, flight_sdk::IpcUnsubscribe>,
    subscriptions: std::collections::BTreeMap<usize, flight_sdk::IpcUnsubscribe>,
    targets: std::collections::BTreeMap<usize, std::sync::Arc<flight_host_ipc_unix::UnixIpcTarget>>,
}

static FFI_UNIX_IPC: std::sync::Mutex<FfiUnixIpcRegistry> =
    std::sync::Mutex::new(FfiUnixIpcRegistry {
        completions: std::collections::BTreeMap::new(),
        hosts: std::collections::BTreeMap::new(),
        handlers: std::collections::BTreeMap::new(),
        subscriptions: std::collections::BTreeMap::new(),
        targets: std::collections::BTreeMap::new(),
    });

fn ffi_unix_ipc() -> std::sync::MutexGuard<'static, FfiUnixIpcRegistry> {
    FFI_UNIX_IPC.lock().unwrap_or_else(std::sync::PoisonError::into_inner)
}

fn ffi_duplicate_unix_ipc_target(host: *const FfiUnixIpcHostHandle, descriptor: i32, invoke: bool) -> *mut FfiUnixIpcTargetHandle {
    let host = ffi_unix_ipc().hosts.get(&host.addr()).cloned();
    let Some(host) = host else { return std::ptr::null_mut(); };
    let target = if invoke {
        flight_host_ipc_unix::duplicate_unix_ipc_invoke_target(&host, descriptor)
    } else {
        flight_host_ipc_unix::duplicate_unix_ipc_target(&host, descriptor)
    };
    let Ok(target) = target else { return std::ptr::null_mut(); };
    let Some(token) = ffi_mint_registry_token(FFI_UNIX_IPC_TARGET_TOKEN_TAG) else { return std::ptr::null_mut(); };
    ffi_unix_ipc().targets.insert(token, target);
    std::ptr::without_provenance_mut(token)
}

fn ffi_unix_ipc_error(message: &str) -> flight_sdk::entity::contract::FlightError {
    flight_sdk::entity::contract::FlightError {
        kind: flight_sdk::entity::contract::FlightErrorKind::Error,
        message: message.to_string(),
    }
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

fn ffi_unix_ipc_json_argument(value: &flight_sdk::entity::contract::AnySlot) -> serde_json::Value {
    value.as_ref().and_then(|value| value.downcast_ref::<serde_json::Value>())
        .cloned().unwrap_or(serde_json::Value::Null)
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
        let arguments = serde_json::Value::Array(arguments.iter().map(ffi_unix_ipc_json_argument).collect());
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
    ffi_duplicate_unix_ipc_target(host, descriptor, false)
}"#,
    },
    HostWrapper {
        name: "flight_duplicate_unix_ipc_invoke_target",
        surface: true,
        source: r#"#[doc = "flight-ffi contract|Like flight_duplicate_unix_ipc_target, with invoke v1 enabled. Both endpoints must agree on this mode out of band before sending tagged frames. Ordinary message frames are accepted as usual. Close retained original descriptors when the peer must see EOF on provider teardown."]
#[doc = "flight-ffi ownership|owned-return|flight_free_unix_ipc_target|FfiUnixIpcTargetHandle"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_duplicate_unix_ipc_invoke_target(host: *const FfiUnixIpcHostHandle, descriptor: i32) -> *mut FfiUnixIpcTargetHandle {
    ffi_duplicate_unix_ipc_target(host, descriptor, true)
}"#,
    },
    HostWrapper {
        name: "flight_on_unix_ipc_invoke",
        surface: true,
        source: r#"#[doc = "flight-ffi contract|Registers the responder for one channel on this host, replacing its earlier registration. The endpoint pump calls callback_fn(callback_ctx, arguments, completion). The JSON argument array is borrowed for that call. Settle the owned completion during the callback or later, or free it to report an error. Later polls send the reply. Free the returned registration to unregister it. A release_fn receives the context once the registration and any handler call using it have finished. NULL return leaves the context caller-owned."]
#[doc = "flight-ffi ownership|owned-return|flight_free_unix_ipc_invoke_registration|FfiUnixIpcInvokeRegistration"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_on_unix_ipc_invoke(host: *const FfiUnixIpcHostHandle, channel: *const std::ffi::c_char, callback_fn: Option<extern "C" fn(*mut std::ffi::c_void, *const serde_json::Value, *mut FfiUnixIpcInvokeCompletion)>, callback_ctx: *mut std::ffi::c_void, release_fn: Option<extern "C" fn(*mut std::ffi::c_void)>) -> *mut FfiUnixIpcInvokeRegistration {
    let host = ffi_unix_ipc().hosts.get(&host.addr()).cloned();
    let (Some(host), Some(callback_fn)) = (host, callback_fn) else { return std::ptr::null_mut(); };
    let Some(channel) = (unsafe { ffi_c_str(channel) }) else { return std::ptr::null_mut(); };
    let Some(token) = ffi_mint_registry_token(FFI_UNIX_IPC_INVOKE_REGISTRATION_TOKEN_TAG) else {
        return std::ptr::null_mut();
    };
    let guard = FfiSignalCallbackRelease { ctx: callback_ctx as usize, release: release_fn };
    let handler: flight_sdk::IpcInvokeHandler = std::sync::Arc::new(move |arguments| -> flight_sdk::IpcInvokeFuture {
        let Some(completion) = ffi_mint_registry_token(FFI_UNIX_IPC_INVOKE_COMPLETION_TOKEN_TAG) else {
            return Box::pin(async { Err(ffi_unix_ipc_error("Unix IPC completion tokens exhausted")) });
        };
        let (sender, receiver) = futures::channel::oneshot::channel();
        ffi_unix_ipc().completions.insert(completion, sender);
        let pending = FfiUnixIpcCompletionGuard(completion);
        let arguments = serde_json::Value::Array(arguments.iter().map(ffi_unix_ipc_json_argument).collect());
        callback_fn(guard.ctx(), &arguments, std::ptr::without_provenance_mut(completion));
        Box::pin(async move {
            let _pending = pending;
            receiver.await.unwrap_or_else(|_| Err(ffi_unix_ipc_error("Unix IPC handler released its completion")))
        })
    });
    let capability = flight_host_ipc_unix::get_unix_ipc_handle_capability(&host);
    let stop = flight_sdk::on_ipc_invoke(capability, channel, handler);
    ffi_unix_ipc().handlers.insert(token, stop);
    std::ptr::without_provenance_mut(token)
}"#,
    },
    HostWrapper {
        name: "flight_free_unix_ipc_invoke_registration",
        surface: false,
        source: r#"#[doc = "flight-ffi contract|Unregisters the original handler and releases its token. Requests the handler already accepted may still complete. A replaced, NULL or stale registration cannot unregister another handler."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_free_unix_ipc_invoke_registration(registration: *mut FfiUnixIpcInvokeRegistration) {
    let stop = ffi_unix_ipc().handlers.remove(&registration.addr());
    if let Some(stop) = stop { stop(); }
}"#,
    },
    HostWrapper {
        name: "flight_complete_unix_ipc_invoke",
        surface: false,
        source: r#"#[doc = "flight-ffi contract|Consumes a live handler completion and resolves it with a copy of value. NULL value resolves to JSON null. Returns false for a stale, invalid or disconnected completion."]
#[doc = "flight-ffi nullable|value"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_complete_unix_ipc_invoke(completion: *mut FfiUnixIpcInvokeCompletion, value: *const serde_json::Value) -> bool {
    let sender = ffi_unix_ipc().completions.remove(&completion.addr());
    let Some(sender) = sender else { return false; };
    let value = unsafe { value.as_ref() }.filter(|value| !value.is_null());
    sender.send(Ok(value.map(|value| Box::new(value.clone()) as Box<dyn std::any::Any + Send + Sync>))).is_ok()
}"#,
    },
    HostWrapper {
        name: "flight_reject_unix_ipc_invoke",
        surface: false,
        source: r#"#[doc = "flight-ffi contract|Consumes a live handler completion and rejects it with a Flight error class name and UTF-8 message. Returns false for malformed inputs or an invalid, stale or disconnected completion."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_reject_unix_ipc_invoke(completion: *mut FfiUnixIpcInvokeCompletion, kind: *const std::ffi::c_char, message: *const std::ffi::c_char) -> bool {
    let Some(kind) = (unsafe { ffi_c_str(kind) }).and_then(flight_sdk::entity::contract::parse_flight_error_kind) else { return false; };
    let Some(message) = (unsafe { ffi_c_str(message) }) else { return false; };
    let sender = ffi_unix_ipc().completions.remove(&completion.addr());
    sender.is_some_and(|sender| sender.send(Err(flight_sdk::entity::contract::FlightError {
        kind, message: message.to_string(),
    })).is_ok())
}"#,
    },
    HostWrapper {
        name: "flight_free_unix_ipc_invoke_completion",
        surface: false,
        source: r#"#[doc = "flight-ffi contract|Abandons a handler completion, causing its request to reject on the next pump. NULL and stale tokens are ignored."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_free_unix_ipc_invoke_completion(completion: *mut FfiUnixIpcInvokeCompletion) {
    let sender = ffi_unix_ipc().completions.remove(&completion.addr());
    drop(sender);
}"#,
    },
    HostWrapper {
        name: "flight_invoke_unix_ipc",
        surface: true,
        source: r#"#[doc = "flight-ffi contract|Invokes one UTF-8 channel on an opted-in endpoint. NULL arguments means an empty array. Pump the local and remote endpoints to progress. complete_fn receives an owned non-NULL JSON value on success, including a JSON null result, or an owned error string on failure. Free these with flight_free_json_value and flight_free_string. The callback runs once, including on refusal or disconnect, and complete_ctx must stay valid until then. NULL complete_fn sends nothing."]
#[doc = "flight-ffi nullable|arguments"]
#[doc = "flight-ffi ownership|owned-callback|flight_free_json_value|serde_json::Value"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_invoke_unix_ipc(target: *const FfiUnixIpcTargetHandle, channel: *const std::ffi::c_char, arguments: *const serde_json::Value, complete_fn: Option<extern "C" fn(*mut std::ffi::c_void, *mut serde_json::Value, *mut std::ffi::c_char)>, complete_ctx: *mut std::ffi::c_void) {
    let Some(complete_fn) = complete_fn else { return; };
    let target = ffi_unix_ipc().targets.get(&target.addr()).cloned();
    let capability = target.as_deref().and_then(flight_host_ipc_unix::get_unix_ipc_invoke_capability).cloned();
    let channel = unsafe { ffi_c_str(channel) }.map(str::to_string);
    let arguments = unsafe { ffi_unix_ipc_arguments(arguments) };
    let (Some(capability), Some(channel), Some(arguments)) = (capability, channel, arguments) else {
        complete_fn(complete_ctx, std::ptr::null_mut(), crate::async_callback::get_ffi_async_refusal_string());
        return;
    };
    let context = crate::async_callback::FfiAsyncContext(complete_ctx);
    crate::async_callback::drive_ffi_async(Box::pin(async move {
        let result = crate::async_callback::settle_ffi_async(flight_sdk::invoke_ipc(&capability, &channel, arguments)).await;
        let (value, error) = match result {
            Ok(Ok(value)) => (Box::into_raw(Box::new(ffi_unix_ipc_json_argument(&value))), std::ptr::null_mut()),
            Ok(Err(error)) => (std::ptr::null_mut(), crate::async_callback::get_ffi_async_error_string(&error)),
            Err(error) => (std::ptr::null_mut(), error),
        };
        complete_fn(crate::async_callback::get_ffi_async_context(&context), value, error);
    }));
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
        source: r#"#[doc = "flight-ffi contract|Pumps at most one newline-delimited JSON frame from the selected live target issued by host. Returns 1 for a complete frame or a reply sent by an opted-in target, 0 for no progress or a busy host or target, and -1 for an invalid endpoint, EOF or a receive error. Drive opted-in targets while waiting for handlers even without socket readability. Writes follow the socket's blocking mode. Malformed frames, replayed requests and frames over 1 MiB retire the provider's duplicate. Callbacks may unregister, send or close the host or target."]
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
