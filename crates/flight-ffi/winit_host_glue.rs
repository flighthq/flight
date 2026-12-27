// This file is included in the feature's generated host section. The legacy single-call handle is
// a compatibility owner over the explicit native loop/window pair; neither lane uses an ambient
// registry. Winit and all of its lent carriers remain confined to the creator thread.
pub struct FfiWinitHostHandle {
    _private: [u8; 0],
}

const FFI_WINIT_LEGACY_MAGIC: u64 = 0x464C_574C_4547_3031;

#[repr(C, align(256))]
struct FfiWinitHostEntry {
    magic: std::cell::Cell<u64>,
    created_thread: std::thread::ThreadId,
    event_loop: std::cell::Cell<*mut FfiNativeEventLoopHandle>,
    window: std::cell::Cell<*mut FfiNativeWindowHandle>,
}

fn ffi_find_winit_host(token: usize) -> Option<&'static FfiWinitHostEntry> {
    let pointer = ffi_resolve_direct_handle::<FfiWinitHostEntry>(token, FFI_WINIT_HOST_TOKEN_TAG)?;
    let entry = unsafe { pointer.as_ref() }?;
    if entry.magic.get() != FFI_WINIT_LEGACY_MAGIC
        || entry.created_thread != std::thread::current().id()
    {
        return None;
    }
    return Some(entry);
}

fn ffi_get_winit_carrier(host: *mut FfiWinitHostHandle, tag: usize) -> Option<usize> {
    let window = ffi_find_winit_host(host.addr())?.window.get();
    let pointer = match tag {
        FFI_WINIT_APP_LOCALE_TOKEN_TAG => ffi_get_native_window_carrier::<flight_sdk::HostAppLocaleCapability>(window).addr(),
        FFI_WINIT_APP_LOOP_TOKEN_TAG => ffi_get_native_window_carrier::<flight_sdk::HostAppLoopCapability>(window).addr(),
        FFI_WINIT_DEVICE_TOKEN_TAG => ffi_get_native_window_carrier::<flight_sdk::WgpuDevice>(window).addr(),
        FFI_WINIT_ELEMENT_FULLSCREEN_TOKEN_TAG => ffi_get_native_window_carrier::<flight_sdk::HostElementFullscreenCapability>(window).addr(),
        FFI_WINIT_INPUT_TOKEN_TAG => ffi_get_native_window_carrier::<flight_sdk::HostInputIngressCapability>(window).addr(),
        FFI_WINIT_INPUT_SOURCE_TOKEN_TAG => ffi_get_native_window_carrier::<flight_sdk::InputIngressSource>(window).addr(),
        FFI_WINIT_LIFECYCLE_TOKEN_TAG => ffi_get_native_window_carrier::<flight_sdk::HostLifecycleCapability>(window).addr(),
        FFI_WINIT_POWER_TOKEN_TAG => ffi_get_native_window_carrier::<flight_sdk::HostPowerCapabilities>(window).addr(),
        FFI_WINIT_POWER_KEEP_AWAKE_TOKEN_TAG => ffi_get_native_window_carrier::<flight_sdk::HostPowerKeepAwakeCapability>(window).addr(),
        FFI_WINIT_RENDER_TARGET_TOKEN_TAG => ffi_get_native_window_carrier::<flight_sdk::WgpuRenderTarget>(window).addr(),
        FFI_WINIT_SHELL_EXTERNAL_TOKEN_TAG => ffi_get_native_window_carrier::<flight_sdk::HostShellExternalCapability>(window).addr(),
        FFI_WINIT_SURFACE_TOKEN_TAG => ffi_get_native_window_carrier::<flight_sdk::SurfaceRef>(window).addr(),
        FFI_WINIT_WGPU_TOKEN_TAG => ffi_get_native_window_carrier::<flight_sdk::HostWgpuCapability>(window).addr(),
        _ => 0,
    };
    return (pointer != 0).then_some(pointer);
}

fn ffi_clone_winit_window_target<T: 'static>(
    host: *mut FfiWinitHostHandle,
) -> *mut std::ffi::c_void {
    return ffi_find_winit_host(host.addr())
        .and_then(|entry| {
            let handle = ffi_get_native_window_carrier::<flight_sdk::Ref<T>>(entry.window.get());
            return ffi_resolve_native_window_carrier(handle);
        })
        .map_or(std::ptr::null_mut(), |target| {
            Box::into_raw(Box::new(target)).cast()
        });
}

fn ffi_get_winit_window_carrier<T: 'static>(host: *mut FfiWinitHostHandle) -> *const T {
    return ffi_find_winit_host(host.addr()).map_or(std::ptr::null(), |entry| {
        ffi_get_native_window_carrier(entry.window.get())
    });
}

fn ffi_resolve_winit_window_carrier<T: Clone + 'static>(handle: *const T) -> Option<T> {
    return ffi_resolve_native_window_carrier(handle);
}

fn ffi_resolve_winit_lent_app_loop(
    handle: *const flight_sdk::HostAppLoopCapability,
) -> Option<flight_sdk::HostAppLoopCapability> {
    return ffi_resolve_native_window_carrier(handle);
}

fn ffi_resolve_winit_lent_app_locale(
    handle: *const flight_sdk::HostAppLocaleCapability,
) -> Option<flight_sdk::HostAppLocaleCapability> {
    return ffi_resolve_native_window_carrier(handle);
}

fn ffi_resolve_winit_lent_message_dialog(
    handle: *const flight_sdk::HostMessageDialogCapability,
) -> Option<flight_sdk::HostMessageDialogCapability> {
    return ffi_resolve_native_window_carrier(handle);
}

fn ffi_resolve_winit_lent_app_path(
    handle: *const flight_sdk::HostAppPathCapability,
) -> Option<flight_sdk::HostAppPathCapability> {
    return ffi_resolve_native_window_carrier(handle);
}

fn ffi_resolve_winit_lent_capability(
    handle: *const flight_sdk::HostWgpuCapability,
) -> Option<flight_sdk::HostWgpuCapability> {
    return ffi_resolve_native_window_carrier(handle);
}

fn ffi_resolve_winit_lent_device(
    handle: *const flight_sdk::WgpuDevice,
) -> Option<flight_sdk::WgpuDevice> {
    return ffi_resolve_native_window_carrier(handle);
}

fn ffi_resolve_winit_lent_element_fullscreen(
    handle: *const flight_sdk::HostElementFullscreenCapability,
) -> Option<flight_sdk::HostElementFullscreenCapability> {
    return ffi_resolve_native_window_carrier(handle);
}

fn ffi_resolve_winit_lent_input(
    handle: *const flight_sdk::HostInputIngressCapability,
) -> Option<flight_sdk::HostInputIngressCapability> {
    return ffi_resolve_native_window_carrier(handle);
}

fn ffi_resolve_winit_lent_input_source(
    handle: *const flight_sdk::InputIngressSource,
) -> Option<flight_sdk::InputIngressSource> {
    return ffi_resolve_native_window_carrier(handle);
}

fn ffi_resolve_winit_lent_lifecycle(
    handle: *const flight_sdk::HostLifecycleCapability,
) -> Option<flight_sdk::HostLifecycleCapability> {
    return ffi_resolve_native_window_carrier(handle);
}

fn ffi_resolve_winit_lent_keep_awake(
    handle: *const flight_sdk::HostPowerKeepAwakeCapability,
) -> Option<flight_sdk::HostPowerKeepAwakeCapability> {
    return ffi_resolve_native_window_carrier(handle);
}

fn ffi_resolve_winit_lent_shell_external(
    handle: *const flight_sdk::HostShellExternalCapability,
) -> Option<flight_sdk::HostShellExternalCapability> {
    return ffi_resolve_native_window_carrier(handle);
}

fn ffi_resolve_winit_lent_render_target(
    handle: *const flight_sdk::WgpuRenderTarget,
) -> Option<flight_sdk::WgpuRenderTarget> {
    return ffi_resolve_native_window_carrier(handle);
}

fn ffi_resolve_winit_lent_surface(
    handle: *const flight_sdk::SurfaceRef,
) -> Option<flight_sdk::SurfaceRef> {
    return ffi_resolve_native_window_carrier(handle);
}

