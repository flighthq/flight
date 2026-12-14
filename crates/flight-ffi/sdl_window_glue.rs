// The native SDL window remains on its creator thread. During event dispatch the host is mutably
// borrowed, while its lent records remain readable from callbacks.
struct FfiSdlWindowEntry {
    run_active: std::cell::Cell<bool>,
    carriers: std::cell::RefCell<std::collections::BTreeMap<usize, Box<dyn std::any::Any>>>,
}

const FFI_SDL_WGPU_LEGACY_MAGIC: u64 = 0x464C_5357_4C45_4731;

// The legacy single-call WGPU handle owns the same explicit loop/window pair exposed to C. It is
// only an adapter over those owners: SDL state and carriers remain in the direct native window.
#[repr(C, align(256))]
struct FfiSdlWgpuCompatOwner {
    magic: std::cell::Cell<u64>,
    created_thread: std::thread::ThreadId,
    event_loop: std::cell::Cell<*mut FfiNativeEventLoopHandle>,
    window: std::cell::Cell<*mut FfiNativeWindowHandle>,
    run_active: std::cell::Cell<bool>,
}

thread_local! {
    static FFI_SDL_WINDOWS: std::cell::RefCell<std::collections::BTreeMap<usize, std::rc::Rc<FfiSdlWindowEntry>>> =
        const { std::cell::RefCell::new(std::collections::BTreeMap::new()) };
}

fn ffi_sdl_wgpu_compat_pointer(token: usize) -> Option<*mut FfiSdlWgpuCompatOwner> {
    let pointer = ffi_resolve_direct_handle::<FfiSdlWgpuCompatOwner>(
        token,
        FFI_SDL_WGPU_LEGACY_TOKEN_TAG,
    )?;
    let owner = unsafe { pointer.as_ref() }?;
    if owner.magic.get() != FFI_SDL_WGPU_LEGACY_MAGIC
        || owner.created_thread != std::thread::current().id()
    {
        return None;
    }
    return Some(pointer);
}

fn ffi_find_sdl_wgpu_compat(token: usize) -> Option<&'static FfiSdlWgpuCompatOwner> {
    let owner = ffi_sdl_wgpu_compat_pointer(token).and_then(|pointer| unsafe { pointer.as_ref() })?;
    if owner.event_loop.get().is_null() || owner.window.get().is_null() {
        return None;
    }
    return Some(owner);
}

fn ffi_with_sdl_wgpu_compat_host<R>(
    owner: &FfiSdlWgpuCompatOwner,
    call: impl FnOnce(&flight_host_sdl::SdlHost) -> Option<R>,
) -> Option<R> {
    let pointer = ffi_native_window_pointer(owner.window.get())?;
    let window = unsafe { pointer.as_ref() }?;
    let backend = window.backend.try_borrow().ok()?;
    let Some(FfiNativeWindowBackend::Sdl(host)) = backend.as_ref() else {
        return None;
    };
    let host = host.try_borrow().ok()?;
    return call(&host);
}

fn ffi_is_sdl_host_run_active(token: usize) -> bool {
    if let Some(owner) = ffi_find_sdl_wgpu_compat(token) {
        return owner.run_active.get();
    }
    return ffi_find_sdl_window(token).is_some_and(|window| window.run_active.get());
}

impl FfiSdlWindowEntry {
    fn lend<T: 'static>(&self, value: T) -> Option<usize> {
        let token = ffi_mint_registry_token(FFI_SDL_WINDOW_CARRIER_TOKEN_TAG)?;
        self.carriers.try_borrow_mut().ok()?.insert(token, Box::new(value));
        return Some(token);
    }

    fn get<T: 'static>(&self) -> Option<usize> {
        return self.carriers.try_borrow().ok()?.iter().find_map(|(token, value)| {
            value.is::<T>().then_some(*token)
        });
    }
}

fn ffi_collect_sdl_window(host: &flight_host_sdl::SdlHost) -> Option<FfiSdlWindowEntry> {
    use flight_host_sdl as sdl;
    let window = FfiSdlWindowEntry {
        run_active: std::cell::Cell::new(false),
        carriers: std::cell::RefCell::new(std::collections::BTreeMap::new()),
    };
    window.lend(sdl::get_sdl_host_app_loop_capability(host).clone())?;
    window.lend(sdl::get_sdl_host_app_locale_capability(host).clone())?;
    window.lend(sdl::get_sdl_host_power_capabilities(host).clone())?;
    if let Some(capability) = sdl::get_sdl_host_power_keep_awake_capability(host) {
        window.lend(capability.clone())?;
    }
    if let Some(capability) = sdl::get_sdl_host_screen_display_mode_capability(host) {
        window.lend(capability.clone())?;
    }
    if let Some(capability) = sdl::get_sdl_host_screen_query_capability(host) {
        window.lend(capability.clone())?;
    }
    window.lend(sdl::get_sdl_host_element_fullscreen_capability(host).clone())?;
    window.lend(sdl::get_sdl_host_fullscreen_target(host).clone())?;
    window.lend(sdl::get_sdl_host_input_drop_file_capability(host).clone())?;
    window.lend(sdl::get_sdl_host_input_focus_capability(host).clone())?;
    window.lend(sdl::get_sdl_host_input_cursor_position_capability(host).clone())?;
    window.lend(sdl::get_sdl_host_input_pointer_lock_capability(host).clone())?;
    window.lend(sdl::get_sdl_host_input_text_input_capability(host).clone())?;
    window.lend(sdl::get_sdl_host_pointer_lock_target(host).clone())?;
    window.lend(sdl::get_sdl_host_window_resize_target(host).clone())?;
    if let Some(capability) = sdl::get_sdl_host_canvas_capability(host) {
        window.lend(capability.clone())?;
    }
    window.lend(sdl::get_sdl_host_input_ingress_capability(host).clone())?;
    window.lend(sdl::get_sdl_host_input_source(host).clone())?;
    window.lend(sdl::get_sdl_host_lifecycle_capability(host).clone())?;
    window.lend(sdl::get_sdl_host_shell_external_capability(host).clone())?;
    window.lend(sdl::get_sdl_host_native_window(host).clone())?;
    window.lend(sdl::create_sdl_host_surface(host))?;
    if let Some(capability) = sdl::get_sdl_host_gl_capability(host) {
        window.lend(capability.clone())?;
    }
    if let Some(capability) = sdl::get_sdl_host_window_appearance_capability(host) {
        window.lend(capability.clone())?;
    }
    if let Some(capability) = sdl::get_sdl_host_window_attach_capability(host) {
        window.lend(capability.clone())?;
    }
    if let Some(capability) = sdl::get_sdl_host_window_attention_capability(host) {
        window.lend(capability.clone())?;
    }
    if let Some(capability) = sdl::get_sdl_host_window_focus_capability(host) {
        window.lend(capability.clone())?;
    }
    if let Some(capability) = sdl::get_sdl_host_window_fullscreen_capability(host) {
        window.lend(capability.clone())?;
    }
    if let Some(capability) = sdl::get_sdl_host_window_geometry_capability(host) {
        window.lend(capability.clone())?;
    }
    if let Some(capability) = sdl::get_sdl_host_window_lifecycle_capability(host) {
        window.lend(capability.clone())?;
    }
    if let Some(capability) = sdl::get_sdl_host_window_size_constraints_capability(host) {
        window.lend(capability.clone())?;
    }
    if let Some(capability) = sdl::get_sdl_host_window_state_capability(host) {
        window.lend(capability.clone())?;
    }
    if let Some(capability) = sdl::get_sdl_host_window_visibility_capability(host) {
        window.lend(capability.clone())?;
    }
    if let Some(capability) = sdl::get_sdl_host_window_z_order_capability(host) {
        window.lend(capability.clone())?;
    }
    window.lend(sdl::get_sdl_host_window_capabilities(host).clone())?;
    if let Some(capability) = sdl::get_sdl_host_wgpu_capability(host) {
        window.lend(capability.clone())?;
    }
    if let Some(device) = sdl::get_sdl_host_wgpu_device(host) {
        window.lend(device.clone())?;
    }
    return Some(window);
}

