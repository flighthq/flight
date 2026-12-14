// This file is included in the feature's generated host section.
// A winit event loop is !Send. Only its creator thread can look up its host
// and carriers. The shared registry sequence keeps tokens unique across threads.
pub struct FfiWinitHostHandle {
    _private: [u8; 0],
}

#[derive(Clone)]
enum FfiWinitCarrier {
    AppLocale(flight_sdk::HostAppLocaleCapability),
    AppLoop(flight_sdk::HostAppLoopCapability),
    Device(flight_sdk::WgpuDevice),
    ElementFullscreen(flight_sdk::HostElementFullscreenCapability),
    Input(flight_sdk::HostInputIngressCapability),
    InputSource(flight_sdk::InputIngressSource),
    Lifecycle(flight_sdk::HostLifecycleCapability),
    Power(flight_sdk::HostPowerCapabilities),
    PowerKeepAwake(flight_sdk::HostPowerKeepAwakeCapability),
    RenderTarget(flight_sdk::WgpuRenderTarget),
    ShellExternal(flight_sdk::HostShellExternalCapability),
    Surface(flight_sdk::SurfaceRef),
    Wgpu(flight_sdk::HostWgpuCapability),
}

struct FfiWinitHostEntry {
    // The resolver test supplies carriers without requiring a native display.
    host: Option<std::cell::RefCell<flight_host_winit::WinitHost>>,
    lent: Box<[(usize, usize, FfiWinitCarrier)]>,
    target: std::cell::OnceCell<(usize, FfiWinitCarrier)>,
    // Window and input records, each lent under its own token and found by its Rust type. The
    // window's input target is kept here too, as the shared Ref C receives owned clones of.
    window: std::collections::BTreeMap<usize, Box<dyn std::any::Any>>,
}

std::thread_local! {
    static FFI_WINIT_HOSTS: std::cell::RefCell<std::collections::BTreeMap<usize, std::rc::Rc<FfiWinitHostEntry>>> =
        const { std::cell::RefCell::new(std::collections::BTreeMap::new()) };
}

fn ffi_find_winit_host(token: usize) -> Option<std::rc::Rc<FfiWinitHostEntry>> {
    if !ffi_is_registry_token(token, FFI_WINIT_HOST_TOKEN_TAG) {
        return None;
    }
    return FFI_WINIT_HOSTS
        .try_with(|hosts| hosts.try_borrow().ok()?.get(&token).cloned())
        .ok()
        .flatten();
}

fn ffi_get_winit_carrier(host: *mut FfiWinitHostHandle, tag: usize) -> Option<usize> {
    return ffi_find_winit_host(host.addr())?
        .lent
        .iter()
        .find_map(|(kind, token, _)| (*kind == tag).then_some(*token));
}

fn ffi_resolve_winit_carrier(token: usize, tag: usize) -> Option<FfiWinitCarrier> {
    if !ffi_is_registry_token(token, tag) {
        return None;
    }
    return FFI_WINIT_HOSTS
        .try_with(|hosts| {
            hosts.try_borrow().ok()?.values().find_map(|entry| {
                entry
                    .lent
                    .iter()
                    .find_map(|(_, handle, value)| (*handle == token).then(|| value.clone()))
                    .or_else(|| {
                        let (handle, value) = entry.target.get()?;
                        return (*handle == token).then(|| value.clone());
                    })
            })
        })
        .ok()
        .flatten();
}

fn ffi_clone_winit_window_target<T: 'static>(
    host: *mut FfiWinitHostHandle,
) -> *mut std::ffi::c_void {
    return ffi_find_winit_host(host.addr())
        .and_then(|entry| {
            entry
                .window
                .values()
                .find_map(|value| value.downcast_ref::<flight_sdk::Ref<T>>().cloned())
        })
        .map_or(std::ptr::null_mut(), |target| {
            Box::into_raw(Box::new(target)).cast()
        });
}