fn ffi_with_winit_host<R>(
    entry: &FfiWinitHostEntry,
    call: impl FnOnce(&flight_host_winit::WinitHost) -> Option<R>,
) -> Option<R> {
    let pointer = ffi_native_window_pointer(entry.window.get())?;
    let owner = unsafe { pointer.as_ref() }?;
    let host = native_loop::borrow_winit_native_window(&owner.window)?;
    return call(&host);
}

fn ffi_with_winit_host_mut<R>(
    entry: &FfiWinitHostEntry,
    call: impl FnOnce(&mut flight_host_winit::WinitHost) -> Option<R>,
) -> Option<R> {
    let pointer = ffi_native_window_pointer(entry.window.get())?;
    let owner = unsafe { pointer.as_ref() }?;
    let mut host = native_loop::borrow_winit_native_window_mut(&owner.window)?;
    return call(&mut host);
}

fn ffi_winit_operation<T>(call: impl FnOnce() -> Option<T>) -> Option<T> {
    return std::panic::catch_unwind(std::panic::AssertUnwindSafe(call))
        .ok()
        .flatten();
}

fn ffi_populate_winit_native_window(pointer: *mut FfiNativeWindowOwner) -> Option<()> {
    let owner = unsafe { pointer.as_ref() }?;
    let host = native_loop::borrow_winit_native_window(&owner.window)?;
    ffi_native_window_lend(
        pointer,
        flight_host_winit::get_winit_host_app_loop_capability(&host).clone(),
    )?;
    ffi_native_window_lend(
        pointer,
        flight_host_winit::get_winit_host_app_locale_capability(&host).clone(),
    )?;
    ffi_native_window_lend(
        pointer,
        flight_host_winit::get_winit_host_message_dialog(&host).clone(),
    )?;
    ffi_native_window_lend(
        pointer,
        flight_host_winit::get_winit_host_app_path_capability(&host).clone(),
    )?;
    ffi_native_window_lend(
        pointer,
        flight_host_winit::get_winit_host_element_fullscreen_capability(&host).clone(),
    )?;
    ffi_native_window_lend(
        pointer,
        flight_host_winit::get_winit_host_input_ingress_capability(&host).clone(),
    )?;
    ffi_native_window_lend(
        pointer,
        flight_host_winit::get_winit_host_input_source(&host).clone(),
    )?;
    ffi_native_window_lend(
        pointer,
        flight_host_winit::get_winit_host_lifecycle_capability(&host).clone(),
    )?;
    let power = flight_host_winit::get_winit_host_power_capabilities(&host);
    ffi_native_window_lend(pointer, power.clone())?;
    if let Some(capability) = &power.keep_awake {
        ffi_native_window_lend(pointer, capability.clone())?;
    }
    ffi_native_window_lend(
        pointer,
        flight_host_winit::get_winit_host_shell_external_capability(&host).clone(),
    )?;
    ffi_native_window_lend(pointer, flight_host_winit::create_winit_host_surface(&host))?;
    if let Some(device) = flight_host_winit::get_winit_host_wgpu_device(&host) {
        ffi_native_window_lend(pointer, flight_host_winit::get_winit_host_wgpu_capability(&host).clone())?;
        ffi_native_window_lend(pointer, device.clone())?;
    }
    if let Some(capability) = flight_host_winit::get_winit_host_surface_resize_capability(&host) {
        ffi_native_window_lend(pointer, capability.clone())?;
    }
    if let Some(capability) = flight_host_winit::get_winit_host_surface_display_capability(&host) {
        ffi_native_window_lend(pointer, capability.clone())?;
    }
    ffi_native_window_lend(
        pointer,
        flight_host_winit::get_winit_host_input_cursor_position_capability(&host).clone(),
    )?;
    ffi_native_window_lend(
        pointer,
        flight_host_winit::get_winit_host_input_drop_file_capability(&host).clone(),
    )?;
    ffi_native_window_lend(
        pointer,
        flight_host_winit::get_winit_host_input_focus_capability(&host).clone(),
    )?;
    ffi_native_window_lend(
        pointer,
        flight_host_winit::get_winit_host_input_pointer_lock_capability(&host).clone(),
    )?;
    ffi_native_window_lend(
        pointer,
        flight_host_winit::get_winit_host_input_target(&host).clone(),
    )?;
    ffi_native_window_lend(
        pointer,
        flight_host_winit::get_winit_host_input_text_input_capability(&host).clone(),
    )?;
    if let Some(capability) =
        flight_host_winit::get_winit_host_screen_display_mode_capability(&host)
    {
        ffi_native_window_lend(pointer, capability.clone())?;
    }
    let window = flight_host_winit::get_winit_host_window_capabilities(&host);
    ffi_native_window_lend(
        pointer,
        window.clone(),
    )?;
    if let Some(capability) = &window.appearance {
        ffi_native_window_lend(pointer, capability.clone())?;
    }
    if let Some(capability) = &window.attention {
        ffi_native_window_lend(pointer, capability.clone())?;
    }
    if let Some(capability) = &window.focus {
        ffi_native_window_lend(pointer, capability.clone())?;
    }
    if let Some(capability) = &window.fullscreen {
        ffi_native_window_lend(pointer, capability.clone())?;
    }
    if let Some(capability) = &window.geometry {
        ffi_native_window_lend(pointer, capability.clone())?;
    }
    if let Some(capability) = &window.lifecycle {
        ffi_native_window_lend(pointer, capability.clone())?;
    }
    if let Some(capability) = &window.size_constraints {
        ffi_native_window_lend(pointer, capability.clone())?;
    }
    if let Some(capability) = &window.state {
        ffi_native_window_lend(pointer, capability.clone())?;
    }
    if let Some(capability) = &window.visibility {
        ffi_native_window_lend(pointer, capability.clone())?;
    }
    if let Some(capability) = &window.z_order {
        ffi_native_window_lend(pointer, capability.clone())?;
    }
    ffi_native_window_lend(
        pointer,
        flight_host_winit::get_winit_host_native_window(&host).clone(),
    )?;
    return Some(());
}

#[doc = "flight-ffi section|FLIGHT_HOST_WINIT"]
#[doc = "flight-ffi contract|Creates a directly owned winit event-loop handle on the OS main thread without a window, callback, hidden thread or ambient registry. Create any number of winit native windows on it; they share winit's one event loop and each receives only its own window events. Pump explicitly, destroy every window, then destroy the loop. Returns NULL only when the aligned owner cannot be represented. Winit refuses a second event loop for the life of the process, so the first window fails once another owner has claimed it."]
#[doc = "flight-ffi ownership|owned-return|flight_free_native_event_loop|FfiNativeEventLoopHandle"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_create_winit_native_event_loop(
) -> *mut FfiNativeEventLoopHandle {
    return ffi_create_native_event_loop(FfiNativeBackendKind::Winit);
}

// Creates one window on the loop owner's shared winit event loop, claiming winit's loop for the
// owner on its first window. Every later window shares that loop.
fn ffi_create_winit_event_loop_host(
    event_loop: *mut FfiNativeEventLoopHandle,
    options: &flight_host_winit::WinitHostOptions,
) -> Result<native_loop::NativeWindow, FfiWindowFailure> {
    let owner = ffi_native_event_loop_pointer(event_loop)
        .and_then(|pointer| unsafe { pointer.as_ref() })
        .ok_or_else(|| FfiWindowFailure::local("event-loop", "the winit native event loop is invalid, busy or wrong-thread"))?;
    return native_loop::create_winit_native_window_detailed(&owner.event_loop, options);
}

#[doc = "flight-ffi section|FLIGHT_HOST_WINIT"]
#[doc = "flight-ffi contract|Creates one winit WGPU window as a direct child of a winit native event loop on the OS main thread. title is borrowed UTF-8 and NULL selects Flight. Dimensions are nonzero logical pixels. power_preference is 0 none, 1 low power or 2 high performance. Flight owns the native window and WGPU presentation state, starts no thread and presents only through existing Flight surface/render-target APIs. On failure returns NULL and writes an owned diagnostic through optional out_error; release it with flight_free_string."]
#[doc = "flight-ffi ownership|owned-return|flight_free_native_window|FfiNativeWindowHandle"]
#[doc = "flight-ffi nullable|title,out_error"]
#[doc = "flight-ffi lowering|releases|out_error|flight_free_string"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_create_winit_native_window(
    event_loop: *mut FfiNativeEventLoopHandle,
    title: *const std::ffi::c_char,
    width: u32,
    height: u32,
    visible: bool,
    power_preference: u32,
    out_error: *mut *mut std::ffi::c_char,
) -> *mut FfiNativeWindowHandle {
    unsafe { flight_create_winit_native_window_with_transparency(event_loop, title, width, height, visible, false, power_preference, out_error) }
}

