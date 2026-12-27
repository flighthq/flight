const FFI_SDL_WGPU_LEGACY_MAGIC: u64 = 0x464C_5357_4C45_4731;
const FFI_SDL_GL_LEGACY_MAGIC: u64 = 0x464C_5347_4C45_4731;

// The legacy single-call WGPU handle owns the same explicit loop/window pair exposed to C. It is
// only an adapter over those owners: SDL state and carriers remain in the direct native window.
#[repr(C, align(256))]
struct FfiSdlWgpuCompatOwner {
    magic: std::cell::Cell<u64>,
    created_thread: std::thread::ThreadId,
    event_loop: std::cell::Cell<*mut FfiNativeEventLoopHandle>,
    // False when the window was created on a caller's shared loop, which the caller destroys.
    owns_event_loop: bool,
    window: std::cell::Cell<*mut FfiNativeWindowHandle>,
    run_active: std::cell::Cell<bool>,
}

// The legacy single-call GL handle owns the explicit SDL loop/window pair while the existing GL
// object registry retains only renderer objects and context state for compatibility.
#[repr(C, align(256))]
struct FfiSdlGlCompatOwner {
    magic: std::cell::Cell<u64>,
    created_thread: std::thread::ThreadId,
    event_loop: std::cell::Cell<*mut FfiNativeEventLoopHandle>,
    // False when the window was created on a caller's shared loop, which the caller destroys.
    owns_event_loop: bool,
    window: std::cell::Cell<*mut FfiNativeWindowHandle>,
    run_active: std::cell::Cell<bool>,
}

fn ffi_sdl_wgpu_compat_pointer(token: usize) -> Option<*mut FfiSdlWgpuCompatOwner> {
    let pointer =
        ffi_resolve_direct_handle::<FfiSdlWgpuCompatOwner>(token, FFI_SDL_WGPU_LEGACY_TOKEN_TAG)?;
    let owner = unsafe { pointer.as_ref() }?;
    if owner.magic.get() != FFI_SDL_WGPU_LEGACY_MAGIC
        || owner.created_thread != std::thread::current().id()
    {
        return None;
    }
    return Some(pointer);
}

fn ffi_find_sdl_wgpu_compat(token: usize) -> Option<&'static FfiSdlWgpuCompatOwner> {
    let owner =
        ffi_sdl_wgpu_compat_pointer(token).and_then(|pointer| unsafe { pointer.as_ref() })?;
    if owner.event_loop.get().is_null() || owner.window.get().is_null() {
        return None;
    }
    return Some(owner);
}

fn ffi_sdl_gl_compat_pointer(token: usize) -> Option<*mut FfiSdlGlCompatOwner> {
    let pointer =
        ffi_resolve_direct_handle::<FfiSdlGlCompatOwner>(token, FFI_SDL_GL_LEGACY_TOKEN_TAG)?;
    let owner = unsafe { pointer.as_ref() }?;
    if owner.magic.get() != FFI_SDL_GL_LEGACY_MAGIC
        || owner.created_thread != std::thread::current().id()
    {
        return None;
    }
    return Some(pointer);
}

fn ffi_find_sdl_gl_compat(token: usize) -> Option<&'static FfiSdlGlCompatOwner> {
    let owner = ffi_sdl_gl_compat_pointer(token).and_then(|pointer| unsafe { pointer.as_ref() })?;
    if owner.event_loop.get().is_null() || owner.window.get().is_null() {
        return None;
    }
    return Some(owner);
}

fn ffi_with_sdl_native_window_host<R>(
    window: *const FfiNativeWindowHandle,
    call: impl FnOnce(&flight_host_sdl::SdlHost) -> R,
) -> Option<R> {
    let pointer = ffi_native_window_pointer(window)?;
    let window = unsafe { pointer.as_ref() }?;
    let host = native_loop::borrow_sdl_native_window(&window.window)?;
    return Some(call(&host));
}

// The SDL host behind a native window, mutably borrowed for one call that replaces host-owned
// native state. None while another call holds the host.
fn ffi_with_sdl_native_window_host_mut<R>(
    window: *const FfiNativeWindowHandle,
    call: impl FnOnce(&mut flight_host_sdl::SdlHost) -> R,
) -> Option<R> {
    let pointer = ffi_native_window_pointer(window)?;
    let window = unsafe { pointer.as_ref() }?;
    let mut host = native_loop::borrow_sdl_native_window_mut(&window.window)?;
    return Some(call(&mut host));
}

fn ffi_with_sdl_wgpu_compat_host<R>(
    owner: &FfiSdlWgpuCompatOwner,
    call: impl FnOnce(&flight_host_sdl::SdlHost) -> Option<R>,
) -> Option<R> {
    return ffi_with_sdl_native_window_host(owner.window.get(), call).flatten();
}

fn ffi_with_sdl_gl_compat_host<R>(
    token: usize,
    call: impl FnOnce(&flight_host_sdl::SdlHost) -> R,
) -> Option<R> {
    let owner = ffi_find_sdl_gl_compat(token)?;
    return ffi_with_sdl_native_window_host(owner.window.get(), call);
}

fn ffi_is_sdl_host_run_active(token: usize) -> bool {
    if let Some(owner) = ffi_find_sdl_wgpu_compat(token) {
        return owner.run_active.get();
    }
    if let Some(owner) = ffi_find_sdl_gl_compat(token) {
        return owner.run_active.get();
    }
    return false;
}

fn ffi_get_sdl_window_carrier<T: 'static>(host: *const FfiSdlGlHostHandle) -> *const T {
    if let Some(owner) = ffi_find_sdl_wgpu_compat(host.addr()) {
        return ffi_get_native_window_carrier(owner.window.get());
    }
    if let Some(owner) = ffi_find_sdl_gl_compat(host.addr()) {
        return ffi_get_native_window_carrier(owner.window.get());
    }
    return std::ptr::null();
}

// The host's window targets are shared Refs, handed to C as fresh owned clones rather than tokens:
// a target is an argument the SDK compares by identity, not a carrier it reads.
fn ffi_clone_sdl_window_target<T: 'static>(
    host: *const FfiSdlGlHostHandle,
) -> *mut std::ffi::c_void {
    if let Some(owner) = ffi_find_sdl_wgpu_compat(host.addr()) {
        let handle = ffi_get_native_window_carrier::<flight_sdk::Ref<T>>(owner.window.get());
        return ffi_resolve_native_window_carrier(handle).map_or(std::ptr::null_mut(), |target| {
            Box::into_raw(Box::new(target)).cast()
        });
    }
    if let Some(owner) = ffi_find_sdl_gl_compat(host.addr()) {
        let handle = ffi_get_native_window_carrier::<flight_sdk::Ref<T>>(owner.window.get());
        return ffi_resolve_native_window_carrier(handle).map_or(std::ptr::null_mut(), |target| {
            Box::into_raw(Box::new(target)).cast()
        });
    }
    return std::ptr::null_mut();
}

fn ffi_resolve_sdl_window_carrier<T: Clone + 'static>(handle: *const T) -> Option<T> {
    if let Some(value) = ffi_resolve_native_window_carrier(handle) {
        return Some(value);
    }
    return None;
}

// Rumble consumers accept revoked loans. Keep the capability on its window and look up
// only a weak reference so a stale token never dereferences a freed window or carrier.
struct FfiSdlWindowRumble {
    token: usize,
    capability: flight_sdk::HostInputGamepadRumbleCapability,
}

std::thread_local! {
    static FFI_SDL_RUMBLE_LOANS: std::cell::RefCell<std::collections::BTreeMap<usize, std::rc::Weak<FfiSdlWindowRumble>>> =
        const { std::cell::RefCell::new(std::collections::BTreeMap::new()) };
}

impl Drop for FfiSdlWindowRumble {
    fn drop(&mut self) {
        let _ = FFI_SDL_RUMBLE_LOANS.try_with(|loans| {
            loans.borrow_mut().remove(&self.token);
        });
    }
}