fn ffi_collect_winit_window(
    host: &flight_host_winit::WinitHost,
) -> Option<std::collections::BTreeMap<usize, Box<dyn std::any::Any>>> {
    use flight_host_winit as winit;

    let mut window: std::collections::BTreeMap<usize, Box<dyn std::any::Any>> =
        std::collections::BTreeMap::new();
    let mut lend = |value: Box<dyn std::any::Any>| -> Option<()> {
        let token = ffi_mint_registry_token(FFI_WINIT_WINDOW_CARRIER_TOKEN_TAG)?;
        window.insert(token, value);
        return Some(());
    };
    lend(Box::new(
        winit::get_winit_host_input_cursor_position_capability(host).clone(),
    ))?;
    lend(Box::new(
        winit::get_winit_host_input_drop_file_capability(host).clone(),
    ))?;
    lend(Box::new(
        winit::get_winit_host_input_focus_capability(host).clone(),
    ))?;
    lend(Box::new(
        winit::get_winit_host_input_pointer_lock_capability(host).clone(),
    ))?;
    lend(Box::new(winit::get_winit_host_input_target(host).clone()))?;
    lend(Box::new(
        winit::get_winit_host_input_text_input_capability(host).clone(),
    ))?;
    if let Some(display_mode) = winit::get_winit_host_screen_display_mode_capability(host) {
        lend(Box::new(display_mode.clone()))?;
    }
    lend(Box::new(winit::get_winit_host_window_capabilities(host).clone()))?;
    let capabilities = winit::get_winit_host_window_capabilities(host);
    let leaves: [Option<Box<dyn std::any::Any>>; 10] = [
        capabilities.appearance.clone().map(|value| Box::new(value) as _),
        capabilities.attention.clone().map(|value| Box::new(value) as _),
        capabilities.focus.clone().map(|value| Box::new(value) as _),
        capabilities.fullscreen.clone().map(|value| Box::new(value) as _),
        capabilities.geometry.clone().map(|value| Box::new(value) as _),
        capabilities.lifecycle.clone().map(|value| Box::new(value) as _),
        capabilities.size_constraints.clone().map(|value| Box::new(value) as _),
        capabilities.state.clone().map(|value| Box::new(value) as _),
        capabilities.visibility.clone().map(|value| Box::new(value) as _),
        capabilities.z_order.clone().map(|value| Box::new(value) as _),
    ];
    for leaf in leaves.into_iter().flatten() {
        lend(leaf)?;
    }
    return Some(window);
}

fn ffi_get_winit_window_carrier<T: 'static>(host: *mut FfiWinitHostHandle) -> *const T {
    return ffi_find_winit_host(host.addr())
        .and_then(|entry| {
            entry
                .window
                .iter()
                .find_map(|(token, value)| value.is::<T>().then_some(*token))
        })
        .map_or(std::ptr::null(), std::ptr::without_provenance);
}

fn ffi_resolve_winit_window_carrier<T: Clone + 'static>(handle: *const T) -> Option<T> {
    if !ffi_is_registry_token(handle.addr(), FFI_WINIT_WINDOW_CARRIER_TOKEN_TAG) {
        return None;
    }
    return FFI_WINIT_HOSTS
        .try_with(|hosts| {
            hosts.try_borrow().ok()?.values().find_map(|entry| {
                entry.window.get(&handle.addr())?.downcast_ref::<T>().cloned()
            })
        })
        .ok()
        .flatten();
}

fn ffi_resolve_winit_lent_app_loop(
    handle: *const flight_sdk::HostAppLoopCapability,
) -> Option<flight_sdk::HostAppLoopCapability> {
    let FfiWinitCarrier::AppLoop(value) =
        ffi_resolve_winit_carrier(handle.addr(), FFI_WINIT_APP_LOOP_TOKEN_TAG)?
    else {
        return None;
    };
    return Some(value);
}

fn ffi_resolve_winit_lent_app_locale(
    handle: *const flight_sdk::HostAppLocaleCapability,
) -> Option<flight_sdk::HostAppLocaleCapability> {
    let FfiWinitCarrier::AppLocale(value) =
        ffi_resolve_winit_carrier(handle.addr(), FFI_WINIT_APP_LOCALE_TOKEN_TAG)?
    else {
        return None;
    };
    return Some(value);
}

