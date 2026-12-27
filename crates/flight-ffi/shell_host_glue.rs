// This file is included in the feature's generated host section. Native shell hosts, their lent
// process capabilities, and returned processes are registry tokens, never dereferenced C pointers.
// Processes outlive their spawning host and keep independent locks for each byte stream, so a
// blocking stdout read never prevents another thread from requesting termination.
pub struct FfiNativeShellHostHandle {
    _token_only: [u8; 0],
}

pub struct FfiNativeShellProcessCapabilityHandle {
    _token_only: [u8; 0],
}

pub struct FfiNativeShellProcessHandle {
    _token_only: [u8; 0],
}

struct FfiNativeShellHostEntry {
    _host: flight_host_shell::NativeShellHost,
    capability: usize,
}

struct FfiNativeShellProcessEntry {
    exit: flight_sdk::SharedFuture<flight_sdk::Ref<flight_sdk::ShellProcessExitStatus>>,
    stderr: std::sync::Mutex<flight_sdk::ReadableStream>,
    stdin: std::sync::Mutex<Option<flight_sdk::WritableStream>>,
    stdout: std::sync::Mutex<flight_sdk::ReadableStream>,
    terminate: std::sync::Arc<dyn Fn() + Send + Sync>,
}

struct FfiNativeShellRegistry {
    capabilities: std::collections::BTreeMap<usize, flight_sdk::HostShellProcessCapability>,
    hosts: std::collections::BTreeMap<usize, FfiNativeShellHostEntry>,
    processes: std::collections::BTreeMap<usize, std::sync::Arc<FfiNativeShellProcessEntry>>,
}

static FFI_NATIVE_SHELL: std::sync::Mutex<FfiNativeShellRegistry> =
    std::sync::Mutex::new(FfiNativeShellRegistry {
        capabilities: std::collections::BTreeMap::new(),
        hosts: std::collections::BTreeMap::new(),
        processes: std::collections::BTreeMap::new(),
    });

fn ffi_native_shell() -> std::sync::MutexGuard<'static, FfiNativeShellRegistry> {
    return FFI_NATIVE_SHELL
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
}

fn ffi_native_shell_process(
    process: *const FfiNativeShellProcessHandle,
) -> Option<std::sync::Arc<FfiNativeShellProcessEntry>> {
    let token = process.addr();
    if !ffi_is_registry_token(token, FFI_NATIVE_SHELL_PROCESS_TOKEN_TAG) {
        return None;
    }
    return ffi_native_shell().processes.get(&token).cloned();
}

unsafe fn ffi_native_shell_string(value: *const std::ffi::c_char) -> Option<String> {
    if value.is_null() {
        return None;
    }
    return unsafe { std::ffi::CStr::from_ptr(value) }
        .to_str()
        .ok()
        .map(str::to_string);
}

unsafe fn ffi_native_shell_strings(
    values: *const *const std::ffi::c_char,
    count: usize,
) -> Option<Vec<String>> {
    if values.is_null() && count != 0 {
        return None;
    }
    let values = if values.is_null() {
        std::ptr::NonNull::<*const std::ffi::c_char>::dangling().as_ptr()
    } else {
        values
    };
    let values = unsafe { std::slice::from_raw_parts(values, count) };
    return values
        .iter()
        .map(|value| unsafe { ffi_native_shell_string(*value) })
        .collect();
}

fn ffi_native_shell_owned_c_string(value: &str) -> *mut std::ffi::c_char {
    return std::ffi::CString::new(value.replace('\0', ""))
        .map_or(std::ptr::null_mut(), std::ffi::CString::into_raw);
}