fn ffi_resolve_sdl_window_rumble(
    handle: *const flight_sdk::HostInputGamepadRumbleCapability,
) -> Option<flight_sdk::HostInputGamepadRumbleCapability> {
    let token = handle.addr();
    if !ffi_is_registry_token(token, FFI_SDL_RUMBLE_TOKEN_TAG) {
        return None;
    }
    let loan = FFI_SDL_RUMBLE_LOANS.try_with(|loans| loans.borrow().get(&token)?.upgrade()).ok()??;
    return Some(loan.capability.clone());
}

// Creates the SDL GL or WGPU host behind flight_create_sdl_host. With no shared loop it owns a
// private loop holding only its window; with one, its window joins that caller-owned loop.
unsafe fn ffi_create_sdl_host_with(
    shared_loop: Option<*mut FfiNativeEventLoopHandle>,
    options: *const flight_host_sdl::SdlHostOptions,
) -> *mut FfiSdlGlHostHandle {
    let options = match unsafe { options.as_ref() } {
        Some(options) => options.clone(),
        None => flight_host_sdl::create_default_sdl_host_options(),
    };
    if options.render_backend != flight_host_sdl::SdlHostRenderBackend::Gl {
        let opened = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            ffi_create_sdl_non_gl_window(shared_loop, &options)
        }));
        return match opened {
            Ok(Ok(token)) => std::ptr::without_provenance_mut(token),
            Ok(Err(message)) => {
                ffi_record_sdl_gl_failure(message);
                std::ptr::null_mut()
            }
            Err(_) => {
                ffi_record_sdl_gl_failure("the SDL host panicked during creation".to_string());
                std::ptr::null_mut()
            }
        };
    }
    let token = match ffi_create_sdl_gl_window(shared_loop, &options) {
        Ok(token) => token,
        Err(message) => {
            ffi_record_sdl_gl_failure(message);
            return std::ptr::null_mut();
        }
    };
    let Some(window) = ffi_sdl_gl_compat_window(token) else {
        ffi_destroy_sdl_gl_window(token);
        return std::ptr::null_mut();
    };
    let created = std::panic::catch_unwind(std::panic::AssertUnwindSafe(
        || -> Result<FfiSdlGlHostEntry, String> {
            return ffi_with_sdl_gl_compat_host(
                token,
                |host| -> Result<FfiSdlGlHostEntry, String> {
                    let context = flight_host_sdl::create_sdl_host_gl_context(
                        host,
                        options.gl_context_options.as_ref(),
                    )?;
                    let context_state = std::rc::Rc::clone(flight_sdk::get_gl_context_owner_state(
                        flight_host_sdl::get_sdl_host_gl_context_owner(&context),
                    ));
                    return Ok(FfiSdlGlHostEntry {
                        context_state,
                        origin: FfiGlContextOrigin::Sdl { context, window },
                        objects: Vec::new(),
                    });
                },
            )
            .ok_or_else(|| "the SDL native GL window is unavailable".to_string())?;
        },
    ));
    let entry = match created {
        Ok(Ok(entry)) => entry,
        Ok(Err(message)) => {
            ffi_destroy_sdl_gl_window(token);
            ffi_record_sdl_gl_failure(message);
            return std::ptr::null_mut();
        }
        Err(_) => {
            ffi_destroy_sdl_gl_window(token);
            ffi_record_sdl_gl_failure("the SDL host panicked during creation".to_string());
            return std::ptr::null_mut();
        }
    };
    let mut pending = Some(entry);
    let inserted = ffi_with_sdl_gl_registry(|registry| {
        registry.hosts.insert(
            token,
            pending.take().expect("the SDL GL entry is inserted once"),
        );
        return true;
    }) == Some(true);
    if !inserted {
        if let Some(entry) = pending {
            let _ = ffi_destroy_sdl_gl_host_entry(entry, Vec::new());
        }
        ffi_destroy_sdl_gl_window(token);
        return std::ptr::null_mut();
    }
    return std::ptr::without_provenance_mut(token);
}

fn ffi_create_sdl_non_gl_window(
    shared_loop: Option<*mut FfiNativeEventLoopHandle>,
    options: &flight_host_sdl::SdlHostOptions,
) -> Result<usize, String> {
    let owns_event_loop = shared_loop.is_none();
    let event_loop =
        shared_loop.unwrap_or_else(|| return unsafe { flight_create_sdl_native_event_loop() });
    if event_loop.is_null() {
        return Err("could not create the SDL native event loop".to_string());
    }
    // A non-GL host needs only the native loop and window, with no GL context owner.
    let window = match ffi_create_sdl_native_window_from_options(event_loop, options) {
        Ok(window) => window,
        Err(failure) => {
            if owns_event_loop {
                let _ = unsafe { flight_destroy_native_event_loop(event_loop) };
            }
            return Err(failure.diagnostic);
        }
    };
    let pointer = Box::into_raw(Box::new(FfiSdlWgpuCompatOwner {
        magic: std::cell::Cell::new(FFI_SDL_WGPU_LEGACY_MAGIC),
        created_thread: std::thread::current().id(),
        event_loop: std::cell::Cell::new(event_loop),
        owns_event_loop,
        window: std::cell::Cell::new(window),
        run_active: std::cell::Cell::new(false),
    }));
    let Some(token) = ffi_tag_direct_handle(pointer, FFI_SDL_WGPU_LEGACY_TOKEN_TAG) else {
        let _ = unsafe { flight_destroy_native_window(window) };
        if owns_event_loop {
            let _ = unsafe { flight_destroy_native_event_loop(event_loop) };
        }
        unsafe { drop(Box::from_raw(pointer)) };
        return Err("the SDL compatibility owner alignment could not be tagged".to_string());
    };
    return Ok(token);
}

fn ffi_create_sdl_gl_window(
    shared_loop: Option<*mut FfiNativeEventLoopHandle>,
    options: &flight_host_sdl::SdlHostOptions,
) -> Result<usize, String> {
    let owns_event_loop = shared_loop.is_none();
    let event_loop =
        shared_loop.unwrap_or_else(|| return unsafe { flight_create_sdl_native_event_loop() });
    if event_loop.is_null() {
        return Err("could not create the SDL native event loop".to_string());
    }
    let mut error = std::ptr::null_mut();
    let window = unsafe { flight_create_sdl_native_gl_window(event_loop, options, &mut error) };
    if window.is_null() {
        let message = if error.is_null() {
            "could not create the SDL native GL window".to_string()
        } else {
            unsafe { std::ffi::CString::from_raw(error) }
                .into_string()
                .unwrap_or_else(|error| error.into_cstring().to_string_lossy().into_owned())
        };
        if owns_event_loop {
            let _ = unsafe { flight_destroy_native_event_loop(event_loop) };
        }
        return Err(message);
    }
    let pointer = Box::into_raw(Box::new(FfiSdlGlCompatOwner {
        magic: std::cell::Cell::new(FFI_SDL_GL_LEGACY_MAGIC),
        created_thread: std::thread::current().id(),
        event_loop: std::cell::Cell::new(event_loop),
        owns_event_loop,
        window: std::cell::Cell::new(window),
        run_active: std::cell::Cell::new(false),
    }));
    let Some(token) = ffi_tag_direct_handle(pointer, FFI_SDL_GL_LEGACY_TOKEN_TAG) else {
        let _ = unsafe { flight_destroy_native_window(window) };
        if owns_event_loop {
            let _ = unsafe { flight_destroy_native_event_loop(event_loop) };
        }
        unsafe { drop(Box::from_raw(pointer)) };
        return Err("the SDL GL compatibility owner alignment could not be tagged".to_string());
    };
    return Ok(token);
}

fn ffi_sdl_gl_compat_window(token: usize) -> Option<*mut FfiNativeWindowHandle> {
    return ffi_find_sdl_gl_compat(token).map(|owner| owner.window.get());
}

fn ffi_is_sdl_gl_compat_dispatch_active(token: usize) -> bool {
    let Some(owner) = ffi_find_sdl_gl_compat(token) else {
        return false;
    };
    return ffi_native_event_loop_pointer(owner.event_loop.get())
        .and_then(|pointer| unsafe { pointer.as_ref() })
        .is_some_and(|event_loop| native_loop::is_native_event_loop_dispatching(&event_loop.event_loop));
}