fn ffi_resolve_winit_lent_capability(
    handle: *const flight_sdk::HostWgpuCapability,
) -> Option<flight_sdk::HostWgpuCapability> {
    let FfiWinitCarrier::Wgpu(value) =
        ffi_resolve_winit_carrier(handle.addr(), FFI_WINIT_WGPU_TOKEN_TAG)?
    else {
        return None;
    };
    return Some(value);
}

fn ffi_resolve_winit_lent_device(
    handle: *const flight_sdk::WgpuDevice,
) -> Option<flight_sdk::WgpuDevice> {
    let FfiWinitCarrier::Device(value) =
        ffi_resolve_winit_carrier(handle.addr(), FFI_WINIT_DEVICE_TOKEN_TAG)?
    else {
        return None;
    };
    return Some(value);
}

fn ffi_resolve_winit_lent_element_fullscreen(
    handle: *const flight_sdk::HostElementFullscreenCapability,
) -> Option<flight_sdk::HostElementFullscreenCapability> {
    let FfiWinitCarrier::ElementFullscreen(value) =
        ffi_resolve_winit_carrier(handle.addr(), FFI_WINIT_ELEMENT_FULLSCREEN_TOKEN_TAG)?
    else {
        return None;
    };
    return Some(value);
}

fn ffi_resolve_winit_lent_input(
    handle: *const flight_sdk::HostInputIngressCapability,
) -> Option<flight_sdk::HostInputIngressCapability> {
    let FfiWinitCarrier::Input(value) =
        ffi_resolve_winit_carrier(handle.addr(), FFI_WINIT_INPUT_TOKEN_TAG)?
    else {
        return None;
    };
    return Some(value);
}

fn ffi_resolve_winit_lent_input_source(
    handle: *const flight_sdk::InputIngressSource,
) -> Option<flight_sdk::InputIngressSource> {
    let FfiWinitCarrier::InputSource(value) =
        ffi_resolve_winit_carrier(handle.addr(), FFI_WINIT_INPUT_SOURCE_TOKEN_TAG)?
    else {
        return None;
    };
    return Some(value);
}

fn ffi_resolve_winit_lent_lifecycle(
    handle: *const flight_sdk::HostLifecycleCapability,
) -> Option<flight_sdk::HostLifecycleCapability> {
    let FfiWinitCarrier::Lifecycle(value) =
        ffi_resolve_winit_carrier(handle.addr(), FFI_WINIT_LIFECYCLE_TOKEN_TAG)?
    else {
        return None;
    };
    return Some(value);
}

fn ffi_resolve_winit_lent_power(
    handle: *const flight_sdk::HostPowerCapabilities,
) -> Option<flight_sdk::HostPowerCapabilities> {
    let FfiWinitCarrier::Power(value) =
        ffi_resolve_winit_carrier(handle.addr(), FFI_WINIT_POWER_TOKEN_TAG)?
    else {
        return None;
    };
    return Some(value);
}

fn ffi_resolve_winit_lent_keep_awake(
    handle: *const flight_sdk::HostPowerKeepAwakeCapability,
) -> Option<flight_sdk::HostPowerKeepAwakeCapability> {
    let FfiWinitCarrier::PowerKeepAwake(value) =
        ffi_resolve_winit_carrier(handle.addr(), FFI_WINIT_POWER_KEEP_AWAKE_TOKEN_TAG)?
    else {
        return None;
    };
    return Some(value);
}

fn ffi_resolve_winit_lent_shell_external(
    handle: *const flight_sdk::HostShellExternalCapability,
) -> Option<flight_sdk::HostShellExternalCapability> {
    let FfiWinitCarrier::ShellExternal(value) =
        ffi_resolve_winit_carrier(handle.addr(), FFI_WINIT_SHELL_EXTERNAL_TOKEN_TAG)?
    else {
        return None;
    };
    return Some(value);
}

fn ffi_resolve_winit_lent_render_target(
    handle: *const flight_sdk::WgpuRenderTarget,
) -> Option<flight_sdk::WgpuRenderTarget> {
    let FfiWinitCarrier::RenderTarget(value) =
        ffi_resolve_winit_carrier(handle.addr(), FFI_WINIT_RENDER_TARGET_TOKEN_TAG)?
    else {
        return None;
    };
    return Some(value);
}