fn ffi_insert_sdl_window(token: usize, window: FfiSdlWindowEntry) -> Option<()> {
    return FFI_SDL_WINDOWS
        .try_with(|hosts| {
            hosts.try_borrow_mut().ok()?.insert(token, std::rc::Rc::new(window));
            Some(())
        })
        .ok()
        .flatten();
}

fn ffi_find_sdl_window(token: usize) -> Option<std::rc::Rc<FfiSdlWindowEntry>> {
    if !ffi_is_registry_token(token, FFI_SDL_GL_HOST_TOKEN_TAG) {
        return None;
    }
    return FFI_SDL_WINDOWS
        .try_with(|hosts| hosts.try_borrow().ok()?.get(&token).cloned())
        .ok()
        .flatten();
}

fn ffi_take_sdl_window(token: usize) -> Option<FfiSdlWindowEntry> {
    return FFI_SDL_WINDOWS
        .try_with(|hosts| {
            let mut hosts = hosts.try_borrow_mut().ok()?;
            let window = hosts.get(&token)?;
            if std::rc::Rc::strong_count(window) != 1 {
                return None;
            }
            std::rc::Rc::try_unwrap(hosts.remove(&token)?).ok()
        })
        .ok()
        .flatten();
}

fn ffi_get_sdl_window_carrier<T: 'static>(
    host: *const FfiSdlGlHostHandle,
) -> *const T {
    if let Some(owner) = ffi_find_sdl_wgpu_compat(host.addr()) {
        return ffi_get_native_window_carrier(owner.window.get());
    }
    return ffi_find_sdl_window(host.addr())
        .and_then(|entry| entry.get::<T>())
        .map_or(std::ptr::null(), std::ptr::without_provenance);
}

// The host's window targets are shared Refs, handed to C as fresh owned clones rather than tokens:
// a target is an argument the SDK compares by identity, not a carrier it reads.
fn ffi_clone_sdl_window_target<T: 'static>(
    host: *const FfiSdlGlHostHandle,
) -> *mut std::ffi::c_void {
    if let Some(owner) = ffi_find_sdl_wgpu_compat(host.addr()) {
        let handle = ffi_get_native_window_carrier::<flight_sdk::Ref<T>>(owner.window.get());
        return ffi_resolve_native_window_carrier(handle).map_or(
            std::ptr::null_mut(),
            |target| Box::into_raw(Box::new(target)).cast(),
        );
    }
    let Some(entry) = ffi_find_sdl_window(host.addr()) else {
        return std::ptr::null_mut();
    };
    let Ok(carriers) = entry.carriers.try_borrow() else {
        return std::ptr::null_mut();
    };
    return carriers
        .values()
        .find_map(|value| value.downcast_ref::<flight_sdk::Ref<T>>().cloned())
        .map_or(std::ptr::null_mut(), |target| Box::into_raw(Box::new(target)).cast());
}

fn ffi_resolve_sdl_window_carrier<T: Clone + 'static>(handle: *const T) -> Option<T> {
    if let Some(value) = ffi_resolve_native_window_carrier(handle) {
        return Some(value);
    }
    if !ffi_is_registry_token(handle.addr(), FFI_SDL_WINDOW_CARRIER_TOKEN_TAG) {
        return None;
    }
    return FFI_SDL_WINDOWS
        .try_with(|hosts| {
            hosts.try_borrow().ok()?.values().find_map(|entry| {
                entry.carriers.try_borrow().ok()?.get(&handle.addr())?
                    .downcast_ref::<T>().cloned()
            })
        })
        .ok()
        .flatten();
}

fn ffi_create_sdl_wgpu_window(
    options: &flight_host_sdl::SdlHostOptions,
) -> Result<usize, String> {
    let event_loop = unsafe { flight_create_sdl_native_event_loop() };
    if event_loop.is_null() {
        return Err("could not create the SDL native event loop".to_string());
    }
    let title = std::ffi::CString::new(options.title.replace('\0', " "))
        .expect("replacing NUL makes the SDL title representable");
    let mut error = std::ptr::null_mut();
    let window = unsafe {
        flight_create_sdl_native_wgpu_window(
            event_loop,
            title.as_ptr(),
            options.width,
            options.height,
            options.visible,
            &mut error,
        )
    };
    if window.is_null() {
        let message = if error.is_null() {
            "could not create the SDL native WGPU window".to_string()
        } else {
            unsafe { std::ffi::CString::from_raw(error) }
                .into_string()
                .unwrap_or_else(|error| error.into_cstring().to_string_lossy().into_owned())
        };
        let _ = unsafe { flight_destroy_native_event_loop(event_loop) };
        return Err(message);
    }
    let pointer = Box::into_raw(Box::new(FfiSdlWgpuCompatOwner {
        magic: std::cell::Cell::new(FFI_SDL_WGPU_LEGACY_MAGIC),
        created_thread: std::thread::current().id(),
        event_loop: std::cell::Cell::new(event_loop),
        window: std::cell::Cell::new(window),
        run_active: std::cell::Cell::new(false),
    }));
    let Some(token) = ffi_tag_direct_handle(pointer, FFI_SDL_WGPU_LEGACY_TOKEN_TAG) else {
        let _ = unsafe { flight_destroy_native_window(window) };
        let _ = unsafe { flight_destroy_native_event_loop(event_loop) };
        unsafe { drop(Box::from_raw(pointer)) };
        return Err("the SDL compatibility owner alignment could not be tagged".to_string());
    };
    return Ok(token);
}


fn ffi_destroy_sdl_wgpu_window(token: usize) {
    let Some(pointer) = ffi_sdl_wgpu_compat_pointer(token) else {
        return;
    };
    let Some(owner) = (unsafe { pointer.as_ref() }) else {
        return;
    };
    if owner.run_active.get() {
        ffi_record_sdl_gl_failure("return from the SDL run callback before destroying the host".to_string());
        return;
    }
    let window = owner.window.get();
    if !window.is_null() && !unsafe { flight_destroy_native_window(window) } {
        ffi_record_sdl_gl_failure("finish the SDL WGPU frame or return from the pump before destroying the host".to_string());
        return;
    }
    owner.window.set(std::ptr::null_mut());
    let event_loop = owner.event_loop.get();
    if !event_loop.is_null() && !unsafe { flight_destroy_native_event_loop(event_loop) } {
        ffi_record_sdl_gl_failure("destroy the SDL native window before its event loop".to_string());
        return;
    }
    owner.event_loop.set(std::ptr::null_mut());
    owner.magic.set(0);
    unsafe { drop(Box::from_raw(pointer)) };
}