fn ffi_destroy_sdl_gl_window(token: usize) {
    let Some(pointer) = ffi_sdl_gl_compat_pointer(token) else {
        return;
    };
    let Some(owner) = (unsafe { pointer.as_ref() }) else {
        return;
    };
    if owner.run_active.get() || ffi_is_sdl_gl_compat_dispatch_active(token) {
        ffi_record_sdl_gl_failure(
            "return from the SDL GL pump or run callback before destroying the host".to_string(),
        );
        return;
    }
    let window = owner.window.get();
    if !window.is_null() {
        let destroyed = unsafe { flight_destroy_native_window(window) };
        if !destroyed {
            ffi_record_sdl_gl_failure("SDL refused the native GL window teardown".to_string());
        }
        owner.window.set(std::ptr::null_mut());
    }
    let event_loop = owner.event_loop.get();
    if owner.owns_event_loop
        && !event_loop.is_null()
        && !unsafe { flight_destroy_native_event_loop(event_loop) }
    {
        ffi_record_sdl_gl_failure(
            "destroy the SDL native GL window before its event loop".to_string(),
        );
        return;
    }
    owner.event_loop.set(std::ptr::null_mut());
    owner.magic.set(0);
    unsafe { drop(Box::from_raw(pointer)) };
}

fn ffi_destroy_sdl_wgpu_window(token: usize) {
    let Some(pointer) = ffi_sdl_wgpu_compat_pointer(token) else {
        return;
    };
    let Some(owner) = (unsafe { pointer.as_ref() }) else {
        return;
    };
    if owner.run_active.get() {
        ffi_record_sdl_gl_failure(
            "return from the SDL run callback before destroying the host".to_string(),
        );
        return;
    }
    let window = owner.window.get();
    if !window.is_null() && !unsafe { flight_destroy_native_window(window) } {
        ffi_record_sdl_gl_failure(
            "finish the SDL WGPU frame or return from the pump before destroying the host"
                .to_string(),
        );
        return;
    }
    owner.window.set(std::ptr::null_mut());
    let event_loop = owner.event_loop.get();
    if owner.owns_event_loop
        && !event_loop.is_null()
        && !unsafe { flight_destroy_native_event_loop(event_loop) }
    {
        ffi_record_sdl_gl_failure(
            "destroy the SDL native window before its event loop".to_string(),
        );
        return;
    }
    owner.event_loop.set(std::ptr::null_mut());
    owner.magic.set(0);
    unsafe { drop(Box::from_raw(pointer)) };
}

fn ffi_populate_sdl_native_window(pointer: *mut FfiNativeWindowOwner) -> Option<()> {
    let owner = unsafe { pointer.as_ref() }?;
    let host = native_loop::borrow_sdl_native_window(&owner.window)?;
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
        flight_host_sdl::get_sdl_host_app_path_capability(&host).clone(),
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
    if let Some(token) = ffi_mint_registry_token(FFI_SDL_RUMBLE_TOKEN_TAG) {
        let loan = std::rc::Rc::new(FfiSdlWindowRumble {
            token,
            capability: flight_host_sdl::get_sdl_host_gamepad_rumble_capability(&host).clone(),
        });
        FFI_SDL_RUMBLE_LOANS.with(|loans| {
            loans.borrow_mut().insert(token, std::rc::Rc::downgrade(&loan));
        });
        ffi_native_window_lend(pointer, loan)?;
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
    if let Some(capability) =
        flight_host_sdl::get_sdl_host_window_size_constraints_capability(&host)
    {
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
pub unsafe extern "C" fn flight_create_sdl_native_event_loop() -> *mut FfiNativeEventLoopHandle {
    return ffi_create_native_event_loop(FfiNativeBackendKind::Sdl);
}

// Creates one window on the loop owner's shared SDL event loop, claiming SDL for the owner on its
// first window. Every later window shares that loop's context and event pump.
fn ffi_create_sdl_event_loop_host(
    event_loop: *mut FfiNativeEventLoopHandle,
    options: &flight_host_sdl::SdlHostOptions,
) -> Result<native_loop::NativeWindow, FfiWindowFailure> {
    let owner = ffi_native_event_loop_pointer(event_loop)
        .and_then(|pointer| unsafe { pointer.as_ref() })
        .ok_or_else(|| FfiWindowFailure::local("event-loop", "the SDL native event loop is invalid, busy or wrong-thread"))?;
    return native_loop::create_sdl_native_window_detailed(&owner.event_loop, options);
}

fn ffi_create_sdl_native_window_from_options(
    event_loop: *mut FfiNativeEventLoopHandle,
    options: &flight_host_sdl::SdlHostOptions,
) -> Result<*mut FfiNativeWindowHandle, FfiWindowFailure> {
    if !ffi_native_event_loop_accepts(event_loop, FfiNativeBackendKind::Sdl) {
        return Err(FfiWindowFailure::local("event-loop", "the SDL native event loop is invalid, busy or wrong-thread"));
    }
    if !options.width.is_finite()
        || !options.height.is_finite()
        || options.width <= 0.0
        || options.height <= 0.0
    {
        return Err(FfiWindowFailure::local("options", "SDL native-window dimensions must be finite and positive"));
    }
    let host = ffi_create_sdl_event_loop_host(event_loop, options)?;
    let pointer = ffi_create_native_window(host)
    .ok_or_else(|| FfiWindowFailure::local("event-loop", "the SDL native event loop is invalid, busy or wrong-thread"))?;
    if ffi_populate_sdl_native_window(pointer).is_none() {
        let handle = ffi_native_window_handle(pointer).unwrap_or(std::ptr::null_mut());
        let _ = unsafe { flight_destroy_native_window(handle) };
        return Err(FfiWindowFailure::local("carriers", "could not expose the SDL native window carriers"));
    }
    return ffi_native_window_handle(pointer)
        .ok_or_else(|| FfiWindowFailure::local("carriers", "the SDL native window alignment could not be tagged"));
}

#[doc = "flight-ffi section|FLIGHT_HOST_SDL"]
#[doc = "flight-ffi contract|Creates one SDL GL window as a direct child of an SDL native event loop from borrowed GL host options. NULL options select an 800x600 visible GL window. WGPU options are refused. The loop and window remain creator-thread confined; Flight starts no thread and presentation remains explicit through the lent GL capability and surface. On failure returns NULL and writes an owned diagnostic through optional out_error; release it with flight_free_string."]
#[doc = "flight-ffi ownership|owned-return|flight_free_native_window|FfiNativeWindowHandle"]
#[doc = "flight-ffi nullable|options,out_error"]
#[doc = "flight-ffi lowering|releases|out_error|flight_free_string"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_create_sdl_native_gl_window(
    event_loop: *mut FfiNativeEventLoopHandle,
    options: *const flight_host_sdl::SdlHostOptions,
    out_error: *mut *mut std::ffi::c_char,
) -> *mut FfiNativeWindowHandle {
    let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let options = unsafe { options.as_ref() }.cloned().unwrap_or_else(|| {
            flight_host_sdl::create_default_sdl_host_options()
        });
        if options.render_backend != flight_host_sdl::SdlHostRenderBackend::Gl {
            return Err(FfiWindowFailure::local("options", "SDL native GL window creation requires GL host options"));
        }
        return ffi_create_sdl_native_window_from_options(event_loop, &options);
    }));
    unsafe { ffi_finish_window_creation(event_loop, out_error, result, "SDL native GL window creation panicked") }
}

#[doc = "flight-ffi section|FLIGHT_HOST_SDL"]
#[doc = "flight-ffi contract|Creates one SDL WGPU window as a direct child of an SDL native event loop. Title is borrowed UTF-8; NULL or invalid UTF-8 selects an empty title. Dimensions are finite positive logical pixels. The loop and window remain creator-thread confined. Flight owns the SDL window and WGPU presentation state, starts no thread and presents only through the existing Flight surface/render-target APIs. On failure returns NULL and writes an owned diagnostic through optional out_error; release it with flight_free_string."]
#[doc = "flight-ffi ownership|owned-return|flight_free_native_window|FfiNativeWindowHandle"]
#[doc = "flight-ffi nullable|title,out_error"]
#[doc = "flight-ffi lowering|releases|out_error|flight_free_string"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_create_sdl_native_wgpu_window(
    event_loop: *mut FfiNativeEventLoopHandle,
    title: *const std::ffi::c_char,
    width: f64,
    height: f64,
    visible: bool,
    out_error: *mut *mut std::ffi::c_char,
) -> *mut FfiNativeWindowHandle {
    unsafe { flight_create_sdl_native_wgpu_window_with_transparency(event_loop, title, width, height, visible, false, out_error) }
}