fn ffi_resolve_winit_lent_surface(
    handle: *const flight_sdk::SurfaceRef,
) -> Option<flight_sdk::SurfaceRef> {
    let FfiWinitCarrier::Surface(value) =
        ffi_resolve_winit_carrier(handle.addr(), FFI_WINIT_SURFACE_TOKEN_TAG)?
    else {
        return None;
    };
    return Some(value);
}

fn ffi_open_winit_host(
    title: &str,
    width: u32,
    height: u32,
    visible: bool,
    power_preference: flight_host_winit::WinitHostPowerPreference,
) -> Option<usize> {
    use flight_host_winit as winit;

    let token = ffi_mint_registry_token(FFI_WINIT_HOST_TOKEN_TAG)?;
    let tags = [
        FFI_WINIT_APP_LOCALE_TOKEN_TAG,
        FFI_WINIT_APP_LOOP_TOKEN_TAG,
        FFI_WINIT_DEVICE_TOKEN_TAG,
        FFI_WINIT_ELEMENT_FULLSCREEN_TOKEN_TAG,
        FFI_WINIT_INPUT_TOKEN_TAG,
        FFI_WINIT_INPUT_SOURCE_TOKEN_TAG,
        FFI_WINIT_LIFECYCLE_TOKEN_TAG,
        FFI_WINIT_POWER_TOKEN_TAG,
        FFI_WINIT_SHELL_EXTERNAL_TOKEN_TAG,
        FFI_WINIT_SURFACE_TOKEN_TAG,
        FFI_WINIT_WGPU_TOKEN_TAG,
    ];
    let [
        Some(locale),
        Some(app),
        Some(device),
        Some(element_fullscreen),
        Some(input),
        Some(source),
        Some(lifecycle),
        Some(power_token),
        Some(shell_external),
        Some(surface),
        Some(wgpu),
    ] = tags.map(ffi_mint_registry_token)
    else {
        return None;
    };
    let options = winit::WinitHostOptions {
        power_preference,
        ..winit::create_winit_host_options(title, f64::from(width), f64::from(height), visible)
    };
    let host = winit::create_winit_host(&options).ok()?;
    let power = winit::get_winit_host_power_capabilities(&host);
    let window = ffi_collect_winit_window(&host)?;
    let carriers = [
        (
            locale,
            FfiWinitCarrier::AppLocale(
                winit::get_winit_host_app_locale_capability(&host).clone(),
            ),
        ),
        (
            app,
            FfiWinitCarrier::AppLoop(winit::get_winit_host_app_loop_capability(&host).clone()),
        ),
        (
            device,
            FfiWinitCarrier::Device(winit::get_winit_host_wgpu_device(&host).clone()),
        ),
        (
            element_fullscreen,
            FfiWinitCarrier::ElementFullscreen(
                winit::get_winit_host_element_fullscreen_capability(&host).clone(),
            ),
        ),
        (
            input,
            FfiWinitCarrier::Input(winit::get_winit_host_input_ingress_capability(&host).clone()),
        ),
        (
            source,
            FfiWinitCarrier::InputSource(winit::get_winit_host_input_source(&host).clone()),
        ),
        (
            lifecycle,
            FfiWinitCarrier::Lifecycle(winit::get_winit_host_lifecycle_capability(&host).clone()),
        ),
        (power_token, FfiWinitCarrier::Power(power.clone())),
        (
            shell_external,
            FfiWinitCarrier::ShellExternal(
                winit::get_winit_host_shell_external_capability(&host).clone(),
            ),
        ),
        (
            surface,
            FfiWinitCarrier::Surface(winit::create_winit_host_surface(&host)),
        ),
        (
            wgpu,
            FfiWinitCarrier::Wgpu(winit::get_winit_host_wgpu_capability(&host).clone()),
        ),
    ];
    let mut lent: Vec<_> = tags
        .into_iter()
        .zip(carriers)
        .map(|(tag, (token, carrier))| (tag, token, carrier))
        .collect();
    if let Some(capability) = &power.keep_awake {
        let tag = FFI_WINIT_POWER_KEEP_AWAKE_TOKEN_TAG;
        let token = ffi_mint_registry_token(tag)?;
        lent.push((
            tag,
            token,
            FfiWinitCarrier::PowerKeepAwake(capability.clone()),
        ));
    }
    let entry = std::rc::Rc::new(FfiWinitHostEntry {
        host: Some(std::cell::RefCell::new(host)),
        lent: lent.into_boxed_slice(),
        target: std::cell::OnceCell::new(),
        window,
    });
    return FFI_WINIT_HOSTS
        .try_with(|hosts| {
            hosts.try_borrow_mut().ok()?.insert(token, entry);
            return Some(token);
        })
        .ok()
        .flatten();
}