#[doc = "flight-ffi section|FLIGHT_HOST_WINIT"]
#[doc = "flight-ffi contract|The transparent flag requests per-pixel alpha. Creates one winit WGPU window as a direct child of a winit native event loop on the OS main thread. title is borrowed UTF-8 and NULL selects Flight. Dimensions are nonzero logical pixels. power_preference is 0 none, 1 low power or 2 high performance. Flight owns the native window and WGPU presentation state, starts no thread and presents only through existing Flight surface/render-target APIs. On failure returns NULL and writes an owned diagnostic through optional out_error; release it with flight_free_string."]
#[doc = "flight-ffi ownership|owned-return|flight_free_native_window|FfiNativeWindowHandle"]
#[doc = "flight-ffi nullable|title,out_error"]
#[doc = "flight-ffi lowering|releases|out_error|flight_free_string"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_create_winit_native_window_with_transparency(
    event_loop: *mut FfiNativeEventLoopHandle,
    title: *const std::ffi::c_char,
    width: u32,
    height: u32,
    visible: bool,
    transparent: bool,
    power_preference: u32,
    out_error: *mut *mut std::ffi::c_char,
) -> *mut FfiNativeWindowHandle {
    let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        if !ffi_native_event_loop_accepts(event_loop, FfiNativeBackendKind::Winit) {
            return Err(FfiWindowFailure::local("event-loop", "the winit native event loop is invalid, busy or wrong-thread"));
        }
        let preference = match power_preference {
            0 => flight_host_winit::WinitHostPowerPreference::None,
            1 => flight_host_winit::WinitHostPowerPreference::LowPower,
            2 => flight_host_winit::WinitHostPowerPreference::HighPerformance,
            _ => return Err(FfiWindowFailure::local("options", format!("unknown winit power preference {power_preference}"))),
        };
        if width == 0 || height == 0 {
            return Err(FfiWindowFailure::local("options", "winit native-window dimensions must be nonzero"));
        }
        let title = if title.is_null() {
            None
        } else {
            Some(unsafe { std::ffi::CStr::from_ptr(title) }
                .to_str()
                .map_err(|_| FfiWindowFailure::local("options", "winit native-window title is not UTF-8"))?)
        };
        let options = flight_host_winit::WinitHostOptions {
            transparent,
            power_preference: preference,
            ..flight_host_winit::create_winit_window_options(
                title,
                f64::from(width),
                f64::from(height),
                visible,
            )
        };
        ffi_open_winit_window(event_loop, &options)
    }));
    unsafe { ffi_finish_window_creation(event_loop, out_error, result, "winit native window creation panicked") }
}

#[doc = "flight-ffi section|FLIGHT_HOST_WINIT"]
#[doc = "flight-ffi contract|Creates a native wgpu window on the OS main thread. title is borrowed UTF-8 and NULL selects Flight. Dimensions are nonzero logical pixels. power_preference is a WinitHostPowerPreference: 0 none, 1 low power, 2 high performance; it is a hint, and flight_get_winit_host_adapter_name reports the adapter chosen. Returns NULL on invalid options or unavailable window or adapter. This is an opaque creator-thread token. Winit supports one event loop per process."]
#[doc = "flight-ffi ownership|owned-return|flight_free_winit_host|FfiWinitHostHandle"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_create_winit_host(
    title: *const std::ffi::c_char,
    width: u32,
    height: u32,
    visible: bool,
    power_preference: u32,
) -> *mut FfiWinitHostHandle {
    unsafe { flight_create_winit_host_with_transparency(title, width, height, visible, false, power_preference) }
}

#[doc = "flight-ffi section|FLIGHT_HOST_WINIT"]
#[doc = "flight-ffi contract|The transparent flag requests per-pixel alpha. Creates a native wgpu window on the OS main thread. title is borrowed UTF-8 and NULL selects Flight. Dimensions are nonzero logical pixels. power_preference is a WinitHostPowerPreference: 0 none, 1 low power, 2 high performance; it is a hint, and flight_get_winit_host_adapter_name reports the adapter chosen. Returns NULL on invalid options or unavailable window or adapter. This is an opaque creator-thread token. Winit supports one event loop per process."]
#[doc = "flight-ffi ownership|owned-return|flight_free_winit_host|FfiWinitHostHandle"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_create_winit_host_with_transparency(
    title: *const std::ffi::c_char,
    width: u32,
    height: u32,
    visible: bool,
    transparent: bool,
    power_preference: u32,
) -> *mut FfiWinitHostHandle {
    ffi_create_winit_compat(|event_loop| unsafe {
            flight_create_winit_native_window_with_transparency(
                event_loop,
                title,
                width,
                height,
                visible,
                transparent,
                power_preference,
                std::ptr::null_mut(),
            )
    })
}

fn ffi_create_winit_compat(
    open: impl FnOnce(*mut FfiNativeEventLoopHandle) -> *mut FfiNativeWindowHandle,
) -> *mut FfiWinitHostHandle {
    return ffi_winit_operation(|| {
        let event_loop = unsafe { flight_create_winit_native_event_loop() };
        if event_loop.is_null() {
            return None;
        }
        let window = open(event_loop);
        if window.is_null() {
            let _ = unsafe { flight_destroy_native_event_loop(event_loop) };
            return None;
        }
        let pointer = Box::into_raw(Box::new(FfiWinitHostEntry {
            magic: std::cell::Cell::new(FFI_WINIT_LEGACY_MAGIC),
            created_thread: std::thread::current().id(),
            event_loop: std::cell::Cell::new(event_loop),
            window: std::cell::Cell::new(window),
        }));
        let Some(token) = ffi_tag_direct_handle(pointer, FFI_WINIT_HOST_TOKEN_TAG) else {
            let _ = unsafe { flight_destroy_native_window(window) };
            let _ = unsafe { flight_destroy_native_event_loop(event_loop) };
            unsafe { drop(Box::from_raw(pointer)) };
            return None;
        };
        return Some(token);
    })
    .map_or(std::ptr::null_mut(), std::ptr::without_provenance_mut);
}

#[doc = "flight-ffi section|FLIGHT_HOST_WINIT"]
#[doc = "flight-ffi contract|Lends one canonical screen render target for the host window. Use it with begin, end and submit to present. Returns NULL if the host is stale or belongs to another thread. Every call on the live host returns the same target token."]
#[doc = "flight-ffi ownership|borrowed|the host is not destroyed; flight_destroy_winit_host releases it"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_create_winit_host_render_target(
    host: *mut FfiWinitHostHandle,
) -> *const flight_sdk::WgpuRenderTarget {
    let Some(owner) = ffi_find_winit_host(host.addr()) else {
        return std::ptr::null();
    };
    return unsafe { flight_create_native_window_render_target(owner.window.get()) };
}

#[doc = "flight-ffi section|FLIGHT_HOST_WINIT"]
#[doc = "flight-ffi contract|Lends the canonical window surface. Returns NULL on invalid, stale or wrong-thread host."]
#[doc = "flight-ffi ownership|borrowed|the host is not destroyed; flight_destroy_winit_host releases it"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_create_winit_host_surface(
    host: *mut FfiWinitHostHandle,
) -> *const flight_sdk::SurfaceRef {
    return ffi_get_winit_carrier(host, FFI_WINIT_SURFACE_TOKEN_TAG)
        .map_or(std::ptr::null(), std::ptr::without_provenance);
}

#[doc = "flight-ffi section|FLIGHT_HOST_WINIT"]
#[doc = "flight-ffi contract|Releases the native window and invalidates every lent token before teardown. The device survives while dependent render states or frames hold it. Returns false for an invalid, stale or wrong-thread host, or during a pump callback. After a callback returns the creator can retry. A panic during teardown returns false and the released token stays stale."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_destroy_winit_host(host: *mut FfiWinitHostHandle) -> bool {
    return ffi_winit_operation(|| {
        let entry = ffi_find_winit_host(host.addr())?;
        let window = entry.window.get();
        if !window.is_null() {
            if !unsafe { flight_destroy_native_window(window) } {
                return None;
            }
            entry.window.set(std::ptr::null_mut());
        }
        let event_loop = entry.event_loop.get();
        if !event_loop.is_null() {
            if !unsafe { flight_destroy_native_event_loop(event_loop) } {
                return None;
            }
            entry.event_loop.set(std::ptr::null_mut());
        }
        entry.magic.set(0);
        let pointer = ffi_resolve_direct_handle::<FfiWinitHostEntry>(
            host.addr(),
            FFI_WINIT_HOST_TOKEN_TAG,
        )?;
        unsafe { drop(Box::from_raw(pointer)) };
        return Some(());
    })
    .is_some();
}