#[doc = "flight-ffi section|FLIGHT_HOST_SDL"]
#[doc = "flight-ffi contract|The transparent flag requests per-pixel alpha. Creates one SDL WGPU window as a direct child of an SDL native event loop. Title is borrowed UTF-8; NULL or invalid UTF-8 selects an empty title. Dimensions are finite positive logical pixels. The loop and window remain creator-thread confined. Flight owns the SDL window and WGPU presentation state, starts no thread and presents only through the existing Flight surface/render-target APIs. On failure returns NULL and writes an owned diagnostic through optional out_error; release it with flight_free_string."]
#[doc = "flight-ffi ownership|owned-return|flight_free_native_window|FfiNativeWindowHandle"]
#[doc = "flight-ffi nullable|title,out_error"]
#[doc = "flight-ffi lowering|releases|out_error|flight_free_string"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_create_sdl_native_wgpu_window_with_transparency(
    event_loop: *mut FfiNativeEventLoopHandle,
    title: *const std::ffi::c_char,
    width: f64,
    height: f64,
    visible: bool,
    transparent: bool,
    out_error: *mut *mut std::ffi::c_char,
) -> *mut FfiNativeWindowHandle {
    let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let title = unsafe { ffi_c_str(title) }.unwrap_or("");
        let mut options = flight_host_sdl::create_sdl_host_options(
            title,
            width,
            height,
            visible,
            flight_host_sdl::SdlHostRenderBackend::Wgpu,
        );
        options.transparent = transparent;
        return ffi_create_sdl_native_window_from_options(event_loop, &options);
    }));
    unsafe { ffi_finish_window_creation(event_loop, out_error, result, "SDL native window creation panicked") }
}

#[doc = "flight-ffi section|FLIGHT_HOST_SDL"]
#[doc = "flight-ffi contract|Returns owned options selecting the WGPU backend for an SDL window of the given logical size. Title is borrowed UTF-8. NULL or invalid UTF-8 selects an empty title."]
#[doc = "flight-ffi ownership|owned-return|flight_free_sdl_host_options|flight_host_sdl::SdlHostOptions"]
#[doc = "flight-ffi nullable|title"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_create_sdl_host_wgpu_options(
    title: *const std::ffi::c_char,
    width: f64,
    height: f64,
    visible: bool,
) -> *mut flight_host_sdl::SdlHostOptions {
    let title = unsafe { ffi_c_str(title) }.unwrap_or("");
    return Box::into_raw(Box::new(flight_host_sdl::create_sdl_host_options(
        title,
        width,
        height,
        visible,
        flight_host_sdl::SdlHostRenderBackend::Wgpu,
    )));
}

#[doc = "flight-ffi section|FLIGHT_HOST_SDL"]
#[doc = "flight-ffi contract|Lends one canonical WGPU render target for the SDL window. Returns NULL for GL, a stale or foreign-thread host, or failed creation. End every open frame before destroying the host."]
#[doc = "flight-ffi ownership|borrowed|the SDL window host remains live"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_create_sdl_host_render_target(
    host: *const FfiSdlGlHostHandle,
) -> *const flight_sdk::WgpuRenderTarget {
    let Some(owner) = ffi_find_sdl_wgpu_compat(host.addr()) else {
        return std::ptr::null();
    };
    return unsafe { flight_create_native_window_render_target(owner.window.get()) };
}

#[doc = "flight-ffi section|FLIGHT_HOST_SDL"]
#[doc = "flight-ffi contract|Lends the HostAppLoopCapability from the SDL window host on its creator thread. Returns NULL for an unavailable capability or a refused host."]
#[doc = "flight-ffi ownership|borrowed|the SDL window host remains live"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_get_sdl_host_app_loop_capability(
    host: *const FfiSdlGlHostHandle,
) -> *const flight_sdk::HostAppLoopCapability {
    return ffi_get_sdl_window_carrier(host);
}

#[doc = "flight-ffi section|FLIGHT_HOST_SDL"]
#[doc = "flight-ffi contract|Lends the HostAppLocaleCapability snapshot from the SDL window host on its creator thread. Returns NULL for a refused host."]
#[doc = "flight-ffi ownership|borrowed|the SDL window host remains live"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_get_sdl_host_app_locale_capability(
    host: *const FfiSdlGlHostHandle,
) -> *const flight_sdk::HostAppLocaleCapability {
    return ffi_get_sdl_window_carrier(host);
}

#[doc = "flight-ffi section|FLIGHT_HOST_SDL"]
#[doc = "flight-ffi contract|Returns an owned UTF-8 preferred locale by zero-based preference order. Stop at NULL, also returned for an invalid, stale or wrong-thread host."]
#[doc = "flight-ffi ownership|owned-return|flight_free_string|std::ffi::c_char"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_get_sdl_host_preferred_locale(
    host: *const FfiSdlGlHostHandle,
    index: u32,
) -> *mut std::ffi::c_char {
    let capability = unsafe { flight_get_sdl_host_app_locale_capability(host) };
    return ffi_preferred_locale(capability, index);
}

fn ffi_sdl_pointer_window(host: *const FfiSdlGlHostHandle) -> *mut FfiNativeWindowHandle {
    return ffi_find_sdl_wgpu_compat(host.addr()).map(|entry| entry.window.get())
        .or_else(|| ffi_sdl_gl_compat_window(host.addr())).unwrap_or(std::ptr::null_mut());
}

#[doc = "flight-ffi section|FLIGHT_HOST_SDL"]
#[doc = "flight-ffi contract|Requests pointer lock (true) or release (false) for the host window and returns true when the request is accepted; poll then collects its outcome. On the host's creator thread the change is applied in the call, so the outcome is ready to poll at once; from another thread it settles on a later pump. Returns false and requests nothing for an invalid, stale or wrong-thread host, or while an earlier outcome is still unread."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_request_sdl_host_pointer_lock(
    host: *const FfiSdlGlHostHandle,
    enabled: bool,
) -> bool {
    return unsafe { flight_request_native_window_pointer_lock(ffi_sdl_pointer_window(host), enabled) };
}

#[doc = "flight-ffi section|FLIGHT_HOST_SDL"]
#[doc = "flight-ffi contract|Polls without blocking and consumes a completed outcome once: 0 success, 1 unavailable, 2 denied, 3 failed, 4 target missing. Returns -1 while the request is still pending (only for a request made off the creator thread and not yet pumped), and -2 for an invalid host or when no request is outstanding."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_poll_sdl_host_pointer_lock(
    host: *const FfiSdlGlHostHandle,
) -> i32 {
    return unsafe { flight_poll_native_window_pointer_lock(ffi_sdl_pointer_window(host)) };
}

#[doc = "flight-ffi section|FLIGHT_HOST_SDL"]
#[doc = "flight-ffi contract|True from an accepted lock or release request until poll collects its outcome, including an outcome that settled in the request call. Never polls or consumes the outcome. False for an invalid or wrong-thread host, and when no request is outstanding."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_is_sdl_host_pointer_lock_pending(
    host: *const FfiSdlGlHostHandle,
) -> bool {
    unsafe { flight_is_native_window_pointer_lock_pending(ffi_sdl_pointer_window(host)) }
}

#[doc = "flight-ffi section|FLIGHT_HOST_SDL"]
#[doc = "flight-ffi contract|Lends the HostAppPathCapability snapshot from the SDL window host on its creator thread. Returns NULL for a refused host."]
#[doc = "flight-ffi ownership|borrowed|the SDL window host remains live"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_get_sdl_host_app_path_capability(
    host: *const FfiSdlGlHostHandle,
) -> *const flight_sdk::HostAppPathCapability {
    return ffi_get_sdl_window_carrier(host);
}