fn ffi_take_winit_host(token: usize) -> Option<FfiWinitHostEntry> {
    if !ffi_is_registry_token(token, FFI_WINIT_HOST_TOKEN_TAG) {
        return None;
    }
    return FFI_WINIT_HOSTS
        .try_with(|hosts| {
            let mut hosts = hosts.try_borrow_mut().ok()?;
            // A pump or run owns a local reference throughout native dispatch.
            // A callback on that stack can lend carriers but cannot tear down
            // the active event loop.
            if std::rc::Rc::strong_count(hosts.get(&token)?) != 1 {
                return None;
            }
            return std::rc::Rc::try_unwrap(hosts.remove(&token)?).ok();
        })
        .ok()
        .flatten();
}

fn ffi_winit_operation<T>(call: impl FnOnce() -> Option<T>) -> Option<T> {
    return std::panic::catch_unwind(std::panic::AssertUnwindSafe(call))
        .ok()
        .flatten();
}

fn ffi_populate_winit_native_window(pointer: *mut FfiNativeWindowOwner) -> Option<()> {
    let owner = unsafe { pointer.as_ref() }?;
    let backend = owner.backend.try_borrow().ok()?;
    let Some(FfiNativeWindowBackend::Winit(host)) = backend.as_ref() else {
        return None;
    };
    let host = host.try_borrow().ok()?;
    ffi_native_window_lend(
        pointer,
        flight_host_winit::get_winit_host_app_loop_capability(&host).clone(),
    )?;
    ffi_native_window_lend(
        pointer,
        flight_host_winit::get_winit_host_input_ingress_capability(&host).clone(),
    )?;
    ffi_native_window_lend(
        pointer,
        flight_host_winit::get_winit_host_input_source(&host).clone(),
    )?;
    ffi_native_window_lend(pointer, flight_host_winit::create_winit_host_surface(&host))?;
    ffi_native_window_lend(
        pointer,
        flight_host_winit::get_winit_host_wgpu_capability(&host).clone(),
    )?;
    ffi_native_window_lend(
        pointer,
        flight_host_winit::get_winit_host_wgpu_device(&host).clone(),
    )?;
    if let Some(capability) = flight_host_winit::get_winit_host_surface_resize_capability(&host) {
        ffi_native_window_lend(pointer, capability.clone())?;
    }
    if let Some(capability) = flight_host_winit::get_winit_host_surface_display_capability(&host) {
        ffi_native_window_lend(pointer, capability.clone())?;
    }
    ffi_native_window_lend(
        pointer,
        flight_host_winit::get_winit_host_window_capabilities(&host).clone(),
    )?;
    ffi_native_window_lend(
        pointer,
        flight_host_winit::get_winit_host_native_window(&host).clone(),
    )?;
    return Some(());
}

#[doc = "flight-ffi section|FLIGHT_HOST_WINIT"]
#[doc = "flight-ffi contract|Creates a directly owned winit event-loop handle on the OS main thread without a window, callback, hidden thread or ambient registry. Create its one winit native window, pump explicitly, destroy the window, then destroy the loop. Returns NULL only when the aligned owner cannot be represented. Winit still enforces one live event loop per process when the window is created."]
#[doc = "flight-ffi ownership|owned-return|flight_free_native_event_loop|FfiNativeEventLoopHandle"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_create_winit_native_event_loop(
) -> *mut FfiNativeEventLoopHandle {
    return ffi_create_native_event_loop(FfiNativeBackendKind::Winit);
}