#[doc = "flight-ffi section|FLIGHT_HOST_WINIT"]
#[doc = "flight-ffi contract|Releases the owned window host on its creator thread outside a pump callback. Use flight_destroy_winit_host to check whether teardown succeeded."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_free_winit_host(host: *mut FfiWinitHostHandle) {
    unsafe { flight_destroy_winit_host(host) };
}

#[doc = "flight-ffi section|FLIGHT_HOST_WINIT"]
#[doc = "flight-ffi ownership|borrowed|the host is not destroyed; flight_destroy_winit_host releases it"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_get_winit_host_app_loop_capability(
    host: *mut FfiWinitHostHandle,
) -> *const flight_sdk::HostAppLoopCapability {
    return ffi_get_winit_carrier(host, FFI_WINIT_APP_LOOP_TOKEN_TAG)
        .map_or(std::ptr::null(), std::ptr::without_provenance);
}

#[doc = "flight-ffi section|FLIGHT_HOST_WINIT"]
#[doc = "flight-ffi contract|Lends the HostAppLocaleCapability snapshot captured when the native host was created. Returns NULL for an invalid, stale or wrong-thread host."]
#[doc = "flight-ffi ownership|borrowed|the host is not destroyed; flight_destroy_winit_host releases it"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_get_winit_host_app_locale_capability(
    host: *mut FfiWinitHostHandle,
) -> *const flight_sdk::HostAppLocaleCapability {
    return ffi_get_winit_carrier(host, FFI_WINIT_APP_LOCALE_TOKEN_TAG)
        .map_or(std::ptr::null(), std::ptr::without_provenance);
}

#[doc = "flight-ffi section|FLIGHT_HOST_WINIT"]
#[doc = "flight-ffi contract|Returns an owned UTF-8 preferred locale by zero-based preference order. Stop at NULL, also returned for an invalid, stale or wrong-thread host."]
#[doc = "flight-ffi ownership|owned-return|flight_free_string|std::ffi::c_char"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_get_winit_host_preferred_locale(
    host: *mut FfiWinitHostHandle,
    index: u32,
) -> *mut std::ffi::c_char {
    let capability = unsafe { flight_get_winit_host_app_locale_capability(host) };
    return ffi_preferred_locale(capability, index);
}

#[doc = "flight-ffi section|FLIGHT_HOST_WINIT"]
#[doc = "flight-ffi contract|Lends the host window identity on its creator thread for flight_get_native_window_descriptor. Returns NULL for a refused host."]
#[doc = "flight-ffi ownership|borrowed|the winit host remains live"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_get_winit_host_native_window(
    host: *mut FfiWinitHostHandle,
) -> *const flight_sdk::NativeWindowHandle {
    return ffi_get_winit_window_carrier(host);
}

fn ffi_winit_pointer_window(host: *mut FfiWinitHostHandle) -> *mut FfiNativeWindowHandle {
    return ffi_find_winit_host(host.addr()).map_or(std::ptr::null_mut(), |entry| entry.window.get());
}

#[doc = "flight-ffi section|FLIGHT_HOST_WINIT"]
#[doc = "flight-ffi contract|Requests pointer lock (true) or release (false) for the host window and returns true when the request is accepted; poll then collects its outcome. On the host's creator thread the change is applied in the call, so the outcome is ready to poll at once; from another thread it settles on a later pump. Returns false and requests nothing for an invalid, stale or wrong-thread host, or while an earlier outcome is still unread."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_request_winit_host_pointer_lock(
    host: *mut FfiWinitHostHandle,
    enabled: bool,
) -> bool {
    return unsafe { flight_request_native_window_pointer_lock(ffi_winit_pointer_window(host), enabled) };
}

#[doc = "flight-ffi section|FLIGHT_HOST_WINIT"]
#[doc = "flight-ffi contract|Polls without blocking and consumes a completed outcome once: 0 success, 1 unavailable, 2 denied, 3 failed, 4 target missing. Returns -1 while the request is still pending (only for a request made off the creator thread and not yet pumped), and -2 for an invalid host or when no request is outstanding."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_poll_winit_host_pointer_lock(
    host: *mut FfiWinitHostHandle,
) -> i32 {
    return unsafe { flight_poll_native_window_pointer_lock(ffi_winit_pointer_window(host)) };
}

#[doc = "flight-ffi section|FLIGHT_HOST_WINIT"]
#[doc = "flight-ffi contract|True from an accepted lock or release request until poll collects its outcome, including an outcome that settled in the request call. Never polls or consumes the outcome. False for an invalid or wrong-thread host, and when no request is outstanding."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_is_winit_host_pointer_lock_pending(
    host: *mut FfiWinitHostHandle,
) -> bool {
    unsafe { flight_is_native_window_pointer_lock_pending(ffi_winit_pointer_window(host)) }
}

#[doc = "flight-ffi section|FLIGHT_HOST_WINIT"]
#[doc = "flight-ffi contract|Lends the winit host message dialog on its creator thread. A stale or invalid host returns NULL."]
#[doc = "flight-ffi ownership|borrowed|the host remains live"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_get_winit_host_message_dialog(
    host: *mut FfiWinitHostHandle,
) -> *const flight_sdk::HostMessageDialogCapability {
    let Some(entry) = ffi_find_winit_host(host.addr()) else { return std::ptr::null(); };
    return ffi_get_native_window_carrier(entry.window.get());
}

#[doc = "flight-ffi section|FLIGHT_HOST_WINIT"]
#[doc = "flight-ffi contract|Lends the HostAppPathCapability snapshot captured when the native host was created. Returns NULL for an invalid, stale or wrong-thread host."]
#[doc = "flight-ffi ownership|borrowed|the host is not destroyed; flight_destroy_winit_host releases it"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_get_winit_host_app_path_capability(
    host: *mut FfiWinitHostHandle,
) -> *const flight_sdk::HostAppPathCapability {
    let Some(entry) = ffi_find_winit_host(host.addr()) else { return std::ptr::null(); };
    return ffi_get_native_window_carrier(entry.window.get());
}

#[doc = "flight-ffi section|FLIGHT_HOST_WINIT"]
#[doc = "flight-ffi contract|Sets the native window cursor from a borrowed UTF-8 CSS cursor name. NULL restores the platform default, `none` hides the cursor and an unknown name uses the default. Returns false for invalid UTF-8 or an invalid, stale or wrong-thread host."]
#[doc = "flight-ffi nullable|cursor"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_set_winit_host_cursor(
    host: *mut FfiWinitHostHandle,
    cursor: *const std::ffi::c_char,
) -> bool {
    return ffi_winit_operation(|| {
        let cursor = if cursor.is_null() {
            None
        } else {
            Some(unsafe { std::ffi::CStr::from_ptr(cursor) }.to_str().ok()?)
        };
        let entry = ffi_find_winit_host(host.addr())?;
        return ffi_with_winit_host(entry, |host| {
            flight_host_winit::get_winit_host_cursor_backend(host).set_cursor(cursor);
            Some(())
        });
    })
    .is_some();
}

#[doc = "flight-ffi section|FLIGHT_HOST_WINIT"]
#[doc = "flight-ffi contract|Lends the HostElementFullscreenCapability for the winit host window on its creator thread. It accepts only the target from flight_get_winit_host_fullscreen_target and reports deduplicated native fullscreen transitions. Returns NULL for an invalid, stale or wrong-thread host."]
#[doc = "flight-ffi ownership|borrowed|the host is not destroyed; flight_destroy_winit_host releases it"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_get_winit_host_element_fullscreen_capability(
    host: *mut FfiWinitHostHandle,
) -> *const flight_sdk::HostElementFullscreenCapability {
    return ffi_get_winit_carrier(host, FFI_WINIT_ELEMENT_FULLSCREEN_TOKEN_TAG)
        .map_or(std::ptr::null(), std::ptr::without_provenance);
}