#[doc = "flight-ffi section|FLIGHT_HOST_SDL"]
#[doc = "flight-ffi contract|Lends the SDL window host's HostPowerCapabilities on its creator thread. A refused host returns NULL."]
#[doc = "flight-ffi ownership|borrowed|the SDL window host remains live"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_get_sdl_host_power_capabilities(
    host: *const FfiSdlGlHostHandle,
) -> *const flight_sdk::HostPowerCapabilities {
    return ffi_get_sdl_window_carrier(host);
}

#[doc = "flight-ffi section|FLIGHT_HOST_SDL"]
#[doc = "flight-ffi contract|Lends the SDL window host's HostPowerKeepAwakeCapability on its creator thread. Returns NULL when the video driver has no display inhibition or the host is refused."]
#[doc = "flight-ffi ownership|borrowed|the SDL window host remains live"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_get_sdl_host_power_keep_awake_capability(
    host: *const FfiSdlGlHostHandle,
) -> *const flight_sdk::HostPowerKeepAwakeCapability {
    return ffi_get_sdl_window_carrier(host);
}

#[doc = "flight-ffi section|FLIGHT_HOST_SDL"]
#[doc = "flight-ffi contract|Changes display sleep inhibition through the borrowed SDL keep-awake capability on the window's creator thread. True means the requested state took effect or was already set. Returns false for an invalid, stale or wrong-thread capability, or if the native change failed."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_set_sdl_host_display_keep_awake(
    capability: *const flight_sdk::HostPowerKeepAwakeCapability,
    enabled: bool,
) -> bool {
    let Some(capability) = ffi_resolve_sdl_window_carrier(capability) else {
        return false;
    };
    return crate::async_callback::set_ffi_native_display_keep_awake(&capability, enabled);
}

#[doc = "flight-ffi section|FLIGHT_HOST_SDL"]
#[doc = "flight-ffi contract|Queues the native window cursor from a borrowed UTF-8 CSS cursor name. NULL restores the platform default, `none` hides the cursor and an unknown name uses the default. The creator thread applies the cursor during flight_pump_sdl_host. Returns false for invalid UTF-8 or a stale, forged or foreign-thread host."]
#[doc = "flight-ffi nullable|cursor"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_set_sdl_host_cursor(
    host: *const FfiSdlGlHostHandle,
    cursor: *const std::ffi::c_char,
) -> bool {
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
        if ffi_find_sdl_gl_compat(host.addr()).is_some() {
            return ffi_with_sdl_gl_compat_host(host.addr(), |host| {
                flight_host_sdl::get_sdl_host_cursor_backend(host).set_cursor(cursor);
            });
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
pub unsafe extern "C" fn flight_get_sdl_host_canvas_capability(
    host: *const FfiSdlGlHostHandle,
) -> *const flight_sdk::HostCanvasCapability {
    return ffi_get_sdl_window_carrier(host);
}

#[doc = "flight-ffi section|FLIGHT_HOST_SDL"]
#[doc = "flight-ffi contract|Lends the HostInputDropFileCapability from the SDL window host on its creator thread. It accepts only the host input target returned by flight_get_sdl_host_pointer_lock_target. Returns NULL for a refused host."]
#[doc = "flight-ffi ownership|borrowed|the SDL window host remains live"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_get_sdl_host_input_drop_file_capability(
    host: *const FfiSdlGlHostHandle,
) -> *const flight_sdk::HostInputDropFileCapability {
    return ffi_get_sdl_window_carrier(host);
}

#[doc = "flight-ffi section|FLIGHT_HOST_SDL"]
#[doc = "flight-ffi contract|Lends the HostInputFocusCapability from the SDL window host on its creator thread. It accepts only the host input target returned by flight_get_sdl_host_pointer_lock_target. Returns NULL for a refused host."]
#[doc = "flight-ffi ownership|borrowed|the SDL window host remains live"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_get_sdl_host_input_focus_capability(
    host: *const FfiSdlGlHostHandle,
) -> *const flight_sdk::HostInputFocusCapability {
    return ffi_get_sdl_window_carrier(host);
}

#[doc = "flight-ffi section|FLIGHT_HOST_SDL"]
#[doc = "flight-ffi contract|Lends gamepad rumble on the SDL window creator thread. Play and reset queue commands for the next pump and refuse disconnected slots or expired loans. Returns NULL for an unavailable capability or refused host."]
#[doc = "flight-ffi ownership|borrowed|the SDL window host remains live"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_get_sdl_host_gamepad_rumble_capability(
    host: *const FfiSdlGlHostHandle,
) -> *const flight_sdk::HostInputGamepadRumbleCapability {
    let carrier = ffi_get_sdl_window_carrier::<std::rc::Rc<FfiSdlWindowRumble>>(host);
    return ffi_resolve_native_window_carrier(carrier)
        .map_or(std::ptr::null(), |loan| std::ptr::without_provenance(loan.token));
}

#[doc = "flight-ffi section|FLIGHT_HOST_SDL"]
#[doc = "flight-ffi contract|Lends the HostInputIngressCapability from the SDL window host on its creator thread. Returns NULL for an unavailable capability or a refused host."]
#[doc = "flight-ffi ownership|borrowed|the SDL window host remains live"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_get_sdl_host_input_ingress_capability(
    host: *const FfiSdlGlHostHandle,
) -> *const flight_sdk::HostInputIngressCapability {
    return ffi_get_sdl_window_carrier(host);
}

#[doc = "flight-ffi section|FLIGHT_HOST_SDL"]
#[doc = "flight-ffi contract|Lends the HostElementFullscreenCapability from the SDL window host on its creator thread. It accepts only the target from flight_get_sdl_host_fullscreen_target; any other target settles false. A request settles once flight_pump_sdl_host applies it, true when the window reached the requested state. Returns NULL for a refused host."]
#[doc = "flight-ffi ownership|borrowed|the SDL window host remains live"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_get_sdl_host_element_fullscreen_capability(
    host: *const FfiSdlGlHostHandle,
) -> *const flight_sdk::HostElementFullscreenCapability {
    return ffi_get_sdl_window_carrier(host);
}

#[doc = "flight-ffi section|FLIGHT_HOST_SDL"]
#[doc = "flight-ffi contract|Returns a fresh owned share of the FullscreenTargetHandle naming the SDL host window, the one target its element fullscreen capability accepts. Returns NULL for a refused host."]
#[doc = "flight-ffi ownership|owned-return|flight_free_fullscreen_target_handle_ref|flight_sdk::Ref<flight_sdk::FullscreenTargetHandle>"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_get_sdl_host_fullscreen_target(
    host: *const FfiSdlGlHostHandle,
) -> *mut std::ffi::c_void {
    return ffi_clone_sdl_window_target::<flight_sdk::FullscreenTargetHandle>(host);
}

#[doc = "flight-ffi section|FLIGHT_HOST_SDL"]
#[doc = "flight-ffi contract|Lends the HostInputPointerLockCapability from the SDL window host on its creator thread, backed by SDL relative mouse mode on the host window. It accepts only the target from flight_get_sdl_host_pointer_lock_target; any other target reports target-not-found. A request or exit settles once flight_pump_sdl_host applies it. Returns NULL for a refused host."]
#[doc = "flight-ffi ownership|borrowed|the SDL window host remains live"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_get_sdl_host_input_pointer_lock_capability(
    host: *const FfiSdlGlHostHandle,
) -> *const flight_sdk::HostInputPointerLockCapability {
    return ffi_get_sdl_window_carrier(host);
}

#[doc = "flight-ffi section|FLIGHT_HOST_SDL"]
#[doc = "flight-ffi contract|Returns a fresh owned share of the InputTargetHandle naming the SDL host window, the one target its pointer-lock capability accepts. Returns NULL for a refused host."]
#[doc = "flight-ffi ownership|owned-return|flight_free_input_target_handle_ref|flight_sdk::Ref<flight_sdk::InputTargetHandle>"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_get_sdl_host_pointer_lock_target(
    host: *const FfiSdlGlHostHandle,
) -> *mut std::ffi::c_void {
    return ffi_clone_sdl_window_target::<flight_sdk::InputTargetHandle>(host);
}