#[doc = "flight-ffi section|FLIGHT_HOST_SHELL"]
#[doc = "flight-ffi contract|Creates a std-only native shell process host. The host fills only the optional process capability; web hosts remain absent. Returns NULL only when registry tokens are exhausted."]
#[doc = "flight-ffi ownership|owned-return|flight_destroy_native_shell_host|FfiNativeShellHostHandle"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_create_native_shell_host() -> *mut FfiNativeShellHostHandle {
    let (Some(host_token), Some(capability_token)) = (
        ffi_mint_registry_token(FFI_NATIVE_SHELL_HOST_TOKEN_TAG),
        ffi_mint_registry_token(FFI_NATIVE_SHELL_CAPABILITY_TOKEN_TAG),
    ) else {
        return std::ptr::null_mut();
    };
    let host = flight_host_shell::create_native_shell_host();
    let capability = flight_host_shell::get_native_shell_host_process_capability(&host).clone();
    let mut registry = ffi_native_shell();
    registry.capabilities.insert(capability_token, capability);
    registry.hosts.insert(
        host_token,
        FfiNativeShellHostEntry {
            _host: host,
            capability: capability_token,
        },
    );
    return std::ptr::without_provenance_mut(host_token);
}

#[doc = "flight-ffi section|FLIGHT_HOST_SHELL"]
#[doc = "flight-ffi contract|Destroys a native shell host and retires its lent process capability. Processes already spawned from it remain independently owned and live. NULL, stale, forged, and foreign tokens are ignored."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_destroy_native_shell_host(host: *mut FfiNativeShellHostHandle) {
    let token = host.addr();
    if !ffi_is_registry_token(token, FFI_NATIVE_SHELL_HOST_TOKEN_TAG) {
        return;
    }
    let mut registry = ffi_native_shell();
    if let Some(host) = registry.hosts.remove(&token) {
        registry.capabilities.remove(&host.capability);
    }
}

#[doc = "flight-ffi section|FLIGHT_HOST_SHELL"]
#[doc = "flight-ffi contract|Lends the host's process capability. The stable token remains valid until the host is destroyed. Invalid hosts return NULL."]
#[doc = "flight-ffi ownership|borrowed|the host is not destroyed; flight_destroy_native_shell_host retires it"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_get_native_shell_host_process_capability(
    host: *const FfiNativeShellHostHandle,
) -> *const FfiNativeShellProcessCapabilityHandle {
    let token = host.addr();
    if !ffi_is_registry_token(token, FFI_NATIVE_SHELL_HOST_TOKEN_TAG) {
        return std::ptr::null();
    }
    return ffi_native_shell()
        .hosts
        .get(&token)
        .map_or(std::ptr::null(), |host| {
            std::ptr::without_provenance(host.capability)
        });
}