#[doc = "flight-ffi section|FLIGHT_HOST_WINIT"]
#[doc = "flight-ffi contract|Returns a fresh owned share of the FullscreenTargetHandle naming the winit host window, the one target its element fullscreen capability accepts. Returns NULL for an invalid, stale or wrong-thread host."]
#[doc = "flight-ffi ownership|owned-return|flight_free_fullscreen_target_handle_ref|flight_sdk::Ref<flight_sdk::FullscreenTargetHandle>"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_get_winit_host_fullscreen_target(
    host: *mut FfiWinitHostHandle,
) -> *mut std::ffi::c_void {
    return ffi_winit_operation(|| {
        let entry = ffi_find_winit_host(host.addr())?;
        return ffi_with_winit_host(entry, |host| {
            Some(
                Box::into_raw(Box::new(
                    flight_host_winit::get_winit_host_fullscreen_target(host).clone(),
                ))
                .cast::<std::ffi::c_void>(),
            )
        });
    })
    .unwrap_or(std::ptr::null_mut());
}

#[doc = "flight-ffi section|FLIGHT_HOST_WINIT"]
#[doc = "flight-ffi ownership|borrowed|the host is not destroyed; flight_destroy_winit_host releases it"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_get_winit_host_input_ingress_capability(
    host: *mut FfiWinitHostHandle,
) -> *const flight_sdk::HostInputIngressCapability {
    return ffi_get_winit_carrier(host, FFI_WINIT_INPUT_TOKEN_TAG)
        .map_or(std::ptr::null(), std::ptr::without_provenance);
}

#[doc = "flight-ffi section|FLIGHT_HOST_WINIT"]
#[doc = "flight-ffi ownership|borrowed|the host is not destroyed; flight_destroy_winit_host releases it"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_get_winit_host_input_source(
    host: *mut FfiWinitHostHandle,
) -> *const flight_sdk::InputIngressSource {
    return ffi_get_winit_carrier(host, FFI_WINIT_INPUT_SOURCE_TOKEN_TAG)
        .map_or(std::ptr::null(), std::ptr::without_provenance);
}

#[doc = "flight-ffi section|FLIGHT_HOST_WINIT"]
#[doc = "flight-ffi ownership|borrowed|the host is not destroyed; flight_destroy_winit_host releases it"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_get_winit_host_lifecycle_capability(
    host: *mut FfiWinitHostHandle,
) -> *const flight_sdk::HostLifecycleCapability {
    return ffi_get_winit_carrier(host, FFI_WINIT_LIFECYCLE_TOKEN_TAG)
        .map_or(std::ptr::null(), std::ptr::without_provenance);
}

#[doc = "flight-ffi section|FLIGHT_HOST_WINIT"]
#[doc = "flight-ffi contract|Lends the winit window host's HostPowerCapabilities on its creator thread. Returns NULL for an invalid, stale or wrong-thread host."]
#[doc = "flight-ffi ownership|borrowed|the host is not destroyed; flight_destroy_winit_host releases it"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_get_winit_host_power_capabilities(
    host: *mut FfiWinitHostHandle,
) -> *const flight_sdk::HostPowerCapabilities {
    return ffi_get_winit_carrier(host, FFI_WINIT_POWER_TOKEN_TAG)
        .map_or(std::ptr::null(), std::ptr::without_provenance);
}

#[doc = "flight-ffi section|FLIGHT_HOST_WINIT"]
#[doc = "flight-ffi contract|Lends the winit window host's HostPowerKeepAwakeCapability on its creator thread. Returns NULL when display inhibition is unavailable or the host is invalid, stale or on another thread."]
#[doc = "flight-ffi ownership|borrowed|the host is not destroyed; flight_destroy_winit_host releases it"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_get_winit_host_power_keep_awake_capability(
    host: *mut FfiWinitHostHandle,
) -> *const flight_sdk::HostPowerKeepAwakeCapability {
    return ffi_get_winit_carrier(host, FFI_WINIT_POWER_KEEP_AWAKE_TOKEN_TAG)
        .map_or(std::ptr::null(), std::ptr::without_provenance);
}

#[doc = "flight-ffi section|FLIGHT_HOST_WINIT"]
#[doc = "flight-ffi contract|Changes display sleep inhibition through the borrowed Winit keep-awake capability on the window's creator thread. True means the requested state took effect or was already set. Returns false for an invalid, stale or wrong-thread capability, or if the native change failed."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_set_winit_host_display_keep_awake(
    capability: *const flight_sdk::HostPowerKeepAwakeCapability,
    enabled: bool,
) -> bool {
    let Some(capability) = ffi_resolve_winit_lent_keep_awake(capability) else {
        return false;
    };
    return crate::async_callback::set_ffi_native_display_keep_awake(&capability, enabled);
}

#[doc = "flight-ffi section|FLIGHT_HOST_WINIT"]
#[doc = "flight-ffi contract|Lends the HostShellExternalCapability backed by the native system URL handler. Pass it to flight_open_shell_external_url with an explicit scheme policy. Returns NULL for an invalid, stale or wrong-thread host."]
#[doc = "flight-ffi ownership|borrowed|the host is not destroyed; flight_destroy_winit_host releases it"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_get_winit_host_shell_external_capability(
    host: *mut FfiWinitHostHandle,
) -> *const flight_sdk::HostShellExternalCapability {
    return ffi_get_winit_carrier(host, FFI_WINIT_SHELL_EXTERNAL_TOKEN_TAG)
        .map_or(std::ptr::null(), std::ptr::without_provenance);
}

#[doc = "flight-ffi section|FLIGHT_HOST_WINIT"]
#[doc = "flight-ffi ownership|borrowed|the host is not destroyed; flight_destroy_winit_host releases it"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_get_winit_host_wgpu_capability(
    host: *mut FfiWinitHostHandle,
) -> *const flight_sdk::HostWgpuCapability {
    return ffi_get_winit_carrier(host, FFI_WINIT_WGPU_TOKEN_TAG)
        .map_or(std::ptr::null(), std::ptr::without_provenance);
}

#[doc = "flight-ffi section|FLIGHT_HOST_WINIT"]
#[doc = "flight-ffi ownership|borrowed|the host is not destroyed; flight_destroy_winit_host releases it"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_get_winit_host_wgpu_device(
    host: *mut FfiWinitHostHandle,
) -> *const flight_sdk::WgpuDevice {
    return ffi_get_winit_carrier(host, FFI_WINIT_DEVICE_TOKEN_TAG)
        .map_or(std::ptr::null(), std::ptr::without_provenance);
}

#[doc = "flight-ffi section|FLIGHT_HOST_WINIT"]
#[doc = "flight-ffi contract|Pumps one native event turn without blocking. Returns 0 to continue, 1 on exit, or 2 for an unavailable, stale, wrong-thread or reentrant call. On exit, writes the exit code to the optional writable out_exit_code. Dispatches input and app-frame callbacks on the creator thread."]
#[doc = "flight-ffi lowering|param|out_exit_code|out-values|out_exit_code"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_pump_winit_host(
    host: *mut FfiWinitHostHandle,
    out_exit_code: *mut i32,
) -> u32 {
    return unsafe { flight_pump_winit_host_timeout(host, 0, out_exit_code) };
}

#[doc = "flight-ffi section|FLIGHT_HOST_WINIT"]
#[doc = "flight-ffi contract|Wait up to timeout_ms for the first event, then pump as flight_pump_winit_host. Zero polls. A native wake interrupts the wait."]
#[doc = "flight-ffi nullable|out_exit_code"]
#[doc = "flight-ffi lowering|param|out_exit_code|out-values|out_exit_code"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_pump_winit_host_timeout(
    host: *mut FfiWinitHostHandle,
    timeout_ms: u32,
    out_exit_code: *mut i32,
) -> u32 {
    let Some(entry) = ffi_find_winit_host(host.addr()) else {
        return 2;
    };
    return unsafe { flight_pump_native_event_loop_timeout(entry.event_loop.get(), timeout_ms, out_exit_code) };
}