fn ffi_populate_sdl_native_window(pointer: *mut FfiNativeWindowOwner) -> Option<()> {
    let owner = unsafe { pointer.as_ref() }?;
    let backend = owner.backend.try_borrow().ok()?;
    let Some(FfiNativeWindowBackend::Sdl(host)) = backend.as_ref() else {
        return None;
    };
    let host = host.try_borrow().ok()?;
    ffi_native_window_lend(
        pointer,
        flight_host_sdl::get_sdl_host_app_loop_capability(&host).clone(),
    )?;
    ffi_native_window_lend(
        pointer,
        flight_host_sdl::get_sdl_host_app_locale_capability(&host).clone(),
    )?;
    ffi_native_window_lend(
        pointer,
        flight_host_sdl::get_sdl_host_power_capabilities(&host).clone(),
    )?;
    if let Some(capability) = flight_host_sdl::get_sdl_host_power_keep_awake_capability(&host) {
        ffi_native_window_lend(pointer, capability.clone())?;
    }
    if let Some(capability) = flight_host_sdl::get_sdl_host_screen_display_mode_capability(&host) {
        ffi_native_window_lend(pointer, capability.clone())?;
    }
    if let Some(capability) = flight_host_sdl::get_sdl_host_screen_query_capability(&host) {
        ffi_native_window_lend(pointer, capability.clone())?;
    }
    ffi_native_window_lend(
        pointer,
        flight_host_sdl::get_sdl_host_element_fullscreen_capability(&host).clone(),
    )?;
    ffi_native_window_lend(
        pointer,
        flight_host_sdl::get_sdl_host_fullscreen_target(&host).clone(),
    )?;
    ffi_native_window_lend(
        pointer,
        flight_host_sdl::get_sdl_host_input_drop_file_capability(&host).clone(),
    )?;
    ffi_native_window_lend(
        pointer,
        flight_host_sdl::get_sdl_host_input_focus_capability(&host).clone(),
    )?;
    ffi_native_window_lend(
        pointer,
        flight_host_sdl::get_sdl_host_input_cursor_position_capability(&host).clone(),
    )?;
    ffi_native_window_lend(
        pointer,
        flight_host_sdl::get_sdl_host_input_pointer_lock_capability(&host).clone(),
    )?;
    ffi_native_window_lend(
        pointer,
        flight_host_sdl::get_sdl_host_input_text_input_capability(&host).clone(),
    )?;
    ffi_native_window_lend(
        pointer,
        flight_host_sdl::get_sdl_host_pointer_lock_target(&host).clone(),
    )?;
    ffi_native_window_lend(
        pointer,
        flight_host_sdl::get_sdl_host_window_resize_target(&host).clone(),
    )?;
    if let Some(capability) = flight_host_sdl::get_sdl_host_canvas_capability(&host) {
        ffi_native_window_lend(pointer, capability.clone())?;
    }
    ffi_native_window_lend(
        pointer,
        flight_host_sdl::get_sdl_host_input_ingress_capability(&host).clone(),
    )?;
    ffi_native_window_lend(
        pointer,
        flight_host_sdl::get_sdl_host_input_source(&host).clone(),
    )?;
    ffi_native_window_lend(
        pointer,
        flight_host_sdl::get_sdl_host_lifecycle_capability(&host).clone(),
    )?;
    ffi_native_window_lend(
        pointer,
        flight_host_sdl::get_sdl_host_shell_external_capability(&host).clone(),
    )?;
    ffi_native_window_lend(pointer, flight_host_sdl::create_sdl_host_surface(&host))?;
    if let Some(capability) = flight_host_sdl::get_sdl_host_gl_capability(&host) {
        ffi_native_window_lend(pointer, capability.clone())?;
    }
    if let Some(capability) = flight_host_sdl::get_sdl_host_wgpu_capability(&host) {
        ffi_native_window_lend(pointer, capability.clone())?;
    }
    if let Some(device) = flight_host_sdl::get_sdl_host_wgpu_device(&host) {
        ffi_native_window_lend(pointer, device.clone())?;
    }
    if let Some(capability) = flight_host_sdl::get_sdl_host_surface_resize_capability(&host) {
        ffi_native_window_lend(pointer, capability.clone())?;
    }
    if let Some(capability) = flight_host_sdl::get_sdl_host_surface_display_capability(&host) {
        ffi_native_window_lend(pointer, capability.clone())?;
    }
    if let Some(capability) = flight_host_sdl::get_sdl_host_window_attach_capability(&host) {
        ffi_native_window_lend(pointer, capability.clone())?;
    }
    if let Some(capability) = flight_host_sdl::get_sdl_host_window_appearance_capability(&host) {
        ffi_native_window_lend(pointer, capability.clone())?;
    }
    if let Some(capability) = flight_host_sdl::get_sdl_host_window_attention_capability(&host) {
        ffi_native_window_lend(pointer, capability.clone())?;
    }
    if let Some(capability) = flight_host_sdl::get_sdl_host_window_focus_capability(&host) {
        ffi_native_window_lend(pointer, capability.clone())?;
    }
    if let Some(capability) = flight_host_sdl::get_sdl_host_window_fullscreen_capability(&host) {
        ffi_native_window_lend(pointer, capability.clone())?;
    }
    if let Some(capability) = flight_host_sdl::get_sdl_host_window_geometry_capability(&host) {
        ffi_native_window_lend(pointer, capability.clone())?;
    }
    if let Some(capability) = flight_host_sdl::get_sdl_host_window_lifecycle_capability(&host) {
        ffi_native_window_lend(pointer, capability.clone())?;
    }
    if let Some(capability) = flight_host_sdl::get_sdl_host_window_size_constraints_capability(&host) {
        ffi_native_window_lend(pointer, capability.clone())?;
    }
    if let Some(capability) = flight_host_sdl::get_sdl_host_window_state_capability(&host) {
        ffi_native_window_lend(pointer, capability.clone())?;
    }
    if let Some(capability) = flight_host_sdl::get_sdl_host_window_visibility_capability(&host) {
        ffi_native_window_lend(pointer, capability.clone())?;
    }
    if let Some(capability) = flight_host_sdl::get_sdl_host_window_z_order_capability(&host) {
        ffi_native_window_lend(pointer, capability.clone())?;
    }
    ffi_native_window_lend(
        pointer,
        flight_host_sdl::get_sdl_host_window_capabilities(&host).clone(),
    )?;
    ffi_native_window_lend(
        pointer,
        flight_host_sdl::get_sdl_host_native_window(&host).clone(),
    )?;
    return Some(());
}

#[doc = "flight-ffi section|FLIGHT_HOST_SDL"]
#[doc = "flight-ffi contract|Creates a directly owned SDL event-loop handle on the calling thread without a window, callback, hidden thread or ambient registry. Create an SDL native window through it, pump it explicitly, destroy every child window, then destroy the loop. Returns NULL only when the aligned owner cannot be represented."]
#[doc = "flight-ffi ownership|owned-return|flight_free_native_event_loop|FfiNativeEventLoopHandle"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_create_sdl_native_event_loop(
) -> *mut FfiNativeEventLoopHandle {
    return ffi_create_native_event_loop(FfiNativeBackendKind::Sdl);
}