#[doc = "flight-ffi section|FLIGHT_HOST_SHELL"]
#[doc = "flight-ffi contract|Spawns an argument-vector child with piped stdin, stdout, and stderr. Environment key/value entries overlay the ambient environment and cwd may be NULL. Arrays are borrowed for this call. A refusal returns NULL and writes an owned reason through optional out_error. Release it with flight_free_string. Success clears out_error."]
#[doc = "flight-ffi nullable|args,cwd,environment_keys,environment_values,out_error"]
#[doc = "flight-ffi ownership|owned-return|flight_free_native_shell_process|FfiNativeShellProcessHandle"]
#[doc = "flight-ffi lowering|releases|out_error|flight_free_string"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_spawn_native_shell_process(
    capability: *const FfiNativeShellProcessCapabilityHandle,
    command: *const std::ffi::c_char,
    args: *const *const std::ffi::c_char,
    args_count: usize,
    cwd: *const std::ffi::c_char,
    environment_keys: *const *const std::ffi::c_char,
    environment_values: *const *const std::ffi::c_char,
    environment_count: usize,
    out_error: *mut *mut std::ffi::c_char,
) -> *mut FfiNativeShellProcessHandle {
    let refuse = |message: &str| {
        if !out_error.is_null() {
            unsafe { out_error.write(ffi_native_shell_owned_c_string(message)) };
        }
        return std::ptr::null_mut();
    };
    if !out_error.is_null() {
        unsafe { out_error.write(std::ptr::null_mut()) };
    }
    let capability_token = capability.addr();
    if !ffi_is_registry_token(capability_token, FFI_NATIVE_SHELL_CAPABILITY_TOKEN_TAG) {
        return refuse("Invalid shell process capability");
    }
    let capability = ffi_native_shell()
        .capabilities
        .get(&capability_token)
        .cloned();
    let (
        Some(capability),
        Some(command),
        Some(args),
        Some(environment_keys),
        Some(environment_values),
    ) = (
        capability,
        unsafe { ffi_native_shell_string(command) },
        unsafe { ffi_native_shell_strings(args, args_count) },
        unsafe { ffi_native_shell_strings(environment_keys, environment_count) },
        unsafe { ffi_native_shell_strings(environment_values, environment_count) },
    )
    else {
        return refuse("Invalid or retired capability, command, argument or environment");
    };
    let cwd = if cwd.is_null() {
        None
    } else {
        let Some(cwd) = (unsafe { ffi_native_shell_string(cwd) }) else {
            return refuse("Invalid working directory");
        };
        Some(cwd)
    };
    let environment = (!environment_keys.is_empty()).then(|| {
        environment_keys
            .into_iter()
            .zip(environment_values)
            .collect()
    });
    let options = flight_sdk::ShellProcessOptions { cwd, environment };
    let Some(token) = ffi_mint_registry_token(FFI_NATIVE_SHELL_PROCESS_TOKEN_TAG) else {
        return refuse("Shell process token space exhausted");
    };
    let mut process = match flight_sdk::spawn_shell_process(&capability, &command, &args, Some(&options)) {
        Ok(process) => process,
        Err(error) => return refuse(&error.message),
    };
    let entry = FfiNativeShellProcessEntry {
        exit: process.exit.clone(),
        stderr: std::sync::Mutex::new(std::mem::replace(
            &mut process.stderr,
            flight_sdk::create_readable_stream(Box::new(futures::io::empty())),
        )),
        stdin: std::sync::Mutex::new(Some(std::mem::replace(
            &mut process.stdin,
            flight_sdk::create_writable_stream(Box::new(futures::io::sink())),
        ))),
        stdout: std::sync::Mutex::new(std::mem::replace(
            &mut process.stdout,
            flight_sdk::create_readable_stream(Box::new(futures::io::empty())),
        )),
        terminate: process.terminate.clone(),
    };
    ffi_native_shell()
        .processes
        .insert(token, std::sync::Arc::new(entry));
    return std::ptr::without_provenance_mut(token);
}

#[doc = "flight-ffi section|FLIGHT_HOST_SHELL"]
#[doc = "flight-ffi contract|Writes at most length bytes to a process's piped stdin and returns the accepted count. Returns zero for zero bytes, closed stdin, invalid handles, malformed buffers, or write failure."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_write_native_shell_process_stdin(
    process: *const FfiNativeShellProcessHandle,
    bytes: *const std::ffi::c_void,
    length: usize,
) -> usize {
    let Some(process) = ffi_native_shell_process(process) else {
        return 0;
    };
    if bytes.is_null() && length != 0 {
        return 0;
    }
    let bytes = if bytes.is_null() {
        std::ptr::NonNull::<u8>::dangling().as_ptr()
    } else {
        bytes.cast::<u8>().cast_mut()
    };
    let bytes = unsafe { std::slice::from_raw_parts(bytes, length) };
    let mut stdin = process
        .stdin
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    let Some(stdin) = stdin.as_mut() else {
        return 0;
    };
    return futures::executor::block_on(flight_sdk::write_writable_stream(stdin, bytes))
        .unwrap_or(0);
}

#[doc = "flight-ffi section|FLIGHT_HOST_SHELL"]
#[doc = "flight-ffi contract|Flushes and closes a process's piped stdin. Returns true only for the first successful close of a live process stdin."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_close_native_shell_process_stdin(
    process: *const FfiNativeShellProcessHandle,
) -> bool {
    let Some(process) = ffi_native_shell_process(process) else {
        return false;
    };
    let stdin = process
        .stdin
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
        .take();
    let Some(mut stdin) = stdin else {
        return false;
    };
    return futures::executor::block_on(flight_sdk::close_writable_stream(&mut stdin)).is_ok();
}