#[doc = "flight-ffi section|FLIGHT_HOST_WINIT"]
#[doc = "flight-ffi contract|Runs the blocking OS event loop on the host's creator thread. Calls frame_fn with the borrowed frame_ctx and a monotonic millisecond timestamp only during this call. Return false from frame_fn to exit. Returns false for a missing callback, invalid host, unavailable loop, reentry or native failure. Host ownership stays with the caller. Call flight_free_winit_host after the run returns."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_run_winit_host(
    host: *mut FfiWinitHostHandle,
    frame_fn: Option<extern "C" fn(*mut std::ffi::c_void, f64) -> bool>,
    frame_ctx: *mut std::ffi::c_void,
) -> bool {
    let Some(frame) = frame_fn else {
        return false;
    };
    return ffi_winit_operation(|| {
        let entry = ffi_find_winit_host(host.addr())?;
        let loop_pointer = ffi_native_event_loop_pointer(entry.event_loop.get())?;
        let loop_owner = unsafe { loop_pointer.as_ref() }?;
        let _claim = native_loop::claim_native_dispatch(&loop_owner.event_loop)?;
        return ffi_with_winit_host_mut(entry, |host| {
            flight_host_winit::run_winit_host(host, move |time| frame(frame_ctx, time)).ok()
        });
    })
    .is_some();
}

#[doc = "flight-ffi section|FLIGHT_HOST_WINIT"]
#[doc = "flight-ffi contract|Lends the HostInputDropFileCapability for the winit host window on its creator thread. It accepts only the target from flight_get_winit_host_input_target and reports each dropped file as its absolute path; any other target subscribes to nothing. Returns NULL for an invalid, stale or wrong-thread host."]
#[doc = "flight-ffi ownership|borrowed|the host is not destroyed; flight_destroy_winit_host releases it"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_get_winit_host_input_drop_file_capability(
    host: *mut FfiWinitHostHandle,
) -> *const flight_sdk::HostInputDropFileCapability {
    return ffi_get_winit_window_carrier(host);
}

#[doc = "flight-ffi section|FLIGHT_HOST_WINIT"]
#[doc = "flight-ffi contract|Lends the HostInputFocusCapability for the winit host window on its creator thread. It accepts only the target from flight_get_winit_host_input_target and reports native focus gained and lost; any other target subscribes to nothing. Returns NULL for an invalid, stale or wrong-thread host."]
#[doc = "flight-ffi ownership|borrowed|the host is not destroyed; flight_destroy_winit_host releases it"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_get_winit_host_input_focus_capability(
    host: *mut FfiWinitHostHandle,
) -> *const flight_sdk::HostInputFocusCapability {
    return ffi_get_winit_window_carrier(host);
}

#[doc = "flight-ffi section|FLIGHT_HOST_WINIT"]
#[doc = "flight-ffi contract|Lends the HostInputPointerLockCapability for the winit host window on its creator thread. It accepts only the target from flight_get_winit_host_input_target; any other target reports target-not-found. A lock grabs the cursor in place where the platform allows, otherwise confines it to the window, and hides it; raw motion arrives through the relative pointer ingress. A request settles at once. Returns NULL for an invalid, stale or wrong-thread host."]
#[doc = "flight-ffi ownership|borrowed|the host is not destroyed; flight_destroy_winit_host releases it"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_get_winit_host_input_pointer_lock_capability(
    host: *mut FfiWinitHostHandle,
) -> *const flight_sdk::HostInputPointerLockCapability {
    return ffi_get_winit_window_carrier(host);
}

#[doc = "flight-ffi section|FLIGHT_HOST_WINIT"]
#[doc = "flight-ffi contract|Returns a fresh owned share of the InputTargetHandle naming the winit host window, the one target its drop-file, focus and pointer-lock capabilities accept. Returns NULL for an invalid, stale or wrong-thread host."]
#[doc = "flight-ffi ownership|owned-return|flight_free_input_target_handle_ref|flight_sdk::Ref<flight_sdk::InputTargetHandle>"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_get_winit_host_input_target(
    host: *mut FfiWinitHostHandle,
) -> *mut std::ffi::c_void {
    return ffi_clone_winit_window_target::<flight_sdk::InputTargetHandle>(host);
}

#[doc = "flight-ffi section|FLIGHT_HOST_WINIT"]
#[doc = "flight-ffi contract|Lends the HostWindowAppearanceCapability for the winit host window on its creator thread; it sets the title. Returns NULL for an invalid, stale or wrong-thread host."]
#[doc = "flight-ffi ownership|borrowed|the host is not destroyed; flight_destroy_winit_host releases it"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_get_winit_host_window_appearance_capability(
    host: *mut FfiWinitHostHandle,
) -> *const flight_sdk::HostWindowAppearanceCapability {
    return ffi_get_winit_window_carrier(host);
}

#[doc = "flight-ffi section|FLIGHT_HOST_WINIT"]
#[doc = "flight-ffi contract|Lends the HostWindowAttentionCapability for the winit host window on its creator thread: a critical taskbar or dock notice while attention is true, cleared when false. Returns NULL for an invalid, stale or wrong-thread host."]
#[doc = "flight-ffi ownership|borrowed|the host is not destroyed; flight_destroy_winit_host releases it"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_get_winit_host_window_attention_capability(
    host: *mut FfiWinitHostHandle,
) -> *const flight_sdk::HostWindowAttentionCapability {
    return ffi_get_winit_window_carrier(host);
}

#[doc = "flight-ffi section|FLIGHT_HOST_WINIT"]
#[doc = "flight-ffi contract|Lends the HostWindowCapabilities group for the winit host window on its creator thread; absent slots are capabilities winit cannot provide. Returns NULL for an invalid, stale or wrong-thread host."]
#[doc = "flight-ffi ownership|borrowed|the host is not destroyed; flight_destroy_winit_host releases it"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_get_winit_host_window_capabilities(
    host: *mut FfiWinitHostHandle,
) -> *const flight_sdk::HostWindowCapabilities {
    return ffi_get_winit_window_carrier(host);
}

#[doc = "flight-ffi section|FLIGHT_HOST_WINIT"]
#[doc = "flight-ffi contract|Lends the HostWindowFocusCapability for the winit host window on its creator thread. Returns NULL for an invalid, stale or wrong-thread host."]
#[doc = "flight-ffi ownership|borrowed|the host is not destroyed; flight_destroy_winit_host releases it"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_get_winit_host_window_focus_capability(
    host: *mut FfiWinitHostHandle,
) -> *const flight_sdk::HostWindowFocusCapability {
    return ffi_get_winit_window_carrier(host);
}

#[doc = "flight-ffi section|FLIGHT_HOST_WINIT"]
#[doc = "flight-ffi contract|Lends the HostWindowFullscreenCapability for the winit host window on its creator thread; fullscreen is borderless on the current monitor. Returns NULL for an invalid, stale or wrong-thread host."]
#[doc = "flight-ffi ownership|borrowed|the host is not destroyed; flight_destroy_winit_host releases it"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_get_winit_host_window_fullscreen_capability(
    host: *mut FfiWinitHostHandle,
) -> *const flight_sdk::HostWindowFullscreenCapability {
    return ffi_get_winit_window_carrier(host);
}

#[doc = "flight-ffi section|FLIGHT_HOST_WINIT"]
#[doc = "flight-ffi contract|Lends the HostWindowGeometryCapability for the winit host window on its creator thread, with move and resize notifications. Returns NULL for an invalid, stale or wrong-thread host."]
#[doc = "flight-ffi ownership|borrowed|the host is not destroyed; flight_destroy_winit_host releases it"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_get_winit_host_window_geometry_capability(
    host: *mut FfiWinitHostHandle,
) -> *const flight_sdk::HostWindowGeometryCapability {
    return ffi_get_winit_window_carrier(host);
}

#[doc = "flight-ffi section|FLIGHT_HOST_WINIT"]
#[doc = "flight-ffi contract|Lends the HostWindowLifecycleCapability for the winit host window on its creator thread, with close requests. Returns NULL for an invalid, stale or wrong-thread host."]
#[doc = "flight-ffi ownership|borrowed|the host is not destroyed; flight_destroy_winit_host releases it"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_get_winit_host_window_lifecycle_capability(
    host: *mut FfiWinitHostHandle,
) -> *const flight_sdk::HostWindowLifecycleCapability {
    return ffi_get_winit_window_carrier(host);
}

#[doc = "flight-ffi section|FLIGHT_HOST_WINIT"]
#[doc = "flight-ffi contract|Lends the HostWindowSizeConstraintsCapability for the winit host window on its creator thread. Returns NULL for an invalid, stale or wrong-thread host."]
#[doc = "flight-ffi ownership|borrowed|the host is not destroyed; flight_destroy_winit_host releases it"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_get_winit_host_window_size_constraints_capability(
    host: *mut FfiWinitHostHandle,
) -> *const flight_sdk::HostWindowSizeConstraintsCapability {
    return ffi_get_winit_window_carrier(host);
}