fn ffi_create_sdl_native_window_from_options(
    event_loop: *mut FfiNativeEventLoopHandle,
    options: &flight_host_sdl::SdlHostOptions,
) -> Result<*mut FfiNativeWindowHandle, String> {
    if !ffi_native_event_loop_accepts(event_loop, FfiNativeBackendKind::Sdl) {
        return Err("the SDL native event loop is invalid, busy or wrong-thread".to_string());
    }
    if !options.width.is_finite()
        || !options.height.is_finite()
        || options.width <= 0.0
        || options.height <= 0.0
    {
        return Err("SDL native-window dimensions must be finite and positive".to_string());
    }
    let host = flight_host_sdl::create_sdl_host(options)
        .map_err(|failure| flight_host_sdl::explain_sdl_host_failure(&failure))?;
    let pointer = ffi_create_native_window(
        event_loop,
        FfiNativeBackendKind::Sdl,
        FfiNativeWindowBackend::Sdl(std::cell::RefCell::new(host)),
    )
    .ok_or_else(|| "the SDL native event loop is invalid, busy or wrong-thread".to_string())?;
    if ffi_populate_sdl_native_window(pointer).is_none() {
        let handle = ffi_native_window_handle(pointer).unwrap_or(std::ptr::null_mut());
        let _ = unsafe { flight_destroy_native_window(handle) };
        return Err("could not expose the SDL native window carriers".to_string());
    }
    return ffi_native_window_handle(pointer)
        .ok_or_else(|| "the SDL native window alignment could not be tagged".to_string());
}

#[doc = "flight-ffi section|FLIGHT_HOST_SDL"]
#[doc = "flight-ffi contract|Creates one SDL GL window as a direct child of an SDL native event loop from borrowed GL host options. NULL options select an 800x600 visible GL window. WGPU options are refused. The loop and window remain creator-thread confined; Flight starts no thread and presentation remains explicit through the lent GL capability and surface. On failure returns NULL and writes an owned diagnostic through optional out_error; release it with flight_free_string."]
#[doc = "flight-ffi ownership|owned-return|flight_free_native_window|FfiNativeWindowHandle"]
#[doc = "flight-ffi nullable|options,out_error"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_create_sdl_native_gl_window(
    event_loop: *mut FfiNativeEventLoopHandle,
    options: *const flight_host_sdl::SdlHostOptions,
    out_error: *mut *mut std::ffi::c_char,
) -> *mut FfiNativeWindowHandle {
    unsafe { ffi_clear_native_window_error(out_error) };
    let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let options = unsafe { options.as_ref() }.cloned().unwrap_or_else(|| {
            flight_host_sdl::create_sdl_host_options(
                "",
                800.0,
                600.0,
                true,
                flight_host_sdl::SdlHostRenderBackend::Gl,
            )
        });
        if options.render_backend != flight_host_sdl::SdlHostRenderBackend::Gl {
            return Err("SDL native GL window creation requires GL host options".to_string());
        }
        return ffi_create_sdl_native_window_from_options(event_loop, &options);
    }));
    return match result {
        Ok(Ok(window)) => window,
        Ok(Err(message)) => {
            unsafe { ffi_write_native_window_error(out_error, &message) };
            std::ptr::null_mut()
        }
        Err(_) => {
            unsafe {
                ffi_write_native_window_error(out_error, "SDL native GL window creation panicked")
            };
            std::ptr::null_mut()
        }
    };
}

#[doc = "flight-ffi section|FLIGHT_HOST_SDL"]
#[doc = "flight-ffi contract|Creates one SDL WGPU window as a direct child of an SDL native event loop. Title is borrowed UTF-8; NULL or invalid UTF-8 selects an empty title. Dimensions are finite positive logical pixels. The loop and window remain creator-thread confined. Flight owns the SDL window and WGPU presentation state, starts no thread and presents only through the existing Flight surface/render-target APIs. On failure returns NULL and writes an owned diagnostic through optional out_error; release it with flight_free_string."]
#[doc = "flight-ffi ownership|owned-return|flight_free_native_window|FfiNativeWindowHandle"]
#[doc = "flight-ffi nullable|title,out_error"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_create_sdl_native_wgpu_window(
    event_loop: *mut FfiNativeEventLoopHandle,
    title: *const std::ffi::c_char,
    width: f64,
    height: f64,
    visible: bool,
    out_error: *mut *mut std::ffi::c_char,
) -> *mut FfiNativeWindowHandle {
    unsafe { ffi_clear_native_window_error(out_error) };
    let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let title = unsafe { ffi_c_str(title) }.unwrap_or("");
        let options = flight_host_sdl::create_sdl_host_options(
            title,
            width,
            height,
            visible,
            flight_host_sdl::SdlHostRenderBackend::Wgpu,
        );
        return ffi_create_sdl_native_window_from_options(event_loop, &options);
    }));
    return match result {
        Ok(Ok(window)) => window,
        Ok(Err(message)) => {
            unsafe { ffi_write_native_window_error(out_error, &message) };
            std::ptr::null_mut()
        }
        Err(_) => {
            unsafe { ffi_write_native_window_error(out_error, "SDL native window creation panicked") };
            std::ptr::null_mut()
        }
    };
}

#[doc = "flight-ffi section|FLIGHT_HOST_SDL"]
#[doc = "flight-ffi contract|Returns owned options selecting the WGPU backend for an SDL window of the given logical size. Title is borrowed UTF-8. NULL or invalid UTF-8 selects an empty title."]
#[doc = "flight-ffi ownership|owned-return|flight_free_sdl_host_options|flight_host_sdl::SdlHostOptions"]
#[doc = "flight-ffi nullable|title"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_create_sdl_host_wgpu_options(title: *const std::ffi::c_char, width: f64, height: f64, visible: bool) -> *mut flight_host_sdl::SdlHostOptions {
    let title = unsafe { ffi_c_str(title) }.unwrap_or("");
    return Box::into_raw(Box::new(flight_host_sdl::create_sdl_host_options(
        title, width, height, visible, flight_host_sdl::SdlHostRenderBackend::Wgpu,
    )));
}