#[doc = "flight-ffi section|FLIGHT_HOST_WINIT"]
#[doc = "flight-ffi contract|Creates one winit WGPU window as a direct child of a winit native event loop on the OS main thread. title is borrowed UTF-8 and NULL selects Flight. Dimensions are nonzero logical pixels. power_preference is 0 none, 1 low power or 2 high performance. Flight owns the native window and WGPU presentation state, starts no thread and presents only through existing Flight surface/render-target APIs. On failure returns NULL and writes an owned diagnostic through optional out_error; release it with flight_free_string."]
#[doc = "flight-ffi ownership|owned-return|flight_free_native_window|FfiNativeWindowHandle"]
#[doc = "flight-ffi nullable|title,out_error"]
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
    unsafe { ffi_clear_native_window_error(out_error) };
    let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        if !ffi_native_event_loop_accepts(event_loop, FfiNativeBackendKind::Winit) {
            return Err("the winit native event loop is invalid, busy or wrong-thread".to_string());
        }
        let preference = match power_preference {
            0 => flight_host_winit::WinitHostPowerPreference::None,
            1 => flight_host_winit::WinitHostPowerPreference::LowPower,
            2 => flight_host_winit::WinitHostPowerPreference::HighPerformance,
            _ => return Err(format!("unknown winit power preference {power_preference}")),
        };
        if width == 0 || height == 0 {
            return Err("winit native-window dimensions must be nonzero".to_string());
        }
        let title = if title.is_null() {
            "Flight"
        } else {
            unsafe { std::ffi::CStr::from_ptr(title) }
                .to_str()
                .map_err(|_| "winit native-window title is not UTF-8".to_string())?
        };
        let options = flight_host_winit::WinitHostOptions {
            power_preference: preference,
            ..flight_host_winit::create_winit_host_options(
                title,
                f64::from(width),
                f64::from(height),
                visible,
            )
        };
        let host = flight_host_winit::create_winit_host(&options)
            .map_err(|failure| flight_host_winit::explain_winit_host_failure(&failure))?;
        let pointer = ffi_create_native_window(
            event_loop,
            FfiNativeBackendKind::Winit,
            FfiNativeWindowBackend::Winit(std::cell::RefCell::new(host)),
        )
        .ok_or_else(|| "the winit native event loop is invalid, busy or wrong-thread".to_string())?;
        if ffi_populate_winit_native_window(pointer).is_none() {
            let handle = ffi_native_window_handle(pointer).unwrap_or(std::ptr::null_mut());
            let _ = unsafe { flight_destroy_native_window(handle) };
            return Err("could not expose the winit native window carriers".to_string());
        }
        return ffi_native_window_handle(pointer)
            .ok_or_else(|| "the winit native window alignment could not be tagged".to_string());
    }));
    return match result {
        Ok(Ok(window)) => window,
        Ok(Err(message)) => {
            unsafe { ffi_write_native_window_error(out_error, &message) };
            std::ptr::null_mut()
        }
        Err(_) => {
            unsafe { ffi_write_native_window_error(out_error, "winit native window creation panicked") };
            std::ptr::null_mut()
        }
    };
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
    let power_preference = match power_preference {
        0 => flight_host_winit::WinitHostPowerPreference::None,
        1 => flight_host_winit::WinitHostPowerPreference::LowPower,
        2 => flight_host_winit::WinitHostPowerPreference::HighPerformance,
        _ => return std::ptr::null_mut(),
    };
    if width == 0 || height == 0 {
        return std::ptr::null_mut();
    }
    return ffi_winit_operation(|| {
        let title = if title.is_null() {
            "Flight"
        } else {
            unsafe { std::ffi::CStr::from_ptr(title) }.to_str().ok()?
        };
        return ffi_open_winit_host(title, width, height, visible, power_preference);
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
    return ffi_winit_operation(|| {
        let entry = ffi_find_winit_host(host.addr())?;
        if let Some((token, _)) = entry.target.get() {
            return Some(*token);
        }
        let token = ffi_mint_registry_token(FFI_WINIT_RENDER_TARGET_TOKEN_TAG)?;
        let host = entry.host.as_ref()?.try_borrow().ok()?;
        let screen = flight_sdk::create_wgpu_screen_render_target(
            flight_host_winit::get_winit_host_wgpu_capability(&host),
            flight_host_winit::get_winit_host_wgpu_device(&host),
            &flight_host_winit::create_winit_host_surface(&host),
            None,
        );
        let target = flight_sdk::WgpuRenderTarget::Screen(std::sync::Arc::new(
            std::sync::RwLock::new(screen),
        ));
        entry
            .target
            .set((token, FfiWinitCarrier::RenderTarget(target)))
            .ok()?;
        return Some(token);
    })
    .map_or(std::ptr::null(), std::ptr::without_provenance);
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
        let FfiWinitHostEntry {
            host,
            lent,
            target,
            window,
        } = ffi_take_winit_host(host.addr())?;
        if let Some((
            _,
            FfiWinitCarrier::RenderTarget(flight_sdk::WgpuRenderTarget::Screen(screen)),
        )) = target.into_inner()
            && let Ok(screen) = std::sync::Arc::try_unwrap(screen)
        {
            flight_sdk::destroy_wgpu_screen_render_target(
                &mut screen
                    .into_inner()
                    .unwrap_or_else(std::sync::PoisonError::into_inner),
            );
        }
        drop(lent);
        drop(window);
        return flight_host_winit::destroy_winit_host(host?.into_inner()).ok();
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
        let host = entry.host.as_ref()?.try_borrow().ok()?;
        flight_host_winit::get_winit_host_cursor_backend(&host).set_cursor(cursor);
        return Some(());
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
        let host = entry.host.as_ref()?.try_borrow().ok()?;
        return Some(
            Box::into_raw(Box::new(
                flight_host_winit::get_winit_host_fullscreen_target(&host).clone(),
            ))
            .cast::<std::ffi::c_void>(),
        );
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
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_pump_winit_host(
    host: *mut FfiWinitHostHandle,
    out_exit_code: *mut i32,
) -> u32 {
    use flight_host_winit::{WinitPumpStatus, pump_winit_host};
    let status = ffi_winit_operation(|| {
        let entry = ffi_find_winit_host(host.addr())?;
        let mut host = entry.host.as_ref()?.try_borrow_mut().ok()?;
        return pump_winit_host(&mut host).ok();
    });
    return match status {
        Some(WinitPumpStatus::Continue) => 0,
        Some(WinitPumpStatus::Exit(code)) => {
            if !out_exit_code.is_null() {
                unsafe { out_exit_code.write(code) };
            }
            1
        }
        Some(WinitPumpStatus::Unavailable) | None => 2,
    };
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
        let mut host = entry.host.as_ref()?.try_borrow_mut().ok()?;
        return flight_host_winit::run_winit_host(&mut host, move |time| frame(frame_ctx, time))
            .ok();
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
        let host = entry.host.as_ref()?.try_borrow().ok()?;
        let backend = flight_host_winit::get_winit_host_adapter_backend(&host);
        return std::ffi::CString::new(backend.replace('\0', "")).ok();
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
        let host = entry.host.as_ref()?.try_borrow().ok()?;
        let name = flight_host_winit::get_winit_host_adapter_name(&host);
        return std::ffi::CString::new(name.replace('\0', "")).ok();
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
        let host = entry.host.as_ref()?.try_borrow().ok()?;
        return Some(flight_host_winit::is_winit_host_software_adapter(&host));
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
        let host = entry.host.as_ref()?.try_borrow().ok()?;
        flight_host_winit::enable_winit_host_presented_frame_capture(&host);
        return Some(());
    })
    .is_some();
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
        let host = entry.host.as_ref()?.try_borrow().ok()?;
        let bitmap = flight_host_winit::read_winit_host_presented_frame(&host, timeout_ms)?;
        let shared: flight_sdk::Ref<flight_sdk::Bitmap> =
            std::sync::Arc::new(std::sync::RwLock::new(bitmap));
        return Some(Box::into_raw(Box::new(shared)).cast::<std::ffi::c_void>());
    })
    .unwrap_or(std::ptr::null_mut());
}

