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
        ("send_unix_ipc_message_to", "flight_send_unix_ipc_message_to"),
    ],
    lent_carriers: &[],
    excluded: &[],
    token_names: &["FFI_UNIX_IPC_HOST_TOKEN_TAG", "FFI_UNIX_IPC_TARGET_TOKEN_TAG"],
    support: SUPPORT,
    wrappers: WRAPPERS,
    guard_consumers: None,
};

const SUPPORT: &str = r#"
pub struct FfiUnixIpcHostHandle {
    _token_only: [u8; 0],
}

pub type FfiUnixIpcTargetHandle = flight_host_ipc_unix::UnixIpcTarget;

struct FfiUnixIpcRegistry {
    hosts: std::collections::BTreeMap<usize, std::sync::Arc<flight_host_ipc_unix::UnixIpcHost>>,
    targets: std::collections::BTreeMap<usize, std::sync::Arc<flight_host_ipc_unix::UnixIpcTarget>>,
}

static FFI_UNIX_IPC: std::sync::Mutex<FfiUnixIpcRegistry> =
    std::sync::Mutex::new(FfiUnixIpcRegistry {
        hosts: std::collections::BTreeMap::new(),
        targets: std::collections::BTreeMap::new(),
    });

fn ffi_unix_ipc() -> std::sync::MutexGuard<'static, FfiUnixIpcRegistry> {
    FFI_UNIX_IPC.lock().unwrap_or_else(std::sync::PoisonError::into_inner)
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
        source: r#"#[doc = "flight-ffi contract|Duplicates an already-connected Unix stream socket with close-on-exec and returns its provider-bound target token. Attach each stream once. The caller keeps ownership of descriptor on success and failure. The original descriptor may be closed immediately. If it stays open, only the provider writes to the socket while this target is live. Invalid inputs return NULL."]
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
    let values = match unsafe { arguments.as_ref() } {
        None => &[][..],
        Some(serde_json::Value::Array(values)) => values.as_slice(),
        Some(_) => return false,
    };
    let arguments: flight_sdk::IpcArguments = values.iter().map(|value| {
        (!value.is_null()).then(|| Box::new(value.clone()) as Box<dyn std::any::Any + Send + Sync>)
    }).collect();
    flight_host_ipc_unix::send_unix_ipc_message_to(&host, &target, channel, arguments).is_ok()
}"#,
    },
];