#[doc = "flight-ffi section|FLIGHT_HOST_SDL"]
#[doc = "flight-ffi contract|Lends one canonical WGPU render target for the SDL window. Returns NULL for GL, a stale or foreign-thread host, or failed creation. End every open frame before destroying the host."]
#[doc = "flight-ffi ownership|borrowed|the SDL window host remains live"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_create_sdl_host_render_target(host: *const FfiSdlGlHostHandle) -> *const flight_sdk::WgpuRenderTarget {
    return std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let owner = ffi_find_sdl_wgpu_compat(host.addr())?;
        let window = owner.window.get();
        let existing = ffi_get_native_window_carrier::<flight_sdk::WgpuRenderTarget>(window);
        if !existing.is_null() {
            return Some(existing.addr());
        }
        let target = ffi_with_sdl_wgpu_compat_host(owner, |host| {
            let options = flight_sdk::WgpuScreenRenderTargetOptions {
                format: flight_host_sdl::get_sdl_host_wgpu_format(host),
                ..Default::default()
            };
            return Some(flight_sdk::WgpuRenderTarget::Screen(std::sync::Arc::new(
                std::sync::RwLock::new(flight_sdk::create_wgpu_screen_render_target(
                    flight_host_sdl::get_sdl_host_wgpu_capability(host)?,
                    flight_host_sdl::get_sdl_host_wgpu_device(host)?,
                    &flight_host_sdl::create_sdl_host_surface(host),
                    Some(&options),
                )),
            )));
        })?;
        let pointer = ffi_native_window_pointer(window)?;
        ffi_native_window_lend(pointer, target)?;
        let target = ffi_get_native_window_carrier::<flight_sdk::WgpuRenderTarget>(window);
        return (!target.is_null()).then_some(target.addr());
    }))
    .ok()
    .flatten()
    .map_or(std::ptr::null(), std::ptr::without_provenance);
}

#[doc = "flight-ffi section|FLIGHT_HOST_SDL"]
#[doc = "flight-ffi contract|Lends the HostAppLoopCapability from the SDL window host on its creator thread. Returns NULL for an unavailable capability or a refused host."]
#[doc = "flight-ffi ownership|borrowed|the SDL window host remains live"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_get_sdl_host_app_loop_capability(host: *const FfiSdlGlHostHandle) -> *const flight_sdk::HostAppLoopCapability {
    return ffi_get_sdl_window_carrier(host);
}

#[doc = "flight-ffi section|FLIGHT_HOST_SDL"]
#[doc = "flight-ffi contract|Lends the HostAppLocaleCapability snapshot from the SDL window host on its creator thread. Returns NULL for a refused host."]
#[doc = "flight-ffi ownership|borrowed|the SDL window host remains live"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_get_sdl_host_app_locale_capability(host: *const FfiSdlGlHostHandle) -> *const flight_sdk::HostAppLocaleCapability {
    return ffi_get_sdl_window_carrier(host);
}

#[doc = "flight-ffi section|FLIGHT_HOST_SDL"]
#[doc = "flight-ffi contract|Lends the SDL window host's HostPowerCapabilities on its creator thread. A refused host returns NULL."]
#[doc = "flight-ffi ownership|borrowed|the SDL window host remains live"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_get_sdl_host_power_capabilities(host: *const FfiSdlGlHostHandle) -> *const flight_sdk::HostPowerCapabilities {
    return ffi_get_sdl_window_carrier(host);
}

#[doc = "flight-ffi section|FLIGHT_HOST_SDL"]
#[doc = "flight-ffi contract|Lends the SDL window host's HostPowerKeepAwakeCapability on its creator thread. Returns NULL when the video driver has no display inhibition or the host is refused."]
#[doc = "flight-ffi ownership|borrowed|the SDL window host remains live"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_get_sdl_host_power_keep_awake_capability(host: *const FfiSdlGlHostHandle) -> *const flight_sdk::HostPowerKeepAwakeCapability {
    return ffi_get_sdl_window_carrier(host);
}

#[doc = "flight-ffi section|FLIGHT_HOST_SDL"]
#[doc = "flight-ffi contract|Changes display sleep inhibition through the borrowed SDL keep-awake capability on the window's creator thread. True means the requested state took effect or was already set. Returns false for an invalid, stale or wrong-thread capability, or if the native change failed."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_set_sdl_host_display_keep_awake(capability: *const flight_sdk::HostPowerKeepAwakeCapability, enabled: bool) -> bool {
    let Some(capability) = ffi_resolve_sdl_window_carrier(capability) else {
        return false;
    };
    return crate::async_callback::set_ffi_native_display_keep_awake(&capability, enabled);
}

#[doc = "flight-ffi section|FLIGHT_HOST_SDL"]
#[doc = "flight-ffi contract|Queues the native window cursor from a borrowed UTF-8 CSS cursor name. NULL restores the platform default, `none` hides the cursor and an unknown name uses the default. The creator thread applies the cursor during flight_pump_sdl_host. Returns false for invalid UTF-8 or a stale, forged or foreign-thread host."]
#[doc = "flight-ffi nullable|cursor"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_set_sdl_host_cursor(host: *const FfiSdlGlHostHandle, cursor: *const std::ffi::c_char) -> bool {
    let cursor = if cursor.is_null() {
        None
    } else {
        let Ok(cursor) = unsafe { std::ffi::CStr::from_ptr(cursor) }.to_str() else {
            return false;
        };
        Some(cursor)
    };
    return std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        if let Some(owner) = ffi_find_sdl_wgpu_compat(host.addr()) {
            return ffi_with_sdl_wgpu_compat_host(owner, |host| {
                flight_host_sdl::get_sdl_host_cursor_backend(host).set_cursor(cursor);
                return Some(());
            });
        }
        if ffi_find_sdl_window(host.addr()).is_some() {
            return ffi_with_sdl_gl_registry(|registry| {
                let gl_host = registry.hosts.get(&host.addr())?;
                let host = ffi_get_sdl_gl_host(gl_host)?;
                flight_host_sdl::get_sdl_host_cursor_backend(host).set_cursor(cursor);
                return Some(());
            })
            .flatten();
        }
        return None;
    }))
    .ok()
    .flatten()
    .is_some();
}

#[doc = "flight-ffi section|FLIGHT_HOST_SDL"]
#[doc = "flight-ffi contract|Lends the HostCanvasCapability from the SDL window host on its creator thread. Returns NULL for a stale, forged or foreign-thread host."]
#[doc = "flight-ffi ownership|borrowed|the SDL window host remains live"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_get_sdl_host_canvas_capability(host: *const FfiSdlGlHostHandle) -> *const flight_sdk::HostCanvasCapability {
    return ffi_get_sdl_window_carrier(host);
}

#[doc = "flight-ffi section|FLIGHT_HOST_SDL"]
#[doc = "flight-ffi contract|Lends the HostInputDropFileCapability from the SDL window host on its creator thread. It accepts only the host input target returned by flight_get_sdl_host_pointer_lock_target. Returns NULL for a refused host."]
#[doc = "flight-ffi ownership|borrowed|the SDL window host remains live"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_get_sdl_host_input_drop_file_capability(host: *const FfiSdlGlHostHandle) -> *const flight_sdk::HostInputDropFileCapability {
    return ffi_get_sdl_window_carrier(host);
}

#[doc = "flight-ffi section|FLIGHT_HOST_SDL"]
#[doc = "flight-ffi contract|Lends the HostInputFocusCapability from the SDL window host on its creator thread. It accepts only the host input target returned by flight_get_sdl_host_pointer_lock_target. Returns NULL for a refused host."]
#[doc = "flight-ffi ownership|borrowed|the SDL window host remains live"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_get_sdl_host_input_focus_capability(host: *const FfiSdlGlHostHandle) -> *const flight_sdk::HostInputFocusCapability {
    return ffi_get_sdl_window_carrier(host);
}