#[doc = "flight-ffi section|FLIGHT_HOST_SDL"]
#[doc = "flight-ffi contract|Returns a fresh owned share of the WindowResizeTargetHandle naming the SDL host window's content box, for flight_attach_window_resize with the host's geometry capability. Returns NULL for a refused host."]
#[doc = "flight-ffi ownership|owned-return|flight_free_window_resize_target_handle_ref|flight_sdk::Ref<flight_sdk::WindowResizeTargetHandle>"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_get_sdl_host_window_resize_target(
    host: *const FfiSdlGlHostHandle,
) -> *mut std::ffi::c_void {
    return ffi_clone_sdl_window_target::<flight_sdk::WindowResizeTargetHandle>(host);
}

#[doc = "flight-ffi section|FLIGHT_HOST_SDL"]
#[doc = "flight-ffi contract|Lends the SDL window host's own NativeWindowHandle on its creator thread, as an opaque identity for flight_get_native_window_descriptor or flight_attach_window with the host's attach capability. It names the window; it is not a platform window pointer. Returns NULL for a refused host."]
#[doc = "flight-ffi ownership|borrowed|the SDL window host remains live"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_get_sdl_host_native_window(
    host: *const FfiSdlGlHostHandle,
) -> *const flight_sdk::NativeWindowHandle {
    return ffi_get_sdl_window_carrier(host);
}

#[doc = "flight-ffi section|FLIGHT_HOST_SDL"]
#[doc = "flight-ffi contract|Lends the InputIngressSource from the SDL window host on its creator thread. Returns NULL for an unavailable capability or a refused host."]
#[doc = "flight-ffi ownership|borrowed|the SDL window host remains live"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_get_sdl_host_input_source(
    host: *const FfiSdlGlHostHandle,
) -> *const flight_sdk::InputIngressSource {
    return ffi_get_sdl_window_carrier(host);
}

#[doc = "flight-ffi section|FLIGHT_HOST_SDL"]
#[doc = "flight-ffi contract|Lends the HostInputCursorPositionCapability from the SDL window host on its creator thread. It accepts only the InputIngressSource returned by flight_get_sdl_host_input_source; finite window-relative logical coordinates are queued until flight_pump_sdl_host applies them. Returns NULL for a refused host."]
#[doc = "flight-ffi ownership|borrowed|the SDL window host remains live"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_get_sdl_host_input_cursor_position_capability(
    host: *const FfiSdlGlHostHandle,
) -> *const flight_sdk::HostInputCursorPositionCapability {
    return ffi_get_sdl_window_carrier(host);
}

#[doc = "flight-ffi section|FLIGHT_HOST_SDL"]
#[doc = "flight-ffi contract|Lends the HostInputTextInputCapability from the SDL window host on its creator thread. It accepts only the InputIngressSource returned by flight_get_sdl_host_input_source; valid candidate rectangles are queued until flight_pump_sdl_host applies them. Returns NULL for a refused host."]
#[doc = "flight-ffi ownership|borrowed|the SDL window host remains live"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_get_sdl_host_input_text_input_capability(
    host: *const FfiSdlGlHostHandle,
) -> *const flight_sdk::HostInputTextInputCapability {
    return ffi_get_sdl_window_carrier(host);
}

#[doc = "flight-ffi section|FLIGHT_HOST_SDL"]
#[doc = "flight-ffi contract|Lends the HostLifecycleCapability from the SDL window host on its creator thread. Returns NULL for an unavailable capability or a refused host."]
#[doc = "flight-ffi ownership|borrowed|the SDL window host remains live"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_get_sdl_host_lifecycle_capability(
    host: *const FfiSdlGlHostHandle,
) -> *const flight_sdk::HostLifecycleCapability {
    return ffi_get_sdl_window_carrier(host);
}

#[doc = "flight-ffi section|FLIGHT_HOST_SDL"]
#[doc = "flight-ffi contract|Lends the HostShellExternalCapability backed by SDL's native system URL handler. Pass it to flight_open_shell_external_url with an explicit scheme policy. Returns NULL for a refused host."]
#[doc = "flight-ffi ownership|borrowed|the SDL window host remains live"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_get_sdl_host_shell_external_capability(
    host: *const FfiSdlGlHostHandle,
) -> *const flight_sdk::HostShellExternalCapability {
    return ffi_get_sdl_window_carrier(host);
}

#[doc = "flight-ffi section|FLIGHT_HOST_SDL"]
#[doc = "flight-ffi contract|Lends the HostGlCapability from the SDL window host on its creator thread. Returns NULL for a WGPU, stale or foreign-thread host."]
#[doc = "flight-ffi ownership|borrowed|the SDL window host remains live"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_get_sdl_host_gl_capability(
    host: *const FfiSdlGlHostHandle,
) -> *const flight_sdk::HostGlCapability {
    return ffi_get_sdl_window_carrier(host);
}

#[doc = "flight-ffi section|FLIGHT_HOST_SDL"]
#[doc = "flight-ffi contract|Lends the HostWgpuCapability from the SDL window host on its creator thread. Returns NULL for an unavailable capability or a refused host."]
#[doc = "flight-ffi ownership|borrowed|the SDL window host remains live"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_get_sdl_host_wgpu_capability(
    host: *const FfiSdlGlHostHandle,
) -> *const flight_sdk::HostWgpuCapability {
    return ffi_get_sdl_window_carrier(host);
}

#[doc = "flight-ffi section|FLIGHT_HOST_SDL"]
#[doc = "flight-ffi contract|Lends the WgpuDevice from the SDL window host on its creator thread. Returns NULL for an unavailable capability or a refused host."]
#[doc = "flight-ffi ownership|borrowed|the SDL window host remains live"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_get_sdl_host_wgpu_device(
    host: *const FfiSdlGlHostHandle,
) -> *const flight_sdk::WgpuDevice {
    return ffi_get_sdl_window_carrier(host);
}

#[doc = "flight-ffi section|FLIGHT_HOST_SDL"]
#[doc = "flight-ffi contract|Lends the SurfaceRef from the SDL window host on its creator thread. Returns NULL for an unavailable capability or a refused host."]
#[doc = "flight-ffi ownership|borrowed|the SDL window host remains live"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_create_sdl_host_surface(
    host: *const FfiSdlGlHostHandle,
) -> *const flight_sdk::SurfaceRef {
    return ffi_get_sdl_window_carrier(host);
}

fn ffi_pump_sdl_window_once(
    handle: *const FfiSdlGlHostHandle,
    timeout_ms: u32,
) -> Option<Result<flight_host_sdl::SdlPumpStatus, flight_host_sdl::SdlHostFailure>> {
    let pumped = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let (event_loop, window, owns_event_loop) =
            if let Some(owner) = ffi_find_sdl_wgpu_compat(handle.addr()) {
                (owner.event_loop.get(), owner.window.get(), owner.owns_event_loop)
            } else if let Some(owner) = ffi_find_sdl_gl_compat(handle.addr()) {
                (owner.event_loop.get(), owner.window.get(), owner.owns_event_loop)
            } else {
                ffi_record_sdl_gl_failure(
                    "the SDL host was refused: NULL, destroyed, foreign or used off its creator thread"
                        .to_string(),
                );
                return None;
            };
        if !owns_event_loop {
            return ffi_pump_shared_sdl_window(window, timeout_ms);
        }
        let mut exit_code = 0;
        return match unsafe { flight_pump_native_event_loop_timeout(event_loop, timeout_ms, &mut exit_code) } {
            0 => Some(Ok(flight_host_sdl::SdlPumpStatus::Continue)),
            1 => Some(Ok(flight_host_sdl::SdlPumpStatus::Exit(exit_code))),
            _ => {
                ffi_record_sdl_gl_failure(ffi_get_native_event_loop_pump_failure(event_loop));
                None
            }
        };
    }));
    return pumped.unwrap_or_else(|_| {
        ffi_record_sdl_gl_failure("a Rust panic inside the SDL pump was contained".to_string());
        return None;
    });
}