fn ffi_read_native_shell_process(
    process: *const FfiNativeShellProcessHandle,
    bytes: *mut u8,
    length: usize,
    stderr: bool,
) -> usize {
    let Some(process) = ffi_native_shell_process(process) else {
        return 0;
    };
    if bytes.is_null() && length != 0 {
        return 0;
    }
    let bytes = if bytes.is_null() {
        std::ptr::NonNull::<u8>::dangling().as_ptr()
    } else {
        bytes
    };
    let bytes = unsafe { std::slice::from_raw_parts_mut(bytes, length) };
    let stream = if stderr {
        &process.stderr
    } else {
        &process.stdout
    };
    let mut stream = stream
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    return futures::executor::block_on(flight_sdk::read_readable_stream(bytes, &mut stream))
        .unwrap_or(0);
}

#[doc = "flight-ffi section|FLIGHT_HOST_SHELL"]
#[doc = "flight-ffi contract|Blocks until stdout yields bytes or EOF and returns the count copied into the caller's buffer. Zero is EOF or refusal."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_read_native_shell_process_stdout(
    process: *const FfiNativeShellProcessHandle,
    bytes: *mut u8,
    length: usize,
) -> usize {
    return ffi_read_native_shell_process(process, bytes, length, false);
}

#[doc = "flight-ffi section|FLIGHT_HOST_SHELL"]
#[doc = "flight-ffi contract|Blocks until stderr yields bytes or EOF and returns the count copied into the caller's buffer. Zero is EOF or refusal."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_read_native_shell_process_stderr(
    process: *const FfiNativeShellProcessHandle,
    bytes: *mut u8,
    length: usize,
) -> usize {
    return ffi_read_native_shell_process(process, bytes, length, true);
}

#[doc = "flight-ffi section|FLIGHT_HOST_SHELL"]
#[doc = "flight-ffi contract|Requests process termination. Repeated requests are harmless. Returns false only for an invalid, freed, or foreign process token."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_terminate_native_shell_process(
    process: *const FfiNativeShellProcessHandle,
) -> bool {
    let Some(process) = ffi_native_shell_process(process) else {
        return false;
    };
    (process.terminate)();
    return true;
}

#[doc = "flight-ffi section|FLIGHT_HOST_SHELL"]
#[doc = "flight-ffi contract|Blocks for process exit. On success has_code distinguishes a numeric exit code, and signal receives an owned literal signal name or NULL; free a non-NULL signal with flight_free_string. Returns false for invalid process or output pointers."]
#[doc = "flight-ffi ownership|owned-output|flight_free_string|std::ffi::c_char"]
#[doc = "flight-ffi lowering|param|code|out-values|code"]
#[doc = "flight-ffi lowering|param|has_code|out-values|has_code"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_wait_native_shell_process_exit(
    process: *const FfiNativeShellProcessHandle,
    code: *mut i32,
    has_code: *mut bool,
    out_values: *mut *mut std::ffi::c_char,
) -> bool {
    if code.is_null() || has_code.is_null() || out_values.is_null() {
        return false;
    }
    let Some(process) = ffi_native_shell_process(process) else {
        return false;
    };
    let status = futures::executor::block_on(process.exit.clone());
    let status = status
        .read()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    unsafe {
        *has_code = status.code.is_some();
        *code = status.code.unwrap_or_default();
        *out_values = status
            .signal
            .as_deref()
            .map_or(std::ptr::null_mut(), ffi_native_shell_owned_c_string);
    }
    return true;
}

#[doc = "flight-ffi section|FLIGHT_HOST_SHELL"]
#[doc = "flight-ffi contract|Releases an owned process token and its pipe handles. It does not implicitly terminate a live child. NULL, stale, forged, and foreign tokens are ignored."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_free_native_shell_process(
    process: *mut FfiNativeShellProcessHandle,
) {
    let token = process.addr();
    if !ffi_is_registry_token(token, FFI_NATIVE_SHELL_PROCESS_TOKEN_TAG) {
        return;
    }
    ffi_native_shell().processes.remove(&token);
}