#[doc = "flight-ffi section|FLIGHT_HOST_SDL"]
#[doc = "flight-ffi contract|Lends the HostInputIngressCapability from the SDL window host on its creator thread. Returns NULL for an unavailable capability or a refused host."]
#[doc = "flight-ffi ownership|borrowed|the SDL window host remains live"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_get_sdl_host_input_ingress_capability(host: *const FfiSdlGlHostHandle) -> *const flight_sdk::HostInputIngressCapability {
    return ffi_get_sdl_window_carrier(host);
}

#[doc = "flight-ffi section|FLIGHT_HOST_SDL"]
#[doc = "flight-ffi contract|Lends the HostElementFullscreenCapability from the SDL window host on its creator thread. It accepts only the target from flight_get_sdl_host_fullscreen_target; any other target settles false. A request settles once flight_pump_sdl_host applies it, true when the window reached the requested state. Returns NULL for a refused host."]
#[doc = "flight-ffi ownership|borrowed|the SDL window host remains live"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_get_sdl_host_element_fullscreen_capability(host: *const FfiSdlGlHostHandle) -> *const flight_sdk::HostElementFullscreenCapability {
    return ffi_get_sdl_window_carrier(host);
}

#[doc = "flight-ffi section|FLIGHT_HOST_SDL"]
#[doc = "flight-ffi contract|Returns a fresh owned share of the FullscreenTargetHandle naming the SDL host window, the one target its element fullscreen capability accepts. Returns NULL for a refused host."]
#[doc = "flight-ffi ownership|owned-return|flight_free_fullscreen_target_handle_ref|flight_sdk::Ref<flight_sdk::FullscreenTargetHandle>"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_get_sdl_host_fullscreen_target(host: *const FfiSdlGlHostHandle) -> *mut std::ffi::c_void {
    return ffi_clone_sdl_window_target::<flight_sdk::FullscreenTargetHandle>(host);
}

#[doc = "flight-ffi section|FLIGHT_HOST_SDL"]
#[doc = "flight-ffi contract|Lends the HostInputPointerLockCapability from the SDL window host on its creator thread, backed by SDL relative mouse mode on the host window. It accepts only the target from flight_get_sdl_host_pointer_lock_target; any other target reports target-not-found. A request or exit settles once flight_pump_sdl_host applies it. Returns NULL for a refused host."]
#[doc = "flight-ffi ownership|borrowed|the SDL window host remains live"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_get_sdl_host_input_pointer_lock_capability(host: *const FfiSdlGlHostHandle) -> *const flight_sdk::HostInputPointerLockCapability {
    return ffi_get_sdl_window_carrier(host);
}

#[doc = "flight-ffi section|FLIGHT_HOST_SDL"]
#[doc = "flight-ffi contract|Returns a fresh owned share of the InputTargetHandle naming the SDL host window, the one target its pointer-lock capability accepts. Returns NULL for a refused host."]
#[doc = "flight-ffi ownership|owned-return|flight_free_input_target_handle_ref|flight_sdk::Ref<flight_sdk::InputTargetHandle>"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_get_sdl_host_pointer_lock_target(host: *const FfiSdlGlHostHandle) -> *mut std::ffi::c_void {
    return ffi_clone_sdl_window_target::<flight_sdk::InputTargetHandle>(host);
}

#[doc = "flight-ffi section|FLIGHT_HOST_SDL"]
#[doc = "flight-ffi contract|Returns a fresh owned share of the WindowResizeTargetHandle naming the SDL host window's content box, for flight_attach_window_resize with the host's geometry capability. Returns NULL for a refused host."]
#[doc = "flight-ffi ownership|owned-return|flight_free_window_resize_target_handle_ref|flight_sdk::Ref<flight_sdk::WindowResizeTargetHandle>"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_get_sdl_host_window_resize_target(host: *const FfiSdlGlHostHandle) -> *mut std::ffi::c_void {
    return ffi_clone_sdl_window_target::<flight_sdk::WindowResizeTargetHandle>(host);
}

#[doc = "flight-ffi section|FLIGHT_HOST_SDL"]
#[doc = "flight-ffi contract|Lends the SDL window host's own NativeWindowHandle on its creator thread, as an opaque identity for flight_attach_window with the host's attach capability. It names the window; it is not a platform window pointer. Returns NULL for a refused host."]
#[doc = "flight-ffi ownership|borrowed|the SDL window host remains live"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_get_sdl_host_native_window(host: *const FfiSdlGlHostHandle) -> *const flight_sdk::NativeWindowHandle {
    return ffi_get_sdl_window_carrier(host);
}

#[doc = "flight-ffi section|FLIGHT_HOST_SDL"]
#[doc = "flight-ffi contract|Lends the InputIngressSource from the SDL window host on its creator thread. Returns NULL for an unavailable capability or a refused host."]
#[doc = "flight-ffi ownership|borrowed|the SDL window host remains live"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_get_sdl_host_input_source(host: *const FfiSdlGlHostHandle) -> *const flight_sdk::InputIngressSource {
    return ffi_get_sdl_window_carrier(host);
}

#[doc = "flight-ffi section|FLIGHT_HOST_SDL"]
#[doc = "flight-ffi contract|Lends the HostInputCursorPositionCapability from the SDL window host on its creator thread. It accepts only the InputIngressSource returned by flight_get_sdl_host_input_source; finite window-relative logical coordinates are queued until flight_pump_sdl_host applies them. Returns NULL for a refused host."]
#[doc = "flight-ffi ownership|borrowed|the SDL window host remains live"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_get_sdl_host_input_cursor_position_capability(host: *const FfiSdlGlHostHandle) -> *const flight_sdk::HostInputCursorPositionCapability {
    return ffi_get_sdl_window_carrier(host);
}

#[doc = "flight-ffi section|FLIGHT_HOST_SDL"]
#[doc = "flight-ffi contract|Lends the HostInputTextInputCapability from the SDL window host on its creator thread. It accepts only the InputIngressSource returned by flight_get_sdl_host_input_source; valid candidate rectangles are queued until flight_pump_sdl_host applies them. Returns NULL for a refused host."]
#[doc = "flight-ffi ownership|borrowed|the SDL window host remains live"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_get_sdl_host_input_text_input_capability(host: *const FfiSdlGlHostHandle) -> *const flight_sdk::HostInputTextInputCapability {
    return ffi_get_sdl_window_carrier(host);
}

#[doc = "flight-ffi section|FLIGHT_HOST_SDL"]
#[doc = "flight-ffi contract|Lends the HostLifecycleCapability from the SDL window host on its creator thread. Returns NULL for an unavailable capability or a refused host."]
#[doc = "flight-ffi ownership|borrowed|the SDL window host remains live"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_get_sdl_host_lifecycle_capability(host: *const FfiSdlGlHostHandle) -> *const flight_sdk::HostLifecycleCapability {
    return ffi_get_sdl_window_carrier(host);
}

#[doc = "flight-ffi section|FLIGHT_HOST_SDL"]
#[doc = "flight-ffi contract|Lends the HostShellExternalCapability backed by SDL's native system URL handler. Pass it to flight_open_shell_external_url with an explicit scheme policy. Returns NULL for a refused host."]
#[doc = "flight-ffi ownership|borrowed|the SDL window host remains live"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_get_sdl_host_shell_external_capability(host: *const FfiSdlGlHostHandle) -> *const flight_sdk::HostShellExternalCapability {
    return ffi_get_sdl_window_carrier(host);
}