#[doc = "flight-ffi section|FLIGHT_HOST_WINIT"]
#[doc = "flight-ffi contract|Lends the HostWindowStateCapability for the winit host window on its creator thread. Returns NULL for an invalid, stale or wrong-thread host."]
#[doc = "flight-ffi ownership|borrowed|the host is not destroyed; flight_destroy_winit_host releases it"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_get_winit_host_window_state_capability(
    host: *mut FfiWinitHostHandle,
) -> *const flight_sdk::HostWindowStateCapability {
    return ffi_get_winit_window_carrier(host);
}

#[doc = "flight-ffi section|FLIGHT_HOST_WINIT"]
#[doc = "flight-ffi contract|Lends the HostWindowVisibilityCapability for the winit host window on its creator thread. Visibility notifications report the window shown and not occluded, once per change. Returns NULL for an invalid, stale or wrong-thread host."]
#[doc = "flight-ffi ownership|borrowed|the host is not destroyed; flight_destroy_winit_host releases it"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_get_winit_host_window_visibility_capability(
    host: *mut FfiWinitHostHandle,
) -> *const flight_sdk::HostWindowVisibilityCapability {
    return ffi_get_winit_window_carrier(host);
}

#[doc = "flight-ffi section|FLIGHT_HOST_WINIT"]
#[doc = "flight-ffi contract|Lends the HostWindowZOrderCapability for the winit host window on its creator thread. Returns NULL for an invalid, stale or wrong-thread host."]
#[doc = "flight-ffi ownership|borrowed|the host is not destroyed; flight_destroy_winit_host releases it"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_get_winit_host_window_z_order_capability(
    host: *mut FfiWinitHostHandle,
) -> *const flight_sdk::HostWindowZOrderCapability {
    return ffi_get_winit_window_carrier(host);
}

#[doc = "flight-ffi section|FLIGHT_HOST_WINIT"]
#[doc = "flight-ffi contract|Lends the HostInputCursorPositionCapability for the winit host on its creator thread. It accepts only the source from flight_get_winit_host_input_source and moves the cursor to a logical position relative to the window content area; another source, a non-finite position, or a platform that refuses the move (Wayland while the pointer is not locked) returns false. Returns NULL for an invalid, stale or wrong-thread host."]
#[doc = "flight-ffi ownership|borrowed|the host is not destroyed; flight_destroy_winit_host releases it"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_get_winit_host_input_cursor_position_capability(
    host: *mut FfiWinitHostHandle,
) -> *const flight_sdk::HostInputCursorPositionCapability {
    return ffi_get_winit_window_carrier(host);
}

#[doc = "flight-ffi section|FLIGHT_HOST_WINIT"]
#[doc = "flight-ffi contract|Lends the HostInputTextInputCapability for the winit host on its creator thread. It accepts only the source from flight_get_winit_host_input_source and places the IME candidate window beside the given logical rectangle; any other source returns false. Returns NULL for an invalid, stale or wrong-thread host."]
#[doc = "flight-ffi ownership|borrowed|the host is not destroyed; flight_destroy_winit_host releases it"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_get_winit_host_input_text_input_capability(
    host: *mut FfiWinitHostHandle,
) -> *const flight_sdk::HostInputTextInputCapability {
    return ffi_get_winit_window_carrier(host);
}

#[doc = "flight-ffi section|FLIGHT_HOST_WINIT"]
#[doc = "flight-ffi contract|Lends the HostScreenDisplayModeCapability for the winit host on its creator thread. It lists the video modes, in physical pixels, of the monitor whose screen id the host's screen query reports. Returns NULL for an invalid, stale or wrong-thread host."]
#[doc = "flight-ffi ownership|borrowed|the host is not destroyed; flight_destroy_winit_host releases it"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_get_winit_host_screen_display_mode_capability(
    host: *mut FfiWinitHostHandle,
) -> *const flight_sdk::HostScreenDisplayModeCapability {
    return ffi_get_winit_window_carrier(host);
}

#[doc = "flight-ffi section|FLIGHT_HOST_WINIT"]
#[doc = "flight-ffi contract|Returns an owned copy of the backend name of the adapter the host chose (vulkan, metal, dx12 or gl), released with flight_free_string. Returns NULL for an invalid, stale or wrong-thread host."]
#[doc = "flight-ffi ownership|owned-return|flight_free_string|std::ffi::c_char"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_get_winit_host_adapter_backend(
    host: *mut FfiWinitHostHandle,
) -> *mut std::ffi::c_char {
    return ffi_winit_operation(|| {
        let entry = ffi_find_winit_host(host.addr())?;
        return ffi_with_winit_host(entry, |host| {
            let backend = flight_host_winit::get_winit_host_adapter_backend(host);
            std::ffi::CString::new(backend.replace('\0', "")).ok()
        });
    })
    .map_or(std::ptr::null_mut(), std::ffi::CString::into_raw);
}

#[doc = "flight-ffi section|FLIGHT_HOST_WINIT"]
#[doc = "flight-ffi contract|Returns an owned copy of the configured surface alpha mode (opaque, inherit, auto, premultiplied or postmultiplied), released with flight_free_string. Returns NULL for an invalid, stale or wrong-thread host."]
#[doc = "flight-ffi ownership|owned-return|flight_free_string|std::ffi::c_char"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_get_winit_host_surface_alpha_mode(
    host: *mut FfiWinitHostHandle,
) -> *mut std::ffi::c_char {
    return ffi_winit_operation(|| {
        let entry = ffi_find_winit_host(host.addr())?;
        return ffi_with_winit_host(entry, |host| {
            let mode = flight_host_winit::get_winit_host_surface_alpha_mode(host);
            std::ffi::CString::new(mode).ok()
        });
    })
    .map_or(std::ptr::null_mut(), std::ffi::CString::into_raw);
}

#[doc = "flight-ffi section|FLIGHT_HOST_WINIT"]
#[doc = "flight-ffi contract|Returns an owned copy of the name the driver reports for the adapter the host chose, released with flight_free_string. Returns NULL for an invalid, stale or wrong-thread host."]
#[doc = "flight-ffi ownership|owned-return|flight_free_string|std::ffi::c_char"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_get_winit_host_adapter_name(
    host: *mut FfiWinitHostHandle,
) -> *mut std::ffi::c_char {
    return ffi_winit_operation(|| {
        let entry = ffi_find_winit_host(host.addr())?;
        return ffi_with_winit_host(entry, |host| {
            let name = flight_host_winit::get_winit_host_adapter_name(host);
            std::ffi::CString::new(name.replace('\0', "")).ok()
        });
    })
    .map_or(std::ptr::null_mut(), std::ffi::CString::into_raw);
}

#[doc = "flight-ffi section|FLIGHT_HOST_WINIT"]
#[doc = "flight-ffi contract|Whether the adapter the host chose is a CPU (software) adapter such as Mesa llvmpipe. Returns false for an invalid, stale or wrong-thread host."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_is_winit_host_software_adapter(
    host: *mut FfiWinitHostHandle,
) -> bool {
    return ffi_winit_operation(|| {
        let entry = ffi_find_winit_host(host.addr())?;
        return ffi_with_winit_host(entry, |host| {
            Some(flight_host_winit::is_winit_host_software_adapter(host))
        });
    })
    .unwrap_or(false);
}

#[doc = "flight-ffi section|FLIGHT_HOST_WINIT"]
#[doc = "flight-ffi contract|Arms readback of presented frames on the creator thread: from the next present on, each presented frame is also copied for flight_read_winit_host_presented_frame. Returns false for an invalid, stale or wrong-thread host."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_enable_winit_host_presented_frame_capture(
    host: *mut FfiWinitHostHandle,
) -> bool {
    return ffi_winit_operation(|| {
        let entry = ffi_find_winit_host(host.addr())?;
        return ffi_with_winit_host(entry, |host| {
            flight_host_winit::enable_winit_host_presented_frame_capture(host);
            Some(())
        });
    })
    .is_some();
}