// A host on a caller's shared loop pumps only its own window, so its siblings keep their events
// and its exit ends only itself.
fn ffi_pump_shared_sdl_window(
    window: *mut FfiNativeWindowHandle,
    timeout_ms: u32,
) -> Option<Result<flight_host_sdl::SdlPumpStatus, flight_host_sdl::SdlHostFailure>> {
    return match ffi_pump_one_native_window(window, timeout_ms) {
        Some((0, _)) => Some(Ok(flight_host_sdl::SdlPumpStatus::Continue)),
        Some((1, code)) => Some(Ok(flight_host_sdl::SdlPumpStatus::Exit(code))),
        _ => {
            ffi_record_sdl_gl_failure(ffi_get_native_window_pump_failure(window));
            None
        }
    };
}

// Keeps the run active between pumps, when foreign callbacks can access lent records and draw.
enum FfiSdlRunClaim {
    Wgpu(*mut FfiSdlWgpuCompatOwner),
    Gl(*mut FfiSdlGlCompatOwner),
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
    if let Some(pointer) = ffi_sdl_gl_compat_pointer(token) {
        let owner = unsafe { pointer.as_ref() }?;
        if owner.window.get().is_null()
            || owner.event_loop.get().is_null()
            || owner.run_active.replace(true)
        {
            return None;
        }
        return Some(FfiSdlRunClaim::Gl(pointer));
    }
    return None;
}

impl Drop for FfiSdlRunClaim {
    fn drop(&mut self) {
        match self {
            Self::Wgpu(pointer) => {
                if let Some(owner) = unsafe { pointer.as_ref() } {
                    owner.run_active.set(false);
                }
            }
            Self::Gl(pointer) => {
                if let Some(owner) = unsafe { pointer.as_ref() } {
                    owner.run_active.set(false);
                }
            }
        }
    }
}

#[doc = "flight-ffi section|FLIGHT_HOST_SDL"]
#[doc = "flight-ffi contract|Pumps the SDL window on its creator thread and invokes frame with elapsed milliseconds until it returns false or SDL exits. The callback may draw or query capabilities, but cannot recursively pump, run or destroy the host. Returns false for NULL, refused or busy hosts, NULL callbacks, and SDL failures."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_run_sdl_host(
    host: *mut FfiSdlGlHostHandle,
    frame: Option<extern "C" fn(*mut std::ffi::c_void, f64) -> bool>,
    frame_ctx: *mut std::ffi::c_void,
) -> bool {
    let Some(frame) = frame else { return false };
    return std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let Some(claim) = ffi_claim_sdl_run(host.addr()) else {
            return false;
        };
        let (window, owns_event_loop) = match &claim {
            FfiSdlRunClaim::Wgpu(pointer) => {
                let owner = unsafe { &**pointer };
                (owner.window.get(), owner.owns_event_loop)
            }
            FfiSdlRunClaim::Gl(pointer) => {
                let owner = unsafe { &**pointer };
                (owner.window.get(), owner.owns_event_loop)
            }
        };
        let Some(owner) = ffi_native_window_pointer(window)
            .and_then(|pointer| unsafe { pointer.as_ref() }) else {
            return false;
        };
        if let Err(failure) = native_loop::run_sdl_native_window(
            &owner.window, owns_event_loop, |time| frame(frame_ctx, time),
        ) {
            ffi_record_sdl_gl_failure(flight_host_sdl::explain_sdl_host_failure(&failure));
            return false;
        }
        return true;
    })).unwrap_or(false);
}

#[doc = "flight-ffi section|FLIGHT_HOST_SDL"]
#[doc = "flight-ffi contract|Lends the HostWindowAppearanceCapability from the SDL window host on its creator thread. Returns NULL for an unavailable capability or a refused host."]
#[doc = "flight-ffi ownership|borrowed|the SDL window host remains live"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_get_sdl_host_window_appearance_capability(
    host: *const FfiSdlGlHostHandle,
) -> *const flight_sdk::HostWindowAppearanceCapability {
    return ffi_get_sdl_window_carrier(host);
}

#[doc = "flight-ffi section|FLIGHT_HOST_SDL"]
#[doc = "flight-ffi contract|Lends the HostWindowAttachCapability from the SDL window host on its creator thread. It attaches an app window only to this host's own window, the NativeWindowHandle from flight_get_sdl_host_native_window; any other handle returns false. One app window holds the attachment at a time. Closing it through the window lifecycle capability detaches it: a host-owned window stays open, a Flight-owned window closes. Adopting a native window created outside this host is not supported. Returns NULL for a refused host."]
#[doc = "flight-ffi ownership|borrowed|the SDL window host remains live"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_get_sdl_host_window_attach_capability(
    host: *const FfiSdlGlHostHandle,
) -> *const flight_sdk::HostWindowAttachCapability {
    return ffi_get_sdl_window_carrier(host);
}

#[doc = "flight-ffi section|FLIGHT_HOST_SDL"]
#[doc = "flight-ffi contract|Lends the HostWindowAttentionCapability from the SDL window host on its creator thread. It flashes the native window until focused, briefly flashes its frame, or cancels an outstanding request on the next pump. Returns NULL for a refused host."]
#[doc = "flight-ffi ownership|borrowed|the SDL window host remains live"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_get_sdl_host_window_attention_capability(
    host: *const FfiSdlGlHostHandle,
) -> *const flight_sdk::HostWindowAttentionCapability {
    return ffi_get_sdl_window_carrier(host);
}

#[doc = "flight-ffi section|FLIGHT_HOST_SDL"]
#[doc = "flight-ffi contract|Lends the HostWindowFocusCapability from the SDL window host on its creator thread. Returns NULL for an unavailable capability or a refused host."]
#[doc = "flight-ffi ownership|borrowed|the SDL window host remains live"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_get_sdl_host_window_focus_capability(
    host: *const FfiSdlGlHostHandle,
) -> *const flight_sdk::HostWindowFocusCapability {
    return ffi_get_sdl_window_carrier(host);
}

#[doc = "flight-ffi section|FLIGHT_HOST_SDL"]
#[doc = "flight-ffi contract|Lends the HostWindowFullscreenCapability from the SDL window host on its creator thread. Returns NULL for an unavailable capability or a refused host."]
#[doc = "flight-ffi ownership|borrowed|the SDL window host remains live"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_get_sdl_host_window_fullscreen_capability(
    host: *const FfiSdlGlHostHandle,
) -> *const flight_sdk::HostWindowFullscreenCapability {
    return ffi_get_sdl_window_carrier(host);
}

#[doc = "flight-ffi section|FLIGHT_HOST_SDL"]
#[doc = "flight-ffi contract|Lends the HostWindowGeometryCapability from the SDL window host on its creator thread. Returns NULL for an unavailable capability or a refused host."]
#[doc = "flight-ffi ownership|borrowed|the SDL window host remains live"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_get_sdl_host_window_geometry_capability(
    host: *const FfiSdlGlHostHandle,
) -> *const flight_sdk::HostWindowGeometryCapability {
    return ffi_get_sdl_window_carrier(host);
}

#[doc = "flight-ffi section|FLIGHT_HOST_SDL"]
#[doc = "flight-ffi contract|Lends the HostWindowLifecycleCapability from the SDL window host on its creator thread. Returns NULL for an unavailable capability or a refused host."]
#[doc = "flight-ffi ownership|borrowed|the SDL window host remains live"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_get_sdl_host_window_lifecycle_capability(
    host: *const FfiSdlGlHostHandle,
) -> *const flight_sdk::HostWindowLifecycleCapability {
    return ffi_get_sdl_window_carrier(host);
}

#[doc = "flight-ffi section|FLIGHT_HOST_SDL"]
#[doc = "flight-ffi contract|Lends the HostWindowSizeConstraintsCapability from the SDL window host on its creator thread. Returns NULL for an unavailable capability or a refused host."]
#[doc = "flight-ffi ownership|borrowed|the SDL window host remains live"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_get_sdl_host_window_size_constraints_capability(
    host: *const FfiSdlGlHostHandle,
) -> *const flight_sdk::HostWindowSizeConstraintsCapability {
    return ffi_get_sdl_window_carrier(host);
}

#[doc = "flight-ffi section|FLIGHT_HOST_SDL"]
#[doc = "flight-ffi contract|Lends the HostWindowStateCapability from the SDL window host on its creator thread. Returns NULL for an unavailable capability or a refused host."]
#[doc = "flight-ffi ownership|borrowed|the SDL window host remains live"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_get_sdl_host_window_state_capability(
    host: *const FfiSdlGlHostHandle,
) -> *const flight_sdk::HostWindowStateCapability {
    return ffi_get_sdl_window_carrier(host);
}