#[doc = "flight-ffi section|FLIGHT_HOST_SDL"]
#[doc = "flight-ffi contract|Lends the HostGlCapability from the SDL window host on its creator thread. Returns NULL for a WGPU, stale or foreign-thread host."]
#[doc = "flight-ffi ownership|borrowed|the SDL window host remains live"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_get_sdl_host_gl_capability(host: *const FfiSdlGlHostHandle) -> *const flight_sdk::HostGlCapability {
    return ffi_get_sdl_window_carrier(host);
}

#[doc = "flight-ffi section|FLIGHT_HOST_SDL"]
#[doc = "flight-ffi contract|Lends the HostWgpuCapability from the SDL window host on its creator thread. Returns NULL for an unavailable capability or a refused host."]
#[doc = "flight-ffi ownership|borrowed|the SDL window host remains live"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_get_sdl_host_wgpu_capability(host: *const FfiSdlGlHostHandle) -> *const flight_sdk::HostWgpuCapability {
    return ffi_get_sdl_window_carrier(host);
}

#[doc = "flight-ffi section|FLIGHT_HOST_SDL"]
#[doc = "flight-ffi contract|Lends the WgpuDevice from the SDL window host on its creator thread. Returns NULL for an unavailable capability or a refused host."]
#[doc = "flight-ffi ownership|borrowed|the SDL window host remains live"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_get_sdl_host_wgpu_device(host: *const FfiSdlGlHostHandle) -> *const flight_sdk::WgpuDevice {
    return ffi_get_sdl_window_carrier(host);
}

#[doc = "flight-ffi section|FLIGHT_HOST_SDL"]
#[doc = "flight-ffi contract|Lends the SurfaceRef from the SDL window host on its creator thread. Returns NULL for an unavailable capability or a refused host."]
#[doc = "flight-ffi ownership|borrowed|the SDL window host remains live"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_create_sdl_host_surface(host: *const FfiSdlGlHostHandle) -> *const flight_sdk::SurfaceRef {
    return ffi_get_sdl_window_carrier(host);
}

fn ffi_pump_sdl_window_once(
    handle: *const FfiSdlGlHostHandle,
) -> Option<Result<flight_host_sdl::SdlPumpStatus, flight_host_sdl::SdlHostFailure>> {
    return std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        if let Some(owner) = ffi_find_sdl_wgpu_compat(handle.addr()) {
            let mut exit_code = 0;
            return match unsafe {
                flight_pump_native_event_loop(owner.event_loop.get(), &mut exit_code)
            } {
                0 => Some(Ok(flight_host_sdl::SdlPumpStatus::Continue)),
                1 => Some(Ok(flight_host_sdl::SdlPumpStatus::Exit(exit_code))),
                _ => None,
            };
        }
        ffi_find_sdl_window(handle.addr())?;
        return ffi_with_sdl_gl_registry(|registry| {
            let entry = registry.hosts.get_mut(&handle.addr())?;
            let host = ffi_get_sdl_gl_host_mut(entry)?;
            Some(flight_host_sdl::pump_sdl_host(host))
        }).flatten();
    })).ok().flatten();
}

fn ffi_stop_sdl_window(token: usize) -> bool {
    if let Some(owner) = ffi_find_sdl_wgpu_compat(token) {
        return unsafe { flight_request_native_event_loop_exit(owner.event_loop.get()) };
    }
    return ffi_with_sdl_gl_registry(|registry| {
        registry.hosts.get(&token).and_then(ffi_get_sdl_gl_host).is_some_and(|host| flight_host_sdl::request_sdl_host_exit(host).is_ok())
    }).unwrap_or(false);
}

// Keeps the run active between pumps, when foreign callbacks can access lent records and draw.
enum FfiSdlRunClaim {
    Wgpu(*mut FfiSdlWgpuCompatOwner),
    Gl(std::rc::Rc<FfiSdlWindowEntry>),
}

fn ffi_claim_sdl_run(token: usize) -> Option<FfiSdlRunClaim> {
    if let Some(pointer) = ffi_sdl_wgpu_compat_pointer(token) {
        let owner = unsafe { pointer.as_ref() }?;
        if owner.window.get().is_null()
            || owner.event_loop.get().is_null()
            || owner.run_active.replace(true)
        {
            return None;
        }
        return Some(FfiSdlRunClaim::Wgpu(pointer));
    }
    let entry = ffi_find_sdl_window(token)?;
    if entry.run_active.replace(true) {
        return None;
    }
    return Some(FfiSdlRunClaim::Gl(entry));
}

impl Drop for FfiSdlRunClaim {
    fn drop(&mut self) {
        match self {
            Self::Wgpu(pointer) => {
                if let Some(owner) = unsafe { pointer.as_ref() } {
                    owner.run_active.set(false);
                }
            }
            Self::Gl(entry) => entry.run_active.set(false),
        }
    }
}

#[doc = "flight-ffi section|FLIGHT_HOST_SDL"]
#[doc = "flight-ffi contract|Pumps the SDL window on its creator thread and invokes frame with elapsed milliseconds until it returns false or SDL exits. The callback may draw or query capabilities, but cannot recursively pump, run or destroy the host. Returns false for NULL, refused or busy hosts, NULL callbacks, and SDL failures."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_run_sdl_host(host: *mut FfiSdlGlHostHandle, frame: Option<extern "C" fn(*mut std::ffi::c_void, f64) -> bool>, frame_ctx: *mut std::ffi::c_void) -> bool {
    let Some(frame) = frame else { return false };
    let app_loop = ffi_get_sdl_window_carrier::<flight_sdk::HostAppLoopCapability>(host);
    let Some(app_loop) = ffi_resolve_sdl_window_carrier(app_loop) else { return false };
    // A callback during a standalone pump also finds the native host already mutably borrowed.
    // The first pump below then refuses it without calling the frame callback.
    let Some(_claim) = ffi_claim_sdl_run(host.addr()) else { return false };
    loop {
        match ffi_pump_sdl_window_once(host) {
            Some(Ok(flight_host_sdl::SdlPumpStatus::Continue)) => {}
            Some(Ok(flight_host_sdl::SdlPumpStatus::Exit(_))) => return true,
            Some(Err(failure)) => {
                ffi_record_sdl_gl_failure(flight_host_sdl::explain_sdl_host_failure(&failure));
                return false;
            }
            None => return false,
        }
        if !frame(frame_ctx, (app_loop.now)()) {
            return ffi_stop_sdl_window(host.addr());
        }
        std::thread::sleep(std::time::Duration::from_millis(1));
    }
}

#[doc = "flight-ffi section|FLIGHT_HOST_SDL"]
#[doc = "flight-ffi contract|Lends the HostWindowAppearanceCapability from the SDL window host on its creator thread. Returns NULL for an unavailable capability or a refused host."]
#[doc = "flight-ffi ownership|borrowed|the SDL window host remains live"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_get_sdl_host_window_appearance_capability(host: *const FfiSdlGlHostHandle) -> *const flight_sdk::HostWindowAppearanceCapability {
    return ffi_get_sdl_window_carrier(host);
}