#[doc = "flight-ffi section|FLIGHT_HOST_WINIT"]
#[doc = "flight-ffi contract|Enables caller copies from the screen target across resizes without enabling presented-frame capture. Call between frames on the creator thread. Returns false for invalid, stale or wrong-thread hosts or surfaces without COPY_SRC."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_enable_winit_host_screen_copy(
    host: *mut FfiWinitHostHandle,
) -> bool {
    return ffi_winit_operation(|| {
        let entry = ffi_find_winit_host(host.addr())?;
        return ffi_with_winit_host(entry, |host| {
            Some(flight_host_winit::enable_winit_host_screen_copy(host))
        });
    })
    .unwrap_or(false);
}

#[doc = "flight-ffi section|FLIGHT_HOST_WINIT"]
#[doc = "flight-ffi contract|Reads back the last frame presented since flight_enable_winit_host_presented_frame_capture as an RGBA Bitmap on the creator thread. timeout_ms bounds the map; 0 waits indefinitely. Returns NULL when capture is off, nothing has been presented since, the map fails or times out, or for an invalid, stale or wrong-thread host."]
#[doc = "flight-ffi ownership|owned-return|flight_free_bitmap_ref|flight_sdk::Ref<flight_sdk::Bitmap>"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_read_winit_host_presented_frame(
    host: *mut FfiWinitHostHandle,
    timeout_ms: u32,
) -> *mut std::ffi::c_void {
    return ffi_winit_operation(|| {
        let entry = ffi_find_winit_host(host.addr())?;
        return ffi_with_winit_host(entry, |host| {
            let bitmap = flight_host_winit::read_winit_host_presented_frame(host, timeout_ms)?;
            let shared: flight_sdk::Ref<flight_sdk::Bitmap> =
                std::sync::Arc::new(std::sync::RwLock::new(bitmap));
            Some(Box::into_raw(Box::new(shared)).cast::<std::ffi::c_void>())
        });
    })
    .unwrap_or(std::ptr::null_mut());
}


#[doc = "flight-ffi section|FLIGHT_HOST_WINIT"]
#[doc = "flight-ffi contract|Preferred locale in zero-based preference order. Stop at NULL. No event loop or window is required. Free the owned UTF-8 result with flight_free_string."]
#[doc = "flight-ffi ownership|owned-return|flight_free_string|std::ffi::c_char"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_get_winit_preferred_locale(index: u32) -> *mut std::ffi::c_char {
    flight_host_winit::get_winit_preferred_locale(index)
        .map_or(std::ptr::null_mut(), |value| ffi_native_owned_string(&value))
}

#[doc = "flight-ffi section|FLIGHT_HOST_WINIT"]
#[doc = "flight-ffi contract|True for a live host configured for per-pixel transparency. False for opaque, unavailable or wrong-thread hosts."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_is_winit_host_transparent(host: *mut FfiWinitHostHandle) -> bool {
    unsafe { flight_is_native_window_transparent(ffi_winit_pointer_window(host)) }
}

fn ffi_open_winit_window(
    event_loop: *mut FfiNativeEventLoopHandle,
    options: &flight_host_winit::WinitHostOptions,
) -> Result<*mut FfiNativeWindowHandle, FfiWindowFailure> {
        let host = ffi_create_winit_event_loop_host(event_loop, options)?;
        let pointer = ffi_create_native_window(host)
        .ok_or_else(|| FfiWindowFailure::local("event-loop", "the winit native event loop is invalid, busy or wrong-thread"))?;
        if ffi_populate_winit_native_window(pointer).is_none() {
            let handle = ffi_native_window_handle(pointer).unwrap_or(std::ptr::null_mut());
            let _ = unsafe { flight_destroy_native_window(handle) };
            return Err(FfiWindowFailure::local("carriers", "could not expose the winit native window carriers"));
        }
        return ffi_native_window_handle(pointer)
            .ok_or_else(|| FfiWindowFailure::local("carriers", "the winit native window alignment could not be tagged"));
}

#[doc = "flight-ffi section|FLIGHT_HOST_WINIT"]
#[doc = "flight-ffi contract|Creates WGPU host options with logical pixel dimensions. NULL title selects Flight."]
#[doc = "flight-ffi ownership|owned-return|flight_free_winit_host_options|flight_host_winit::WinitHostOptions"]
#[doc = "flight-ffi nullable|title"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_create_winit_host_options(
    title: *const std::ffi::c_char,
    width: f64,
    height: f64,
    visible: bool,
) -> *mut flight_host_winit::WinitHostOptions {
    if !width.is_finite() || !height.is_finite() || width <= 0.0 || height <= 0.0 {
        return std::ptr::null_mut();
    }
    let title = if title.is_null() { "Flight" } else {
        let Ok(title) = unsafe { std::ffi::CStr::from_ptr(title) }.to_str() else { return std::ptr::null_mut(); };
        title
    };
    Box::into_raw(Box::new(flight_host_winit::create_winit_host_options(title, width, height, visible)))
}

#[doc = "flight-ffi section|FLIGHT_HOST_WINIT"]
#[doc = "flight-ffi contract|Free owned winit options. NULL is ignored."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_free_winit_host_options(options: *mut flight_host_winit::WinitHostOptions) {
    if !options.is_null() {
        drop(unsafe { Box::from_raw(options) });
    }
}

#[doc = "flight-ffi section|FLIGHT_HOST_WINIT"]
#[doc = "flight-ffi contract|Select 1 WGPU or 2 none (caller presents). GL and unknown values leave the options unchanged."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_set_winit_host_options_render_backend(
    options: *mut flight_host_winit::WinitHostOptions,
    backend: u32,
) -> bool {
    let Some(options) = (unsafe { options.as_mut() }) else { return false; };
    use flight_host_winit::WinitHostRenderBackend;
    options.render_backend = match backend {
        1 => WinitHostRenderBackend::Wgpu,
        2 => WinitHostRenderBackend::None,
        _ => return false,
    };
    true
}

#[doc = "flight-ffi section|FLIGHT_HOST_WINIT"]
#[doc = "flight-ffi contract|Creates a winit window on the given event loop from borrowed options. Backend 2 creates no device or presentation surface."]
#[doc = "flight-ffi ownership|owned-return|flight_free_native_window|FfiNativeWindowHandle"]
#[doc = "flight-ffi nullable|out_error"]
#[doc = "flight-ffi lowering|releases|out_error|flight_free_string"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_create_winit_native_window_from_options(
    event_loop: *mut FfiNativeEventLoopHandle,
    options: *const flight_host_winit::WinitHostOptions,
    out_error: *mut *mut std::ffi::c_char,
) -> *mut FfiNativeWindowHandle {
    let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let options = unsafe { options.as_ref() }.ok_or_else(|| FfiWindowFailure::local("options", "missing winit options"))?;
        ffi_open_winit_window(event_loop, options)
    }));
    unsafe { ffi_finish_window_creation(event_loop, out_error, result, "winit window creation panicked") }
}

#[doc = "flight-ffi section|FLIGHT_HOST_WINIT"]
#[doc = "flight-ffi contract|Creates a winit host from borrowed options on the main thread. Backend 2 leaves all drawing to the caller."]
#[doc = "flight-ffi ownership|owned-return|flight_free_winit_host|FfiWinitHostHandle"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_create_winit_host_from_options(
    options: *const flight_host_winit::WinitHostOptions,
) -> *mut FfiWinitHostHandle {
    ffi_create_winit_compat(|event_loop| unsafe {
        flight_create_winit_native_window_from_options(event_loop, options, std::ptr::null_mut())
    })
}

#[doc = "flight-ffi section|FLIGHT_HOST_WINIT"]
#[doc = "flight-ffi contract|Explicitly requests a device for offscreen rendering. Reuses the host device if present. Does not create a surface or enable presentation."]
#[doc = "flight-ffi ownership|borrowed|the winit host remains live"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_request_winit_host_offscreen_device(
    host: *mut FfiWinitHostHandle,
) -> *const flight_sdk::WgpuDevice {
    ffi_winit_operation(|| {
        let entry = ffi_find_winit_host(host.addr())?;
        let window = entry.window.get();
        let existing = ffi_get_native_window_carrier::<flight_sdk::WgpuDevice>(window);
        if !existing.is_null() { return Some(existing); }
        let device = ffi_with_winit_host(entry, |host| host.request_offscreen_device().ok().cloned())?;
        ffi_native_window_lend(ffi_native_window_pointer(window)?, device)?;
        Some(ffi_get_native_window_carrier::<flight_sdk::WgpuDevice>(window))
    }).unwrap_or(std::ptr::null())
}