#[doc = "flight-ffi section|FLIGHT_HOST_SDL"]
#[doc = "flight-ffi contract|Lends the HostWindowVisibilityCapability from the SDL window host on its creator thread. Returns NULL for an unavailable capability or a refused host."]
#[doc = "flight-ffi ownership|borrowed|the SDL window host remains live"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_get_sdl_host_window_visibility_capability(
    host: *const FfiSdlGlHostHandle,
) -> *const flight_sdk::HostWindowVisibilityCapability {
    return ffi_get_sdl_window_carrier(host);
}

#[doc = "flight-ffi section|FLIGHT_HOST_SDL"]
#[doc = "flight-ffi contract|Lends the HostWindowZOrderCapability from the SDL window host on its creator thread. Returns NULL for an unavailable capability or a refused host."]
#[doc = "flight-ffi ownership|borrowed|the SDL window host remains live"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_get_sdl_host_window_z_order_capability(
    host: *const FfiSdlGlHostHandle,
) -> *const flight_sdk::HostWindowZOrderCapability {
    return ffi_get_sdl_window_carrier(host);
}

#[doc = "flight-ffi section|FLIGHT_HOST_SDL"]
#[doc = "flight-ffi contract|Lends the HostWindowCapabilities from the SDL window host on its creator thread. Returns NULL for an unavailable capability or a refused host."]
#[doc = "flight-ffi ownership|borrowed|the SDL window host remains live"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_get_sdl_host_window_capabilities(
    host: *const FfiSdlGlHostHandle,
) -> *const flight_sdk::HostWindowCapabilities {
    return ffi_get_sdl_window_carrier(host);
}

#[doc = "flight-ffi section|FLIGHT_HOST_SDL"]
#[doc = "flight-ffi contract|Lends the HostScreenDisplayModeCapability from the SDL window host on its creator thread. It enumerates the native exclusive-fullscreen modes for the requested ScreenInfo id. Returns NULL for an unavailable capability or a refused host."]
#[doc = "flight-ffi ownership|borrowed|the SDL window host remains live"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_get_sdl_host_screen_display_mode_capability(
    host: *const FfiSdlGlHostHandle,
) -> *const flight_sdk::HostScreenDisplayModeCapability {
    return ffi_get_sdl_window_carrier(host);
}

#[doc = "flight-ffi section|FLIGHT_HOST_SDL"]
#[doc = "flight-ffi contract|Lends the HostScreenQueryCapability from the SDL window host on its creator thread. Returns NULL for an unavailable capability or a refused host."]
#[doc = "flight-ffi ownership|borrowed|the SDL window host remains live"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_get_sdl_host_screen_query_capability(
    host: *const FfiSdlGlHostHandle,
) -> *const flight_sdk::HostScreenQueryCapability {
    return ffi_get_sdl_window_carrier(host);
}

#[doc = "flight-ffi section|FLIGHT_HOST_SDL"]
#[doc = "flight-ffi contract|Preferred locale in zero-based preference order. Stop at NULL. No event loop or window is required. Free the owned UTF-8 result with flight_free_string."]
#[doc = "flight-ffi ownership|owned-return|flight_free_string|std::ffi::c_char"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_get_sdl_preferred_locale(index: u32) -> *mut std::ffi::c_char {
    flight_host_sdl::get_sdl_preferred_locale(index)
        .map_or(std::ptr::null_mut(), |value| ffi_native_owned_string(&value))
}

#[doc = "flight-ffi section|FLIGHT_HOST_SDL"]
#[doc = "flight-ffi contract|Standard user folder, 0 home, 1 desktop, 2 documents, 3 downloads, 4 music, 5 pictures, 6 public share, 7 saved games, 8 screenshots, 9 templates, 10 videos. NULL for invalid or unavailable folders. No event loop or window is required. Free the owned UTF-8 result with flight_free_string."]
#[doc = "flight-ffi ownership|owned-return|flight_free_string|std::ffi::c_char"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_get_sdl_user_folder(kind: u32) -> *mut std::ffi::c_char {
    flight_host_sdl::get_sdl_user_folder(kind)
        .map_or(std::ptr::null_mut(), |value| ffi_native_owned_string(&value))
}

#[doc = "flight-ffi section|FLIGHT_HOST_SDL"]
#[doc = "flight-ffi contract|Requests per-pixel transparency for windows created with these borrowed SDL options. Returns false for NULL."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_set_sdl_host_options_transparent(options: *mut flight_host_sdl::SdlHostOptions, transparent: bool) -> bool {
    let Some(options) = (unsafe { options.as_mut() }) else { return false; };
    options.transparent = transparent;
    true
}

#[doc = "flight-ffi section|FLIGHT_HOST_SDL"]
#[doc = "flight-ffi contract|True for a live host configured for per-pixel transparency. False for opaque, unavailable or wrong-thread hosts."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_is_sdl_host_transparent(host: *const FfiSdlGlHostHandle) -> bool {
    unsafe { flight_is_native_window_transparent(ffi_sdl_pointer_window(host)) }
}

#[doc = "flight-ffi section|FLIGHT_HOST_SDL"]
#[doc = "flight-ffi contract|Select 0 GL, 1 WGPU or 2 none (caller presents). Unknown values leave the options unchanged."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_set_sdl_host_options_render_backend(
    options: *mut flight_host_sdl::SdlHostOptions,
    backend: u32,
) -> bool {
    let Some(options) = (unsafe { options.as_mut() }) else { return false; };
    use flight_host_sdl::SdlHostRenderBackend;
    options.render_backend = match backend {
        0 => SdlHostRenderBackend::Gl,
        1 => SdlHostRenderBackend::Wgpu,
        2 => SdlHostRenderBackend::None,
        _ => return false,
    };
    true
}

#[doc = "flight-ffi section|FLIGHT_HOST_SDL"]
#[doc = "flight-ffi contract|Creates a window on an existing SDL loop with borrowed host options, including backend 2 for caller presentation."]
#[doc = "flight-ffi ownership|owned-return|flight_free_native_window|FfiNativeWindowHandle"]
#[doc = "flight-ffi nullable|out_error"]
#[doc = "flight-ffi lowering|releases|out_error|flight_free_string"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_create_sdl_native_window_from_options(
    event_loop: *mut FfiNativeEventLoopHandle,
    options: *const flight_host_sdl::SdlHostOptions,
    out_error: *mut *mut std::ffi::c_char,
) -> *mut FfiNativeWindowHandle {
    let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let options = unsafe { options.as_ref() }.ok_or_else(|| FfiWindowFailure::local("options", "missing SDL options"))?;
        ffi_create_sdl_native_window_from_options(event_loop, options)
    }));
    unsafe { ffi_finish_window_creation(event_loop, out_error, result, "SDL window creation panicked") }
}

#[doc = "flight-ffi section|FLIGHT_HOST_SDL"]
#[doc = "flight-ffi contract|Name a live SDL GL host to share objects with at creation. NULL clears the request. A driver refusal or expired source creates an isolated context."]
#[doc = "flight-ffi nullable|source"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_set_sdl_host_options_gl_share_with(
    options: *mut flight_host_sdl::SdlHostOptions,
    source: *const FfiSdlGlHostHandle,
) -> bool {
    let Some(options) = (unsafe { options.as_mut() }) else { return false; };
    options.gl_share_with = if source.is_null() {
        None
    } else {
        let Some(source) = ffi_with_sdl_gl_compat_host(source.addr(), |host| host.gl_share_source()).flatten() else {
            return false;
        };
        Some(source)
    };
    true
}

#[doc = "flight-ffi section|FLIGHT_HOST_SDL"]
#[doc = "flight-ffi contract|Whether this SDL GL context verified object sharing with the source named in its creation options."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_sdl_host_shares_gl_objects(host: *const FfiSdlGlHostHandle) -> bool {
    ffi_with_sdl_gl_compat_host(host.addr(), |host| host.shares_gl_objects()).unwrap_or(false)
}