#[doc = "flight-ffi section|FLIGHT_HOST_SDL"]
#[doc = "flight-ffi contract|Lends the HostWindowAttachCapability from the SDL window host on its creator thread. It attaches an app window only to this host's own window, the NativeWindowHandle from flight_get_sdl_host_native_window; any other handle returns false. One app window holds the attachment at a time. Closing it through the window lifecycle capability detaches it: a host-owned window stays open, a Flight-owned window closes. Adopting a native window created outside this host is not supported. Returns NULL for a refused host."]
#[doc = "flight-ffi ownership|borrowed|the SDL window host remains live"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_get_sdl_host_window_attach_capability(host: *const FfiSdlGlHostHandle) -> *const flight_sdk::HostWindowAttachCapability {
    return ffi_get_sdl_window_carrier(host);
}

#[doc = "flight-ffi section|FLIGHT_HOST_SDL"]
#[doc = "flight-ffi contract|Lends the HostWindowAttentionCapability from the SDL window host on its creator thread. It flashes the native window until focused, briefly flashes its frame, or cancels an outstanding request on the next pump. Returns NULL for a refused host."]
#[doc = "flight-ffi ownership|borrowed|the SDL window host remains live"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_get_sdl_host_window_attention_capability(host: *const FfiSdlGlHostHandle) -> *const flight_sdk::HostWindowAttentionCapability {
    return ffi_get_sdl_window_carrier(host);
}

#[doc = "flight-ffi section|FLIGHT_HOST_SDL"]
#[doc = "flight-ffi contract|Lends the HostWindowFocusCapability from the SDL window host on its creator thread. Returns NULL for an unavailable capability or a refused host."]
#[doc = "flight-ffi ownership|borrowed|the SDL window host remains live"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_get_sdl_host_window_focus_capability(host: *const FfiSdlGlHostHandle) -> *const flight_sdk::HostWindowFocusCapability {
    return ffi_get_sdl_window_carrier(host);
}

#[doc = "flight-ffi section|FLIGHT_HOST_SDL"]
#[doc = "flight-ffi contract|Lends the HostWindowFullscreenCapability from the SDL window host on its creator thread. Returns NULL for an unavailable capability or a refused host."]
#[doc = "flight-ffi ownership|borrowed|the SDL window host remains live"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_get_sdl_host_window_fullscreen_capability(host: *const FfiSdlGlHostHandle) -> *const flight_sdk::HostWindowFullscreenCapability {
    return ffi_get_sdl_window_carrier(host);
}

#[doc = "flight-ffi section|FLIGHT_HOST_SDL"]
#[doc = "flight-ffi contract|Lends the HostWindowGeometryCapability from the SDL window host on its creator thread. Returns NULL for an unavailable capability or a refused host."]
#[doc = "flight-ffi ownership|borrowed|the SDL window host remains live"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_get_sdl_host_window_geometry_capability(host: *const FfiSdlGlHostHandle) -> *const flight_sdk::HostWindowGeometryCapability {
    return ffi_get_sdl_window_carrier(host);
}

#[doc = "flight-ffi section|FLIGHT_HOST_SDL"]
#[doc = "flight-ffi contract|Lends the HostWindowLifecycleCapability from the SDL window host on its creator thread. Returns NULL for an unavailable capability or a refused host."]
#[doc = "flight-ffi ownership|borrowed|the SDL window host remains live"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_get_sdl_host_window_lifecycle_capability(host: *const FfiSdlGlHostHandle) -> *const flight_sdk::HostWindowLifecycleCapability {
    return ffi_get_sdl_window_carrier(host);
}

#[doc = "flight-ffi section|FLIGHT_HOST_SDL"]
#[doc = "flight-ffi contract|Lends the HostWindowSizeConstraintsCapability from the SDL window host on its creator thread. Returns NULL for an unavailable capability or a refused host."]
#[doc = "flight-ffi ownership|borrowed|the SDL window host remains live"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_get_sdl_host_window_size_constraints_capability(host: *const FfiSdlGlHostHandle) -> *const flight_sdk::HostWindowSizeConstraintsCapability {
    return ffi_get_sdl_window_carrier(host);
}

#[doc = "flight-ffi section|FLIGHT_HOST_SDL"]
#[doc = "flight-ffi contract|Lends the HostWindowStateCapability from the SDL window host on its creator thread. Returns NULL for an unavailable capability or a refused host."]
#[doc = "flight-ffi ownership|borrowed|the SDL window host remains live"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_get_sdl_host_window_state_capability(host: *const FfiSdlGlHostHandle) -> *const flight_sdk::HostWindowStateCapability {
    return ffi_get_sdl_window_carrier(host);
}

#[doc = "flight-ffi section|FLIGHT_HOST_SDL"]
#[doc = "flight-ffi contract|Lends the HostWindowVisibilityCapability from the SDL window host on its creator thread. Returns NULL for an unavailable capability or a refused host."]
#[doc = "flight-ffi ownership|borrowed|the SDL window host remains live"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_get_sdl_host_window_visibility_capability(host: *const FfiSdlGlHostHandle) -> *const flight_sdk::HostWindowVisibilityCapability {
    return ffi_get_sdl_window_carrier(host);
}

#[doc = "flight-ffi section|FLIGHT_HOST_SDL"]
#[doc = "flight-ffi contract|Lends the HostWindowZOrderCapability from the SDL window host on its creator thread. Returns NULL for an unavailable capability or a refused host."]
#[doc = "flight-ffi ownership|borrowed|the SDL window host remains live"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_get_sdl_host_window_z_order_capability(host: *const FfiSdlGlHostHandle) -> *const flight_sdk::HostWindowZOrderCapability {
    return ffi_get_sdl_window_carrier(host);
}

#[doc = "flight-ffi section|FLIGHT_HOST_SDL"]
#[doc = "flight-ffi contract|Lends the HostWindowCapabilities from the SDL window host on its creator thread. Returns NULL for an unavailable capability or a refused host."]
#[doc = "flight-ffi ownership|borrowed|the SDL window host remains live"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_get_sdl_host_window_capabilities(host: *const FfiSdlGlHostHandle) -> *const flight_sdk::HostWindowCapabilities {
    return ffi_get_sdl_window_carrier(host);
}

#[doc = "flight-ffi section|FLIGHT_HOST_SDL"]
#[doc = "flight-ffi contract|Lends the HostScreenDisplayModeCapability from the SDL window host on its creator thread. It enumerates the native exclusive-fullscreen modes for the requested ScreenInfo id. Returns NULL for an unavailable capability or a refused host."]
#[doc = "flight-ffi ownership|borrowed|the SDL window host remains live"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_get_sdl_host_screen_display_mode_capability(host: *const FfiSdlGlHostHandle) -> *const flight_sdk::HostScreenDisplayModeCapability {
    return ffi_get_sdl_window_carrier(host);
}

#[doc = "flight-ffi section|FLIGHT_HOST_SDL"]
#[doc = "flight-ffi contract|Lends the HostScreenQueryCapability from the SDL window host on its creator thread. Returns NULL for an unavailable capability or a refused host."]
#[doc = "flight-ffi ownership|borrowed|the SDL window host remains live"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_get_sdl_host_screen_query_capability(host: *const FfiSdlGlHostHandle) -> *const flight_sdk::HostScreenQueryCapability {
    return ffi_get_sdl_window_carrier(host);
}
