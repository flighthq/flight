use std::ffi::CString;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};

use flight_host_sdl::*;
use flight_power::{
    HostPowerKeepAwakeCapability, PowerKeepAwakeAcquireReason, PowerKeepAwakeMode,
    PowerKeepAwakeReleaseReason, acquire_power_keep_awake, is_power_keep_awake_active,
    release_power_keep_awake,
};
use futures::executor::block_on;

// SDL sends will-enter-background and did-enter-background for handling as they are sent. The
// host's state reads background before the next pump; its listeners hear the change at the pump.
fn assert_background_reads_from_the_moment_it_is_sent(host: &mut SdlHost) {
    let lifecycle = get_sdl_host_lifecycle_capability(host).clone();
    let heard = Arc::new(AtomicUsize::new(0));
    let counter = heard.clone();
    let unsubscribe = (lifecycle.subscribe)(Arc::new(move || {
        counter.fetch_add(1, Ordering::SeqCst);
    }));
    assert_eq!(pump_sdl_host(host).unwrap(), SdlPumpStatus::Continue);
    assert_eq!(
        (lifecycle.get_state)(),
        flight_lifecycle::AppLifecycleState::Active
    );
    for kind in [
        sdl3::sys::events::SDL_EVENT_WILL_ENTER_BACKGROUND,
        sdl3::sys::events::SDL_EVENT_DID_ENTER_BACKGROUND,
    ] {
        push_lifecycle_event(kind);
        assert_eq!(
            (lifecycle.get_state)(),
            flight_lifecycle::AppLifecycleState::Background,
            "background reads as soon as {kind:?} is sent"
        );
        assert_eq!(pump_sdl_host(host).unwrap(), SdlPumpStatus::Continue);
        assert_eq!(heard.load(Ordering::SeqCst), 1);
    }
    push_lifecycle_event(sdl3::sys::events::SDL_EVENT_DID_ENTER_FOREGROUND);
    assert_eq!(pump_sdl_host(host).unwrap(), SdlPumpStatus::Continue);
    assert_eq!(
        (lifecycle.get_state)(),
        flight_lifecycle::AppLifecycleState::Active
    );
    assert_eq!(heard.load(Ordering::SeqCst), 2);
    unsubscribe();
}

// A device can leave before the pump reads its addition; SDL then queues the addition and the
// removal together. The pump passes over the addition rather than failing.
fn assert_stale_gamepad_addition_is_passed_over(host: &mut SdlHost) {
    for gamepad in [true, false] {
        assert_eq!(pump_sdl_host(host).unwrap(), SdlPumpStatus::Continue);
        let pad = attach_virtual_joystick(gamepad);
        // SAFETY: the id names the virtual joystick this test attached on the creator thread.
        assert!(unsafe { sdl3::sys::joystick::SDL_DetachVirtualJoystick(pad) });
        assert_eq!(
            pump_sdl_host(host).expect("a stale addition does not fail the pump"),
            SdlPumpStatus::Continue
        );
    }
}

fn assert_borrowed_lifetimes<'host>(host: &'host SdlHost) {
    let _: &'host flight_app::HostAppLocaleCapability = get_sdl_host_app_locale_capability(host);
    let _: &'host Arc<dyn flight_interaction::CursorBackend> = get_sdl_host_cursor_backend(host);
    let _: &'host flight_app::HostElementFullscreenCapability =
        get_sdl_host_element_fullscreen_capability(host);
    let _: &'host flight_entity::Ref<flight_app::FullscreenTargetHandle> =
        get_sdl_host_fullscreen_target(host);
    let _: Option<&'host flight_host::WgpuDevice> = get_sdl_host_wgpu_device(host);
    let _: Option<&'host flight_surface::HostCanvasCapability> =
        get_sdl_host_canvas_capability(host);
    let _: Option<&'host flight_screen::HostScreenQueryCapability> =
        get_sdl_host_screen_query_capability(host);
    let _: Option<&'host flight_screen::HostScreenDisplayModeCapability> =
        get_sdl_host_screen_display_mode_capability(host);
    let _: &'host flight_shell::HostShellExternalCapability =
        get_sdl_host_shell_external_capability(host);
    let _: &'host flight_input::HostInputGamepadRumbleCapability =
        get_sdl_host_gamepad_rumble_capability(host);
    let _: &'host flight_input::HostInputDropFileCapability =
        get_sdl_host_input_drop_file_capability(host);
    let _: &'host flight_input::HostInputFocusCapability =
        get_sdl_host_input_focus_capability(host);
    let _: &'host flight_input::HostInputCursorPositionCapability =
        get_sdl_host_input_cursor_position_capability(host);
    let _: &'host flight_input::HostInputTextInputCapability =
        get_sdl_host_input_text_input_capability(host);
    let _: Option<&'host flight_surface::HostSurfaceDisplayCapability> =
        get_sdl_host_surface_display_capability(host);
    let _: Option<&'host flight_surface::HostSurfaceResizeCapability> =
        get_sdl_host_surface_resize_capability(host);
    let _: Option<&'host flight_surface::HostWgpuCapability> = get_sdl_host_wgpu_capability(host);
    let _: Option<&'host flight_surface::HostGlCapability> = get_sdl_host_gl_capability(host);
    let _: Option<&'host flight_app::HostWindowAppearanceCapability> =
        get_sdl_host_window_appearance_capability(host);
    let _: Option<&'host flight_app::HostWindowAttentionCapability> =
        get_sdl_host_window_attention_capability(host);
    let _: Option<&'host flight_app::HostWindowFocusCapability> =
        get_sdl_host_window_focus_capability(host);
    let _: Option<&'host flight_app::HostWindowFullscreenCapability> =
        get_sdl_host_window_fullscreen_capability(host);
    let _: Option<&'host flight_app::HostWindowGeometryCapability> =
        get_sdl_host_window_geometry_capability(host);
    let _: Option<&'host flight_app::HostWindowLifecycleCapability> =
        get_sdl_host_window_lifecycle_capability(host);
    let _: Option<&'host flight_app::HostWindowSizeConstraintsCapability> =
        get_sdl_host_window_size_constraints_capability(host);
    let _: Option<&'host flight_app::HostWindowStateCapability> =
        get_sdl_host_window_state_capability(host);
    let _: Option<&'host flight_app::HostWindowVisibilityCapability> =
        get_sdl_host_window_visibility_capability(host);
    let _: Option<&'host flight_app::HostWindowZOrderCapability> =
        get_sdl_host_window_z_order_capability(host);
}

macro_rules! assert_leaf {
    ($actual:expr, $stored:expr, $provider:expr) => {{
        let actual = $actual.expect("the documented leaf is filled");
        let stored = $stored.as_ref().expect("the aggregate leaf is filled");
        assert!(std::ptr::eq(actual, stored));
        assert!(Arc::ptr_eq(&actual.provider, $provider));
    }};
}

fn assert_common_capabilities(host: &SdlHost) {
    assert_borrowed_lifetimes(host);
    let provider = &get_sdl_host_app_loop_capability(host).provider;
    assert_leaf!(
        get_sdl_host_canvas_capability(host),
        get_sdl_host_canvas_capabilities(host).context,
        provider
    );
    assert!(Arc::ptr_eq(
        provider,
        &get_sdl_host_native_window(host).provider
    ));
    assert!(Arc::ptr_eq(
        provider,
        &get_sdl_host_input_source(host).provider
    ));
    assert!(Arc::ptr_eq(
        provider,
        &get_sdl_host_input_ingress_capability(host).provider
    ));
    assert!(Arc::ptr_eq(
        provider,
        &get_sdl_host_input_drop_file_capability(host).provider
    ));
    assert!(Arc::ptr_eq(
        provider,
        &get_sdl_host_input_focus_capability(host).provider
    ));
    assert!(Arc::ptr_eq(
        provider,
        &get_sdl_host_input_cursor_position_capability(host).provider
    ));
    assert!(Arc::ptr_eq(
        provider,
        &get_sdl_host_input_text_input_capability(host).provider
    ));
    assert!(Arc::ptr_eq(
        provider,
        &get_sdl_host_gamepad_rumble_capability(host).provider
    ));
    assert!(!(get_sdl_host_gamepad_rumble_capability(host).reset)(-1));
    let cursor = get_sdl_host_cursor_backend(host);
    cursor.set_cursor(Some("pointer"));
    cursor.set_cursor(Some("none"));
    cursor.set_cursor(None);
    let cursor_position = get_sdl_host_input_cursor_position_capability(host);
    let source = get_sdl_host_input_source(host);
    assert!(flight_input::set_input_cursor_position(
        cursor_position,
        source,
        4.0,
        4.0
    ));
    assert!(!flight_input::set_input_cursor_position(
        cursor_position,
        source,
        f64::NAN,
        4.0
    ));
    assert!(!flight_input::set_input_cursor_position(
        cursor_position,
        source,
        f64::MAX,
        4.0
    ));
    let foreign_source = flight_host::InputIngressSource {
        provider: source.provider.clone(),
        handle: Arc::new(()),
    };
    assert!(!flight_input::set_input_cursor_position(
        cursor_position,
        &foreign_source,
        4.0,
        4.0
    ));
    let locale = get_sdl_host_app_locale_capability(host);
    assert!(Arc::ptr_eq(provider, &locale.provider));
    let mut preferred = Vec::new();
    flight_app::get_app_preferred_system_languages(&mut preferred, locale);
    assert_eq!(preferred, (locale.get_preferred_system_languages)());
    if let Some(first) = preferred.first() {
        assert_eq!(flight_app::get_app_locale(locale), *first);
        assert_eq!(flight_app::get_app_system_locale(locale), *first);
    }
    assert_eq!(
        (get_sdl_host_lifecycle_capability(host).get_state)(),
        flight_lifecycle::AppLifecycleState::Active
    );

    let screen = get_sdl_host_screen_capabilities(host);
    assert!(screen.change.is_none());
    assert!(screen.details.is_none());
    assert!(screen.permission_change.is_none());
    assert_leaf!(
        get_sdl_host_screen_display_mode_capability(host),
        screen.display_mode,
        provider
    );
    assert_leaf!(
        get_sdl_host_screen_query_capability(host),
        screen.query,
        provider
    );

    let surface = get_sdl_host_surface_capabilities(host);
    assert_leaf!(
        get_sdl_host_surface_display_capability(host),
        surface.display,
        provider
    );
    assert_leaf!(
        get_sdl_host_surface_resize_capability(host),
        surface.resize,
        provider
    );

    let window = get_sdl_host_window_capabilities(host);
    assert!(window.content_protection.is_none());
    assert!(window.hierarchy.is_none());
    assert!(window.progress.is_none());
    assert!(window.shadow.is_none());
    assert!(window.shell.is_none());
    assert_leaf!(
        get_sdl_host_window_appearance_capability(host),
        window.appearance,
        provider
    );
    assert!(
        window
            .appearance
            .as_ref()
            .unwrap()
            .set_icon_pixels
            .is_some()
    );
    assert_leaf!(
        get_sdl_host_window_attach_capability(host),
        window.attach,
        provider
    );
    assert_leaf!(
        get_sdl_host_window_attention_capability(host),
        window.attention,
        provider
    );
    assert_leaf!(
        get_sdl_host_window_focus_capability(host),
        window.focus,
        provider
    );
    assert_leaf!(
        get_sdl_host_window_fullscreen_capability(host),
        window.fullscreen,
        provider
    );
    assert!(
        window
            .fullscreen
            .as_ref()
            .unwrap()
            .set_exclusive_fullscreen
            .is_some()
    );
    assert_leaf!(
        get_sdl_host_window_geometry_capability(host),
        window.geometry,
        provider
    );
    assert_leaf!(
        get_sdl_host_window_lifecycle_capability(host),
        window.lifecycle,
        provider
    );
    assert_leaf!(
        get_sdl_host_window_size_constraints_capability(host),
        window.size_constraints,
        provider
    );
    assert_leaf!(
        get_sdl_host_window_state_capability(host),
        window.state,
        provider
    );
    assert!(window.state.as_ref().unwrap().subscribe_state.is_some());
    assert_leaf!(
        get_sdl_host_window_visibility_capability(host),
        window.visibility,
        provider
    );
    assert_leaf!(
        get_sdl_host_window_z_order_capability(host),
        window.z_order,
        provider
    );

    let canonical = create_sdl_host_surface(host);
    let same = create_sdl_host_surface(host);
    assert!(Arc::ptr_eq(&canonical, &same));
    let handle = {
        let surface = canonical.read().unwrap();
        flight_surface::get_surface_handle(&*surface).expect("canonical surface handle")
    };
    assert!(Arc::ptr_eq(provider, &handle.provider));
    assert!(Arc::ptr_eq(
        &handle.handle,
        &get_sdl_host_native_window(host).handle
    ));
}

// Pointer lock settles in the request on the creator thread: the future is ready before any pump,
// and SDL's relative mouse mode already reads as the outcome says.
fn assert_pointer_lock_settles_without_pump(host: &SdlHost) {
    use flight_input::{InputPointerLockExitReason, InputPointerLockRequestReason};
    use futures::FutureExt;
    let capability = get_sdl_host_input_pointer_lock_capability(host).clone();
    let relative = || unsafe {
        sdl3::sys::mouse::SDL_GetWindowRelativeMouseMode(sdl3::sys::video::SDL_GetWindowFromID(
            sdl3::sys::video::SDL_WindowID(only_sdl_window_id()),
        ))
    };
    let request = {
        let target = get_sdl_host_pointer_lock_target(host).read().unwrap();
        (capability.request)(&target)
    };
    let requested = request
        .now_or_never()
        .expect("pointer lock request settles before a pump")
        .reason;
    assert_eq!(requested, InputPointerLockRequestReason::Ok);
    assert!(relative());
    let exited = (capability.exit)()
        .now_or_never()
        .expect("pointer lock exit settles before a pump")
        .reason;
    assert_eq!(exited, InputPointerLockExitReason::Ok);
    assert!(!relative());
}

// From another thread the request is queued and settles on the next pump.
fn assert_pointer_lock_settles_on_pump_off_thread(host: &mut SdlHost) {
    use flight_input::InputPointerLockExitReason;
    use futures::FutureExt;
    let capability = get_sdl_host_input_pointer_lock_capability(host).clone();
    let pending = std::thread::spawn(move || {
        let mut exit = (capability.exit)();
        assert!((&mut exit).now_or_never().is_none());
        exit
    })
    .join()
    .unwrap();
    assert_eq!(pump_sdl_host(host).expect("pump"), SdlPumpStatus::Continue);
    assert_eq!(block_on(pending).reason, InputPointerLockExitReason::Ok);
}

// The host attaches an app window only to its own native window, one app window at a time, and
// a host-owned attachment survives the app window's close.
fn assert_window_attachment(host: &mut SdlHost) {
    use flight_app::WindowAttachmentOwnership::{Flight, Host};
    let attach = get_sdl_host_window_attach_capability(host)
        .expect("attach capability")
        .clone();
    let lifecycle = get_sdl_host_window_lifecycle_capability(host)
        .expect("window lifecycle capability")
        .clone();
    let own = get_sdl_host_native_window(host).clone();
    let other_provider = flight_host::NativeWindowHandle {
        provider: Arc::new(()),
        handle: own.handle.clone(),
    };
    let other_handle = flight_host::NativeWindowHandle {
        provider: own.provider.clone(),
        handle: Arc::new(()),
    };
    let win = flight_app::create_app_window();
    let rival = flight_app::create_app_window();
    assert!(!(attach.attach)(&win, &other_provider, Host));
    assert!(!(attach.attach)(&win, &other_handle, Host));
    assert!((attach.attach)(&win, &own, Host));
    assert!((attach.attach)(&win, &own, Host));
    assert!(!(attach.attach)(&win, &own, Flight));
    assert!(!(attach.attach)(&rival, &own, Host));
    (lifecycle.close)(&win);
    assert_eq!(pump_sdl_host(host).expect("pump"), SdlPumpStatus::Continue);
    assert!((attach.attach)(&rival, &own, Flight));
    drop(rival);
    assert!((attach.attach)(&win, &own, Host));
    (lifecycle.close)(&win);
    assert_eq!(pump_sdl_host(host).expect("pump"), SdlPumpStatus::Continue);

    // The host-minted targets name this window and are shared, not reminted, on every call.
    assert!(Arc::ptr_eq(
        get_sdl_host_fullscreen_target(host),
        get_sdl_host_fullscreen_target(host)
    ));
    assert!(Arc::ptr_eq(
        get_sdl_host_pointer_lock_target(host),
        get_sdl_host_pointer_lock_target(host)
    ));
    assert!(Arc::ptr_eq(
        get_sdl_host_window_resize_target(host),
        get_sdl_host_window_resize_target(host)
    ));
    assert!(Arc::ptr_eq(
        &get_sdl_host_element_fullscreen_capability(host).provider,
        &own.provider
    ));
    assert!(
        get_sdl_host_element_fullscreen_capability(host)
            .subscribe
            .is_some()
    );
    assert!(Arc::ptr_eq(
        &get_sdl_host_input_pointer_lock_capability(host).provider,
        &own.provider
    ));
}

// Attaches an SDL virtual joystick: gamepad-typed takes SDL's standard mapping, otherwise raw.
fn attach_virtual_joystick(gamepad: bool) -> sdl3::sys::joystick::SDL_JoystickID {
    use sdl3::sys::gamepad::{SDL_GAMEPAD_AXIS_COUNT, SDL_GAMEPAD_BUTTON_COUNT};
    use sdl3::sys::joystick::*;
    // SAFETY: the live host keeps SDL's joystick subsystem initialized on this thread.
    unsafe {
        let mut descriptor = SDL_VirtualJoystickDesc::new();
        if gamepad {
            descriptor.r#type = SDL_JOYSTICK_TYPE_GAMEPAD.0 as u16;
            descriptor.naxes = SDL_GAMEPAD_AXIS_COUNT.0 as u16;
            descriptor.nbuttons = SDL_GAMEPAD_BUTTON_COUNT.0 as u16;
        } else {
            descriptor.r#type = SDL_JOYSTICK_TYPE_UNKNOWN.0 as u16;
            descriptor.naxes = 2;
            descriptor.nbuttons = 2;
        }
        descriptor.name = c"Flight SDL stale pad".as_ptr();
        let id = SDL_AttachVirtualJoystick(&descriptor);
        assert_ne!(id.0, 0, "attach virtual joystick");
        return id;
    }
}

fn display_available() -> bool {
    return std::env::var_os("DISPLAY").is_some() || std::env::var_os("WAYLAND_DISPLAY").is_some();
}

fn push_drop_file(window_id: u32, filename: &CString) {
    use sdl3::sys::events::{SDL_DropEvent, SDL_EVENT_DROP_FILE, SDL_Event};
    let mut event = SDL_Event {
        drop: SDL_DropEvent {
            r#type: SDL_EVENT_DROP_FILE,
            windowID: sdl3::sys::video::SDL_WindowID(window_id),
            data: filename.as_ptr(),
            ..Default::default()
        },
    };
    // SAFETY: SDL copies the event while `filename` remains live through the following pump.
    assert!(unsafe { sdl3::sys::events::SDL_PushEvent(&mut event) });
}

fn push_lifecycle_event(kind: sdl3::sys::events::SDL_EventType) {
    // SAFETY: the live SDL host owns this thread. Lifecycle events have no payload.
    unsafe {
        let mut event: sdl3::sys::events::SDL_Event = std::mem::zeroed();
        event.window.r#type = kind;
        assert!(sdl3::sys::events::SDL_PushEvent(&mut event));
    }
}

fn push_touch_down(window_id: u32, touch_id: u64, finger_id: u64) {
    use sdl3::sys::events::{SDL_EVENT_FINGER_DOWN, SDL_Event, SDL_TouchFingerEvent};
    let mut event = SDL_Event {
        tfinger: SDL_TouchFingerEvent {
            r#type: SDL_EVENT_FINGER_DOWN,
            timestamp: 6,
            touchID: sdl3::sys::touch::SDL_TouchID(touch_id),
            fingerID: sdl3::sys::touch::SDL_FingerID(finger_id),
            x: 0.25,
            y: 0.5,
            pressure: 0.75,
            windowID: sdl3::sys::video::SDL_WindowID(window_id),
            ..Default::default()
        },
    };
    // SAFETY: the fully initialized event contains only copied scalar touch data.
    assert!(unsafe { sdl3::sys::events::SDL_PushEvent(&mut event) });
}

fn verify_keep_awake(host: &SdlHost, initial: bool) -> HostPowerKeepAwakeCapability {
    let capability = get_sdl_host_power_capabilities(host)
        .keep_awake
        .as_ref()
        .expect("live SDL display supplies keep-awake");
    assert!(!is_power_keep_awake_active(capability));
    assert_eq!(
        block_on(acquire_power_keep_awake(
            capability,
            Some(PowerKeepAwakeMode::PreventAppSuspension),
        ))
        .reason,
        PowerKeepAwakeAcquireReason::Unavailable,
    );

    // SAFETY: this test owns the live SDL video host on the creator thread.
    assert_eq!(
        unsafe { sdl3::sys::video::SDL_ScreenSaverEnabled() },
        initial
    );
    for _ in 0..2 {
        assert_eq!(
            block_on(acquire_power_keep_awake(capability, None)).reason,
            PowerKeepAwakeAcquireReason::Ok,
        );
        // SAFETY: the SDL screen-saver state is queried on the video thread.
        assert!(!unsafe { sdl3::sys::video::SDL_ScreenSaverEnabled() });
    }
    assert!(is_power_keep_awake_active(capability));
    assert_eq!(
        block_on(release_power_keep_awake(capability)).reason,
        PowerKeepAwakeReleaseReason::Ok,
    );
    assert!(!is_power_keep_awake_active(capability));
    // SAFETY: the SDL screen-saver state is queried on the video thread.
    assert_eq!(
        unsafe { sdl3::sys::video::SDL_ScreenSaverEnabled() },
        initial
    );
    assert_eq!(
        block_on(acquire_power_keep_awake(capability, None)).reason,
        PowerKeepAwakeAcquireReason::Ok,
    );
    return capability.clone();
}

#[cfg(feature = "power")]
fn verify_keep_awake_shared_with_service(window: &HostPowerKeepAwakeCapability, initial: bool) {
    // A service host shares the window host's SDL video, and with it the one screen-saver switch.
    let root = std::env::current_dir()
        .unwrap()
        .join("review-output")
        .join(format!("flight-host-sdl-keep-awake-{}", std::process::id()));
    std::fs::create_dir_all(&root).unwrap();
    let service_host =
        create_sdl_service_host(&create_sdl_service_host_options(root.clone(), "keep-awake"))
            .expect("create a service host beside the window host");
    let service = get_sdl_service_power_keep_awake_capability(&service_host)
        .expect("the shared SDL video supplies keep-awake")
        .clone();
    assert!(is_power_keep_awake_active(window));
    assert_eq!(
        block_on(acquire_power_keep_awake(&service, None)).reason,
        PowerKeepAwakeAcquireReason::Ok,
    );
    assert_eq!(
        block_on(release_power_keep_awake(window)).reason,
        PowerKeepAwakeReleaseReason::Ok,
    );
    // SAFETY: the SDL screen-saver state is queried on the video thread.
    assert!(!unsafe { sdl3::sys::video::SDL_ScreenSaverEnabled() });
    assert_eq!(
        block_on(acquire_power_keep_awake(window, None)).reason,
        PowerKeepAwakeAcquireReason::Ok,
    );
    destroy_sdl_service_host(service_host).expect("destroy the service host");
    assert!(!is_power_keep_awake_active(&service));
    // SAFETY: as above.
    assert!(!unsafe { sdl3::sys::video::SDL_ScreenSaverEnabled() });
    assert_eq!(
        block_on(release_power_keep_awake(window)).reason,
        PowerKeepAwakeReleaseReason::Ok,
    );
    // SAFETY: as above.
    assert_eq!(
        unsafe { sdl3::sys::video::SDL_ScreenSaverEnabled() },
        initial
    );
    assert_eq!(
        block_on(acquire_power_keep_awake(window, None)).reason,
        PowerKeepAwakeAcquireReason::Ok,
    );
    std::fs::remove_dir_all(root).unwrap();
}

fn only_sdl_window_id() -> u32 {
    let mut count = 0;
    // SAFETY: SDL owns the live host window; SDL_GetWindows returns an SDL-allocated pointer array.
    let windows = unsafe { sdl3::sys::video::SDL_GetWindows(&mut count) };
    assert_eq!(count, 1);
    assert!(!windows.is_null());
    // SAFETY: `count == 1`, so the first returned pointer is initialized and remains SDL-owned.
    let id = unsafe { sdl3::sys::video::SDL_GetWindowID(*windows) }.0;
    // SAFETY: SDL_GetWindows documents this pointer array must be released with SDL_free.
    unsafe { sdl3::sys::stdinc::SDL_free(windows.cast()) };
    return id;
}

fn sdl_text_input_area() -> (i32, i32, i32, i32, i32) {
    let mut count = 0;
    // SAFETY: the test owns the one live SDL host window on its creator thread.
    let windows = unsafe { sdl3::sys::video::SDL_GetWindows(&mut count) };
    assert_eq!(count, 1);
    assert!(!windows.is_null());
    let mut rectangle = sdl3::sys::rect::SDL_Rect::default();
    let mut cursor = 0;
    // SAFETY: `count == 1`; the window remains live and the output pointers are valid.
    assert!(unsafe {
        sdl3::sys::keyboard::SDL_GetTextInputArea(*windows, &mut rectangle, &mut cursor)
    });
    // SAFETY: SDL_GetWindows documents this pointer array must be released with SDL_free.
    unsafe { sdl3::sys::stdinc::SDL_free(windows.cast()) };
    return (rectangle.x, rectangle.y, rectangle.w, rectangle.h, cursor);
}

fn pointer_mask_sink(
    masks: &Arc<Mutex<Vec<u32>>>,
    enters: &Arc<Mutex<Vec<(i32, i32, f64)>>>,
    leaves: &Arc<Mutex<Vec<(i32, i32, f64)>>>,
) -> flight_input::InputIngressSink {
    let down = masks.clone();
    let enter = enters.clone();
    let leave = leaves.clone();
    let up = masks.clone();
    return flight_input::InputIngressSink {
        gamepad_axis_move: Arc::new(|_| {}),
        gamepad_button_down: Arc::new(|_| {}),
        gamepad_button_up: Arc::new(|_| {}),
        gamepad_connect: Arc::new(|_| {}),
        gamepad_disconnect: Arc::new(|_| {}),
        is_enabled: Arc::new(|| true),
        key_down: Arc::new(|_| {}),
        key_up: Arc::new(|_| {}),
        pointer_cancel: Arc::new(|_| {}),
        pointer_down: Arc::new(move |data| down.lock().unwrap().push(data.buttons)),
        pointer_enter: Arc::new(move |data| {
            enter
                .lock()
                .unwrap()
                .push((data.device_id, data.pointer_id, data.time_stamp));
        }),
        pointer_leave: Arc::new(move |data| {
            leave
                .lock()
                .unwrap()
                .push((data.device_id, data.pointer_id, data.time_stamp));
        }),
        pointer_move: Arc::new(|_| {}),
        pointer_move_relative: Arc::new(|_| {}),
        pointer_up: Arc::new(move |data| up.lock().unwrap().push(data.buttons)),
        text_edit: Arc::new(|_| {}),
        text_input: Arc::new(|_| {}),
        wheel: Arc::new(|_| {}),
    };
}

fn touch_identity_sink(observed: &Arc<Mutex<Vec<(i32, i32)>>>) -> flight_input::InputIngressSink {
    let observed = observed.clone();
    return flight_input::InputIngressSink {
        gamepad_axis_move: Arc::new(|_| {}),
        gamepad_button_down: Arc::new(|_| {}),
        gamepad_button_up: Arc::new(|_| {}),
        gamepad_connect: Arc::new(|_| {}),
        gamepad_disconnect: Arc::new(|_| {}),
        is_enabled: Arc::new(|| true),
        key_down: Arc::new(|_| {}),
        key_up: Arc::new(|_| {}),
        pointer_cancel: Arc::new(|_| {}),
        pointer_down: Arc::new(move |data| {
            observed
                .lock()
                .unwrap()
                .push((data.device_id, data.pointer_id));
        }),
        pointer_enter: Arc::new(|_| {}),
        pointer_leave: Arc::new(|_| {}),
        pointer_move: Arc::new(|_| {}),
        pointer_move_relative: Arc::new(|_| {}),
        pointer_up: Arc::new(|_| {}),
        text_edit: Arc::new(|_| {}),
        text_input: Arc::new(|_| {}),
        wheel: Arc::new(|_| {}),
    };
}

fn assert_fullscreen_reports(host: &mut SdlHost, events: &sdl3::EventSubsystem) {
    let reports = Arc::new(Mutex::new(Vec::new()));
    let received = reports.clone();
    let release = (get_sdl_host_element_fullscreen_capability(host)
        .subscribe
        .as_ref()
        .expect("fullscreen reports"))(Arc::new(move |fullscreen| {
        received.lock().unwrap().push(fullscreen);
    }));
    let window_id = only_sdl_window_id();
    for (timestamp, win_event) in [
        (5, sdl3::event::WindowEvent::EnterFullscreen),
        (6, sdl3::event::WindowEvent::LeaveFullscreen),
    ] {
        events
            .push_event(sdl3::event::Event::Window {
                timestamp,
                window_id,
                win_event,
            })
            .expect("push fullscreen transition event");
    }
    assert_eq!(
        pump_sdl_host(host).expect("pump fullscreen transitions"),
        SdlPumpStatus::Continue
    );
    assert_eq!(*reports.lock().unwrap(), [true, false]);
    release();
}

fn main() {
    assert!(
        include_str!("../examples/pump_wgpu.rs")
            .contains("render_wgpu_scene2d(&mut pass, &mut proxies, &root, None);")
    );
    let options = create_sdl_host_options(
        "Flight SDL API test",
        160.0,
        120.0,
        false,
        SdlHostRenderBackend::Wgpu,
    );
    assert_eq!(
        options,
        SdlHostOptions {
            title: "Flight SDL API test".to_string(),
            width: 160.0,
            height: 120.0,
            visible: false,
            frame: true,
            transparent: false,
            render_backend: SdlHostRenderBackend::Wgpu,
            gl_share_with: None,
            gl_context_options: None,
            gamepad_mappings: Vec::new(),
        }
    );
    assert_eq!(
        explain_sdl_pump_status(SdlPumpStatus::Exit(4)),
        "the SDL host event loop exited"
    );
    assert!(
        explain_sdl_host_failure(&SdlHostFailure {
            kind: SdlHostFailureKind::Window,
            message: "fixture".to_string(),
        })
        .contains("SDL native window creation")
    );

    if !display_available() {
        eprintln!("SKIP SDL host API: no DISPLAY or WAYLAND_DISPLAY");
        return;
    }

    // SAFETY: SDL accepts this static hint name before video initialization.
    let initial = unsafe {
        sdl3::sys::hints::SDL_GetHintBoolean(
            sdl3::sys::hints::SDL_HINT_VIDEO_ALLOW_SCREENSAVER,
            true,
        )
    };
    let mut host = create_sdl_host(&options).expect("create wgpu host");
    let second = match create_sdl_host(&options) {
        Ok(_) => panic!("second live host must be rejected"),
        Err(failure) => failure,
    };
    assert_eq!(second.kind, SdlHostFailureKind::Sdl);
    assert!(second.message.contains("already live"));
    assert_common_capabilities(&host);
    let text_input = get_sdl_host_input_text_input_capability(&host).clone();
    let input_source = get_sdl_host_input_source(&host).clone();
    let foreign_source = flight_host::InputIngressSource {
        provider: input_source.provider.clone(),
        handle: Arc::new(()),
    };
    let input_area = flight_input::InputTextCandidateRectangle {
        height: 18.0,
        width: 64.0,
        x: 12.0,
        y: 34.0,
    };
    assert!(!flight_input::set_input_text_candidate_rectangle(
        &text_input,
        &foreign_source,
        &input_area
    ));
    assert!(!flight_input::set_input_text_candidate_rectangle(
        &text_input,
        &input_source,
        &flight_input::InputTextCandidateRectangle {
            width: f32::NAN,
            ..input_area
        }
    ));
    assert!(flight_input::set_input_text_candidate_rectangle(
        &text_input,
        &input_source,
        &input_area
    ));
    assert_eq!(
        pump_sdl_host(&mut host).expect("apply SDL text-input area"),
        SdlPumpStatus::Continue
    );
    assert_eq!(sdl_text_input_area(), (12, 34, 64, 18, 0));
    let attention = get_sdl_host_window_attention_capability(&host)
        .expect("window attention capability")
        .clone();
    let app_window = flight_app::create_app_window();
    {
        let mut window = app_window.write().unwrap();
        window.title = "Flight SDL API test".to_string();
        window.x = 40.0;
        window.y = 30.0;
        window.width = 160.0;
        window.height = 120.0;
    }
    let lifecycle = get_sdl_host_window_lifecycle_capability(&host)
        .expect("window lifecycle capability")
        .clone();
    assert!((lifecycle.open)(
        &app_window,
        &flight_app::WindowOptions {
            x: Some(40.0),
            y: Some(30.0),
            ..flight_app::WindowOptions::default()
        }
    ));
    assert_eq!(
        pump_sdl_host(&mut host).expect("apply SDL window-open position"),
        SdlPumpStatus::Continue
    );
    if std::env::var_os("WAYLAND_DISPLAY").is_none() {
        let mut bounds = flight_app::contract::create_window_bounds();
        let geometry =
            get_sdl_host_window_geometry_capability(&host).expect("window geometry capability");
        (geometry.get_bounds)(&mut bounds, &app_window);
        assert_eq!((bounds.x, bounds.y), (40.0, 30.0));
    }
    let appearance = get_sdl_host_window_appearance_capability(&host)
        .expect("window appearance capability")
        .clone();
    flight_app::set_window_opacity(&appearance, &app_window, 0.5);
    assert_eq!(pump_sdl_host(&mut host).unwrap(), SdlPumpStatus::Continue);
    if std::env::var("SDL_VIDEO_DRIVER").as_deref() == Ok("x11") {
        let id = only_sdl_window_id();
        // SAFETY: The only SDL window is live on this test's creator thread.
        let opacity = unsafe {
            sdl3::sys::video::SDL_GetWindowOpacity(sdl3::sys::video::SDL_GetWindowFromID(
                sdl3::sys::video::SDL_WindowID(id),
            ))
        };
        assert_eq!(opacity, 0.5);
    }
    flight_app::set_window_opacity(&appearance, &app_window, 1.0);
    assert!(!flight_app::set_window_icon_pixels(
        &appearance,
        &app_window,
        1,
        1,
        &[255, 0, 0]
    ));
    assert!(flight_app::set_window_icon_pixels(
        &appearance,
        &app_window,
        1,
        1,
        &[255, 0, 0, 128]
    ));
    assert_eq!(
        pump_sdl_host(&mut host).expect("apply SDL RGBA window icon"),
        SdlPumpStatus::Continue
    );
    let screen_query = get_sdl_host_screen_query_capability(&host)
        .expect("screen query capability")
        .clone();
    let display_mode = get_sdl_host_screen_display_mode_capability(&host)
        .expect("screen display-mode capability")
        .clone();
    let fullscreen = get_sdl_host_window_fullscreen_capability(&host)
        .expect("window fullscreen capability")
        .clone();
    let mut primary_screen = flight_screen::create_screen_info();
    flight_screen::get_primary_screen(&mut primary_screen, &screen_query);
    assert!(primary_screen.id >= 1.0);
    let mut modes = Vec::new();
    let has_modes =
        flight_screen::get_screen_display_modes(&mut modes, &display_mode, primary_screen.id);
    assert_eq!(has_modes, !modes.is_empty());
    let mode = modes
        .first()
        .cloned()
        .unwrap_or_else(flight_screen::create_screen_mode);
    assert!(!flight_app::set_window_exclusive_fullscreen(
        &fullscreen,
        &app_window,
        -1.0,
        &mode
    ));
    if has_modes {
        assert!(flight_app::set_window_exclusive_fullscreen(
            &fullscreen,
            &app_window,
            primary_screen.id,
            &mode
        ));
        flight_app::set_window_fullscreen(&fullscreen, &app_window, false);
        assert_eq!(
            pump_sdl_host(&mut host).expect("leave SDL exclusive fullscreen"),
            SdlPumpStatus::Continue
        );
    }
    flight_app::flash_window_frame(&attention, &app_window);
    flight_app::request_window_attention(&attention, &app_window, true);
    flight_app::request_window_attention(&attention, &app_window, false);
    assert_eq!(
        pump_sdl_host(&mut host).expect("apply SDL window-attention commands"),
        SdlPumpStatus::Continue
    );
    assert!(get_sdl_host_wgpu_capabilities(&host).context.is_some());
    assert!(get_sdl_host_gl_capabilities(&host).context.is_none());
    assert!(get_sdl_host_wgpu_capability(&host).is_some());
    assert!(get_sdl_host_wgpu_device(&host).is_some());
    assert!(get_sdl_host_gl_capability(&host).is_none());

    let frame_count = Arc::new(AtomicUsize::new(0));
    let cancelled_count = Arc::new(AtomicUsize::new(0));
    let scheduled = frame_count.clone();
    let cancelled = cancelled_count.clone();
    let app_loop = get_sdl_host_app_loop_capability(&host);
    (app_loop.request_frame)(Arc::new(move |_| {
        scheduled.fetch_add(1, Ordering::AcqRel);
    }));
    let handle = (app_loop.request_frame)(Arc::new(move |_| {
        cancelled.fetch_add(1, Ordering::AcqRel);
    }));
    (app_loop.cancel_frame)(handle);
    let synthetic_sdl = sdl3::init().expect("obtain a ref-counted SDL event sender");
    let synthetic_events = synthetic_sdl.event().expect("obtain SDL event subsystem");
    let pointer_masks = Arc::new(Mutex::new(Vec::new()));
    let pointer_enters = Arc::new(Mutex::new(Vec::new()));
    let pointer_leaves = Arc::new(Mutex::new(Vec::new()));
    let pointer_release = (get_sdl_host_input_ingress_capability(&host).attach_pointer)(
        get_sdl_host_input_source(&host),
        pointer_mask_sink(&pointer_masks, &pointer_enters, &pointer_leaves),
        None,
    );
    let window_id = only_sdl_window_id();
    let dropped_paths = Arc::new(Mutex::new(Vec::new()));
    let recorded_paths = dropped_paths.clone();
    let focus_count = Arc::new(AtomicUsize::new(0));
    let blur_count = Arc::new(AtomicUsize::new(0));
    let focused = focus_count.clone();
    let blurred = blur_count.clone();
    let visibility_values = Arc::new(Mutex::new(Vec::new()));
    let recorded_visibility = visibility_values.clone();
    let state_values = Arc::new(Mutex::new(Vec::new()));
    let recorded_state = state_values.clone();
    let (drop_release, focus_release) = {
        let input_target = get_sdl_host_pointer_lock_target(&host).read().unwrap();
        let drop_release = (get_sdl_host_input_drop_file_capability(&host).subscribe)(
            &input_target,
            Arc::new(move |path| recorded_paths.lock().unwrap().push(path.to_string())),
        );
        let focus_release = (get_sdl_host_input_focus_capability(&host).subscribe)(
            &input_target,
            Arc::new(move || {
                focused.fetch_add(1, Ordering::AcqRel);
            }),
            Arc::new(move || {
                blurred.fetch_add(1, Ordering::AcqRel);
            }),
        );
        (drop_release, focus_release)
    };
    let visibility_release =
        (get_sdl_host_window_visibility_capability(&host)
            .expect("window visibility capability")
            .subscribe_visibility
            .as_ref()
            .expect("window visibility subscription"))(Arc::new(move |visible| {
            recorded_visibility.lock().unwrap().push(visible);
        }));
    let expose_count = Arc::new(AtomicUsize::new(0));
    let exposed = expose_count.clone();
    let expose_release = (get_sdl_host_window_visibility_capability(&host)
        .expect("window visibility capability")
        .subscribe_expose
        .as_ref()
        .expect("window expose subscription"))(Arc::new(move || {
        exposed.fetch_add(1, Ordering::AcqRel);
    }));
    let state_release =
        (get_sdl_host_window_state_capability(&host)
            .expect("window state capability")
            .subscribe_state
            .as_ref()
            .expect("window state subscription"))(Arc::new(move |minimized, maximized| {
            recorded_state.lock().unwrap().push((minimized, maximized));
        }));
    let foreign_target = flight_input::create_input_target_handle();
    let foreign_target = foreign_target.read().unwrap();
    let ignored_focus = (get_sdl_host_input_focus_capability(&host).subscribe)(
        &foreign_target,
        Arc::new(|| panic!("foreign target must not receive focus")),
        Arc::new(|| panic!("foreign target must not receive blur")),
    );
    for (timestamp, win_event) in [
        (1, sdl3::event::WindowEvent::FocusLost),
        (2, sdl3::event::WindowEvent::FocusGained),
        (3, sdl3::event::WindowEvent::Shown),
        (4, sdl3::event::WindowEvent::Hidden),
        (5, sdl3::event::WindowEvent::Minimized),
        (6, sdl3::event::WindowEvent::Maximized),
        (7, sdl3::event::WindowEvent::Restored),
        (8, sdl3::event::WindowEvent::Exposed),
    ] {
        synthetic_events
            .push_event(sdl3::event::Event::Window {
                timestamp,
                window_id,
                win_event,
            })
            .expect("push focus transition event");
    }
    let dropped_path = CString::new("/tmp/flight-drop.txt").unwrap();
    push_drop_file(window_id, &dropped_path);
    assert_eq!(
        pump_sdl_host(&mut host).expect("pump focus and file-drop events"),
        SdlPumpStatus::Continue
    );
    assert_eq!(focus_count.load(Ordering::Acquire), 1);
    assert_eq!(blur_count.load(Ordering::Acquire), 1);
    assert_eq!(*visibility_values.lock().unwrap(), [true, false]);
    // The display server may add its own exposures; the pushed one always arrives.
    let exposures = expose_count.load(Ordering::Acquire);
    assert!(exposures >= 1, "the pushed exposure was not reported");
    expose_release();
    synthetic_events
        .push_event(sdl3::event::Event::Window {
            timestamp: 9,
            window_id,
            win_event: sdl3::event::WindowEvent::Exposed,
        })
        .expect("push exposure after release");
    assert_eq!(
        pump_sdl_host(&mut host).expect("pump the released exposure"),
        SdlPumpStatus::Continue
    );
    assert_eq!(expose_count.load(Ordering::Acquire), exposures);
    assert_eq!(
        *state_values.lock().unwrap(),
        [(true, false), (false, true), (false, false)]
    );
    assert_eq!(
        &*dropped_paths.lock().unwrap(),
        &["/tmp/flight-drop.txt".to_string()]
    );
    ignored_focus();
    focus_release();
    state_release();
    visibility_release();
    drop_release();
    for event in [
        sdl3::event::Event::MouseButtonDown {
            timestamp: 0,
            window_id,
            which: sdl3::sys::touch::SDL_TOUCH_MOUSEID.0,
            mouse_btn: sdl3::mouse::MouseButton::Left,
            clicks: 1,
            x: 10.0,
            y: 20.0,
        },
        sdl3::event::Event::MouseButtonUp {
            timestamp: 0,
            window_id,
            which: sdl3::sys::touch::SDL_TOUCH_MOUSEID.0,
            mouse_btn: sdl3::mouse::MouseButton::Left,
            clicks: 1,
            x: 10.0,
            y: 20.0,
        },
        sdl3::event::Event::Window {
            timestamp: 5,
            window_id,
            win_event: sdl3::event::WindowEvent::MouseLeave,
        },
        sdl3::event::Event::Window {
            timestamp: 6,
            window_id,
            win_event: sdl3::event::WindowEvent::MouseEnter,
        },
        sdl3::event::Event::MouseButtonDown {
            timestamp: 1,
            window_id,
            which: 0,
            mouse_btn: sdl3::mouse::MouseButton::Left,
            clicks: 1,
            x: 10.0,
            y: 20.0,
        },
        sdl3::event::Event::MouseButtonDown {
            timestamp: 2,
            window_id,
            which: 0,
            mouse_btn: sdl3::mouse::MouseButton::Right,
            clicks: 1,
            x: 10.0,
            y: 20.0,
        },
        sdl3::event::Event::MouseButtonUp {
            timestamp: 3,
            window_id,
            which: 0,
            mouse_btn: sdl3::mouse::MouseButton::Left,
            clicks: 1,
            x: 10.0,
            y: 20.0,
        },
        sdl3::event::Event::MouseButtonUp {
            timestamp: 4,
            window_id,
            which: 0,
            mouse_btn: sdl3::mouse::MouseButton::Right,
            clicks: 1,
            x: 10.0,
            y: 20.0,
        },
    ] {
        synthetic_events
            .push_event(event)
            .expect("push pointer-mask event");
    }
    synthetic_events
        .push_event(sdl3::event::Event::Window {
            timestamp: 1,
            window_id: u32::MAX,
            win_event: sdl3::event::WindowEvent::CloseRequested,
        })
        .expect("push foreign-window close event");
    assert_eq!(
        pump_sdl_host(&mut host).expect("pump"),
        SdlPumpStatus::Continue
    );
    assert_eq!(frame_count.load(Ordering::Acquire), 1);
    assert_eq!(cancelled_count.load(Ordering::Acquire), 0);
    assert_eq!(*pointer_masks.lock().unwrap(), [1, 3, 2, 0]);
    assert_eq!(*pointer_leaves.lock().unwrap(), [(-1, 0, 0.000_005)]);
    assert_eq!(*pointer_enters.lock().unwrap(), [(-1, 0, 0.000_006)]);
    pointer_release();
    let touch_identities = Arc::new(Mutex::new(Vec::new()));
    let touch_release = (get_sdl_host_input_ingress_capability(&host).attach_pointer)(
        get_sdl_host_input_source(&host),
        touch_identity_sink(&touch_identities),
        None,
    );
    // SDL's mouse-synthesized finger (SDL_MOUSE_TOUCHID) duplicates the mouse pointer the host
    // already reports, so it must not become a touch device of its own.
    push_touch_down(window_id, sdl3::sys::touch::SDL_MOUSE_TOUCHID.0, 1);
    for (touch_id, finger_id) in [(10, 101), (10, 102), (20, 201)] {
        push_touch_down(window_id, touch_id, finger_id);
    }
    assert_eq!(
        pump_sdl_host(&mut host).expect("pump touch identities"),
        SdlPumpStatus::Continue
    );
    assert_eq!(*touch_identities.lock().unwrap(), [(0, 1), (0, 2), (1, 3)]);
    touch_release();
    assert_fullscreen_reports(&mut host, &synthetic_events);
    drop(synthetic_events);
    drop(synthetic_sdl);

    assert_window_attachment(&mut host);
    assert_pointer_lock_settles_without_pump(&host);
    assert_pointer_lock_settles_on_pump_off_thread(&mut host);
    assert_stale_gamepad_addition_is_passed_over(&mut host);
    assert_background_reads_from_the_moment_it_is_sent(&mut host);

    let shell_external = get_sdl_host_shell_external_capability(&host).clone();
    assert_eq!(
        futures::executor::block_on((shell_external.open)("https://invalid\0".to_string())).reason,
        flight_shell::ShellExternalReason::OperationFailed
    );
    let worker_shell = shell_external.clone();
    assert_eq!(
        std::thread::spawn(move || {
            futures::executor::block_on((worker_shell.open)("https://worker.test".to_string()))
                .reason
        })
        .join()
        .unwrap(),
        flight_shell::ShellExternalReason::OperationFailed
    );

    let wgpu = get_sdl_host_wgpu_capability(&host).unwrap().clone();
    let canvas = get_sdl_host_canvas_capability(&host).unwrap().clone();
    let canvas_surface = (canvas.create_surface)(32.0, 24.0).expect("create canvas surface");
    let foreign_canvas = canvas.clone();
    assert!(
        std::thread::spawn(move || (foreign_canvas.create_surface)(1.0, 1.0))
            .join()
            .unwrap()
            .is_none()
    );
    (canvas.destroy_surface)(&canvas_surface);
    let surface = create_sdl_host_surface(&host);
    let keep_awake = verify_keep_awake(&host, initial);
    #[cfg(feature = "power")]
    verify_keep_awake_shared_with_service(&keep_awake, initial);
    destroy_sdl_host(host).expect("destroy wgpu host");
    assert!(!flight_input::set_input_text_candidate_rectangle(
        &text_input,
        &input_source,
        &input_area
    ));
    assert!(!is_power_keep_awake_active(&keep_awake));
    assert_eq!(
        block_on(acquire_power_keep_awake(&keep_awake, None)).reason,
        PowerKeepAwakeAcquireReason::Unavailable,
    );
    assert!((canvas.create_surface)(1.0, 1.0).is_none());
    assert!(!(wgpu.is_supported)());
    assert_eq!(
        futures::executor::block_on((shell_external.open)("https://stale\0".to_string())).reason,
        flight_shell::ShellExternalReason::OperationFailed
    );
    assert!(
        futures::executor::block_on((wgpu.acquire)(
            &surface,
            &flight_surface::WgpuHostAcquisitionOptions {
                format: None,
                power_preference: None,
            },
        ))
        .is_err()
    );

    let gl_options = create_sdl_host_options(
        "Flight SDL GL API test",
        160.0,
        120.0,
        false,
        SdlHostRenderBackend::Gl,
    );
    let mut gl_host = create_sdl_host(&gl_options).expect("create GL host");
    // No event pump or app subscriptions have populated this entity.
    let queries = get_sdl_host_window_capabilities(&gl_host);
    let probe = flight_app::create_app_window();
    probe.write().unwrap().fullscreen = true;
    let state = queries.state.as_ref().unwrap();
    assert!(flight_app::get_window_focus_state(queries.focus.as_ref().unwrap(), &probe).is_some());
    assert_eq!(
        flight_app::get_window_fullscreen_state(queries.fullscreen.as_ref().unwrap(), &probe),
        Some(false)
    );
    assert!(probe.read().unwrap().fullscreen);
    assert!(flight_app::get_window_maximized_state(state, &probe).is_some());
    let minimized = flight_app::get_window_minimized_state(state, &probe);
    let screen = flight_app::get_window_screen_id(queries.geometry.as_ref().unwrap(), &probe);
    assert_eq!(minimized, Some(false));
    assert!(screen.is_some_and(|id| id >= 1.0));
    let reset = explain_sdl_host_gl_reset_detection(&gl_host);
    assert!(reset.contains("enabled") || reset.contains("unavailable"));
    eprintln!("{reset}");
    assert_common_capabilities(&gl_host);
    assert!(get_sdl_host_gl_capabilities(&gl_host).context.is_some());
    assert!(get_sdl_host_wgpu_capabilities(&gl_host).context.is_none());
    assert!(get_sdl_host_gl_capability(&gl_host).is_some());
    assert!(get_sdl_host_wgpu_capability(&gl_host).is_none());
    assert!(get_sdl_host_wgpu_device(&gl_host).is_none());
    make_sdl_host_gl_context_current(&gl_host).expect("make current");
    get_sdl_host_window_handle::verify(&gl_host, "Flight SDL GL API test");
    get_sdl_host_display_handle::verify(&gl_host);
    present_sdl_host_gl(&gl_host).expect("present empty GL drawable");
    let gl = get_sdl_host_gl_capability(&gl_host).unwrap().clone();
    let surface = create_sdl_host_surface(&gl_host);
    assert!((gl.acquire)(&surface, None).is_some());
    restore_sdl_host_gl_context::verify(&mut gl_host, &gl, &surface);
    let lost_count = Arc::new(AtomicUsize::new(0));
    let lost = lost_count.clone();
    let _release = (gl.subscribe)(
        &surface,
        Arc::new(move || {
            lost.fetch_add(1, Ordering::AcqRel);
        }),
        Arc::new(|| {}),
    );
    destroy_sdl_host(gl_host).expect("destroy GL host");
    assert_eq!(lost_count.load(Ordering::Acquire), 1);
    assert!((gl.acquire)(&surface, None).is_none());

    let mut run_host = create_sdl_host(&options).expect("create run-loop host");
    let synthetic_sdl = sdl3::init().expect("obtain a ref-counted SDL event sender");
    let synthetic_events = synthetic_sdl.event().expect("obtain SDL event subsystem");
    let close_requests = Arc::new(AtomicUsize::new(0));
    let requested = close_requests.clone();
    let close_release = (get_sdl_host_window_lifecycle_capability(&run_host)
        .unwrap()
        .subscribe_close
        .as_ref()
        .unwrap())(
        Arc::new(move || {
            requested.fetch_add(1, Ordering::AcqRel);
            true
        }),
        Arc::new(|| {}),
    );
    synthetic_events
        .push_event(sdl3::event::Event::Quit { timestamp: 1 })
        .expect("push vetoed last-window quit event");
    assert_eq!(
        pump_sdl_host(&mut run_host).expect("pump vetoed last-window quit"),
        SdlPumpStatus::Continue
    );
    assert_eq!(close_requests.load(Ordering::Acquire), 1);
    let window_id = only_sdl_window_id();
    for event in [
        sdl3::event::Event::Window {
            timestamp: 2,
            window_id,
            win_event: sdl3::event::WindowEvent::CloseRequested,
        },
        sdl3::event::Event::Quit { timestamp: 3 },
    ] {
        synthetic_events
            .push_event(event)
            .expect("push vetoed last-window close pair");
    }
    assert_eq!(
        pump_sdl_host(&mut run_host).expect("pump vetoed last-window close pair"),
        SdlPumpStatus::Continue
    );
    assert_eq!(close_requests.load(Ordering::Acquire), 2);
    synthetic_events
        .push_event(sdl3::event::Event::Quit { timestamp: 4 })
        .expect("push a later vetoed quit event");
    assert_eq!(
        pump_sdl_host(&mut run_host).expect("pump a later vetoed quit"),
        SdlPumpStatus::Continue
    );
    assert_eq!(close_requests.load(Ordering::Acquire), 3);
    close_release();
    let close_requests = Arc::new(AtomicUsize::new(0));
    let close_events = Arc::new(AtomicUsize::new(0));
    let requested = close_requests.clone();
    let closed = close_events.clone();
    let _close_release = (get_sdl_host_window_lifecycle_capability(&run_host)
        .unwrap()
        .subscribe_close
        .as_ref()
        .unwrap())(
        Arc::new(move || {
            requested.fetch_add(1, Ordering::AcqRel);
            false
        }),
        Arc::new(move || {
            closed.fetch_add(1, Ordering::AcqRel);
        }),
    );
    for event in [
        sdl3::event::Event::Window {
            timestamp: 5,
            window_id,
            win_event: sdl3::event::WindowEvent::CloseRequested,
        },
        sdl3::event::Event::Quit { timestamp: 6 },
    ] {
        synthetic_events
            .push_event(event)
            .expect("push last-window close event");
    }
    let mut frame_calls = 0;
    run_sdl_host(&mut run_host, |_| {
        frame_calls += 1;
        return true;
    })
    .expect("run host through paired last-window close events");
    assert_eq!(frame_calls, 0);
    assert_eq!(close_requests.load(Ordering::Acquire), 1);
    assert_eq!(close_events.load(Ordering::Acquire), 1);
    drop(synthetic_events);
    drop(synthetic_sdl);
    destroy_sdl_host(run_host).expect("destroy run-loop host");
}

mod create_sdl_host {
    #[test]
    fn is_exercised_on_the_main_thread() {}
}

mod create_sdl_host_options {
    #[test]
    fn is_exercised_on_the_main_thread() {}
}

mod create_sdl_host_surface {
    #[test]
    fn is_exercised_on_the_main_thread() {}
}

mod destroy_sdl_host {
    #[test]
    fn is_exercised_on_the_main_thread() {}
}

mod explain_sdl_host_failure {
    #[test]
    fn is_exercised_on_the_main_thread() {}
}

mod explain_sdl_host_gl_reset_detection {
    #[test]
    fn is_exercised_on_the_main_thread() {}
}

mod explain_sdl_pump_status {
    #[test]
    fn is_exercised_on_the_main_thread() {}
}

mod get_sdl_host_app_loop_capability {
    #[test]
    fn is_exercised_on_the_main_thread() {}
}

mod get_sdl_host_canvas_capabilities {
    #[test]
    fn is_exercised_on_the_main_thread() {}
}

mod get_sdl_host_canvas_capability {
    #[test]
    fn is_exercised_on_the_main_thread() {}
}

mod get_sdl_host_cursor_backend {
    #[test]
    fn is_exercised_on_the_main_thread() {}
}

mod get_sdl_host_display_handle {
    use super::*;
    use raw_window_handle::{HasDisplayHandle, RawDisplayHandle};

    // On X11 the lent display is the live Xlib Display the window belongs to.
    pub fn verify(host: &SdlHost) {
        let raw = get_sdl_host_display_handle(host)
            .expect("display handle")
            .as_raw();
        assert_eq!(
            HasDisplayHandle::display_handle(host)
                .expect("trait display handle")
                .as_raw(),
            raw
        );
        if std::env::var_os("WAYLAND_DISPLAY").is_none() {
            let RawDisplayHandle::Xlib(display) = raw else {
                panic!("an X11 SDL window lends an Xlib display, got {raw:?}");
            };
            assert!(display.display.is_some());
        }
    }

    #[test]
    fn is_exercised_on_the_main_thread() {}
}

mod get_sdl_host_input_cursor_position_capability {
    #[test]
    fn is_exercised_on_the_main_thread() {}
}

mod get_sdl_host_element_fullscreen_capability {
    #[test]
    fn is_exercised_on_the_main_thread() {}
}

mod get_sdl_host_fullscreen_target {
    #[test]
    fn is_exercised_on_the_main_thread() {}
}

mod get_sdl_host_gl_capabilities {
    #[test]
    fn is_exercised_on_the_main_thread() {}
}

mod get_sdl_host_gl_capability {
    #[test]
    fn is_exercised_on_the_main_thread() {}
}

mod get_sdl_host_input_drop_file_capability {
    #[test]
    fn is_exercised_on_the_main_thread() {}
}

mod get_sdl_host_input_focus_capability {
    #[test]
    fn is_exercised_on_the_main_thread() {}
}

mod get_sdl_host_input_ingress_capability {
    #[test]
    fn is_exercised_on_the_main_thread() {}
}

mod get_sdl_host_input_pointer_lock_capability {
    #[test]
    fn is_exercised_on_the_main_thread() {}
}

mod get_sdl_host_input_source {
    #[test]
    fn is_exercised_on_the_main_thread() {}
}

mod get_sdl_host_input_text_input_capability {
    #[test]
    fn is_exercised_on_the_main_thread() {}
}

mod get_sdl_host_lifecycle_capability {
    #[test]
    fn is_exercised_on_the_main_thread() {}
}

mod get_sdl_host_native_window {
    #[test]
    fn is_exercised_on_the_main_thread() {}
}

mod get_sdl_host_pointer_lock_target {
    #[test]
    fn is_exercised_on_the_main_thread() {}
}

mod get_sdl_host_screen_capabilities {
    #[test]
    fn is_exercised_on_the_main_thread() {}
}

mod get_sdl_host_screen_query_capability {
    #[test]
    fn is_exercised_on_the_main_thread() {}
}

mod get_sdl_host_shell_external_capability {
    #[test]
    fn is_exercised_on_the_main_thread() {}
}

mod get_sdl_host_surface_capabilities {
    #[test]
    fn is_exercised_on_the_main_thread() {}
}

mod get_sdl_host_surface_display_capability {
    #[test]
    fn is_exercised_on_the_main_thread() {}
}

mod get_sdl_host_surface_resize_capability {
    #[test]
    fn is_exercised_on_the_main_thread() {}
}

mod get_sdl_host_wgpu_capabilities {
    #[test]
    fn is_exercised_on_the_main_thread() {}
}

mod get_sdl_host_wgpu_capability {
    #[test]
    fn is_exercised_on_the_main_thread() {}
}

mod get_sdl_host_wgpu_device {
    #[test]
    fn is_exercised_on_the_main_thread() {}
}

mod get_sdl_host_window_appearance_capability {
    #[test]
    fn is_exercised_on_the_main_thread() {}
}

mod get_sdl_host_window_attach_capability {
    #[test]
    fn is_exercised_on_the_main_thread() {}
}

mod get_sdl_host_window_attention_capability {
    #[test]
    fn is_exercised_on_the_main_thread() {}
}

mod get_sdl_host_window_capabilities {
    #[test]
    fn is_exercised_on_the_main_thread() {}
}

mod get_sdl_host_window_focus_capability {
    #[test]
    fn is_exercised_on_the_main_thread() {}
}

mod get_sdl_host_window_fullscreen_capability {
    #[test]
    fn is_exercised_on_the_main_thread() {}
}

mod get_sdl_host_window_geometry_capability {
    #[test]
    fn is_exercised_on_the_main_thread() {}
}

mod get_sdl_host_window_handle {
    use super::*;
    use raw_window_handle::{HasWindowHandle, RawWindowHandle};

    // On X11 the lent window is the X window the server knows by the host window's title.
    pub fn verify(host: &SdlHost, title: &str) {
        let raw = get_sdl_host_window_handle(host)
            .expect("window handle")
            .as_raw();
        assert_eq!(
            HasWindowHandle::window_handle(host)
                .expect("trait window handle")
                .as_raw(),
            raw
        );
        if std::env::var_os("WAYLAND_DISPLAY").is_some() {
            return;
        }
        let RawWindowHandle::Xlib(window) = raw else {
            panic!("an X11 SDL window lends an Xlib window, got {raw:?}");
        };
        let Ok(found) = std::process::Command::new("xdotool")
            .args(["search", "--name", &format!("^{title}$")])
            .output()
        else {
            eprintln!("SKIP SDL raw window id check: xdotool is unavailable");
            return;
        };
        let ids: Vec<u64> = String::from_utf8_lossy(&found.stdout)
            .lines()
            .filter_map(|line| line.trim().parse().ok())
            .collect();
        assert!(
            ids.contains(&u64::from(window.window)),
            "lent X window {} is not the window titled {title}: {ids:?}",
            window.window
        );
    }

    #[test]
    fn is_exercised_on_the_main_thread() {}
}

mod get_sdl_host_window_lifecycle_capability {
    #[test]
    fn is_exercised_on_the_main_thread() {}
}

mod get_sdl_host_window_resize_target {
    #[test]
    fn is_exercised_on_the_main_thread() {}
}

mod get_sdl_host_window_size_constraints_capability {
    #[test]
    fn is_exercised_on_the_main_thread() {}
}

mod get_sdl_host_window_state_capability {
    #[test]
    fn is_exercised_on_the_main_thread() {}
}

mod get_sdl_host_window_visibility_capability {
    #[test]
    fn is_exercised_on_the_main_thread() {}
}

mod get_sdl_host_window_z_order_capability {
    #[test]
    fn is_exercised_on_the_main_thread() {}
}

mod make_sdl_host_gl_context_current {
    #[test]
    fn is_exercised_on_the_main_thread() {}
}

mod present_sdl_host_gl {
    #[test]
    fn is_exercised_on_the_main_thread() {}
}

mod pump_sdl_host {
    #[test]
    fn is_exercised_on_the_main_thread() {}
}

mod restore_sdl_host_gl_context {
    use super::*;
    use glow::HasContext;

    // Clears the window's back buffer through a glow context made from `token` and reads back
    // its first pixel.
    fn clear_and_read(token: &flight_host::GlContext, rgba: [f32; 4]) -> [u8; 4] {
        // SAFETY: the caller made the host's context current on this thread, and the SDL token
        // resolves entry points for it.
        let gl = unsafe { flight_render_gl::create_gl_context(token) }.expect("glow context");
        let mut pixel = [0u8; 4];
        // SAFETY: plain GL calls on the current context; `pixel` holds one RGBA8 texel.
        unsafe {
            gl.clear_color(rgba[0], rgba[1], rgba[2], rgba[3]);
            gl.clear(glow::COLOR_BUFFER_BIT);
            gl.read_pixels(
                0,
                0,
                1,
                1,
                glow::RGBA,
                glow::UNSIGNED_BYTE,
                glow::PixelPackData::Slice(Some(&mut pixel)),
            );
        }
        return pixel;
    }

    // Replaces the context on the same window: subscribers hear lost then restored, a fresh token
    // renders and reads back on the window, the old context's objects are gone, and the call can
    // be repeated.
    pub fn verify(
        host: &mut SdlHost,
        gl: &flight_surface::HostGlCapability,
        surface: &flight_surface::SurfaceRef,
    ) {
        let window_before = only_sdl_window_id();
        let events = Arc::new(Mutex::new(Vec::new()));
        let (lost, restored) = (events.clone(), events.clone());
        let release = (gl.subscribe)(
            surface,
            Arc::new(move || lost.lock().unwrap().push("lost")),
            Arc::new(move || restored.lock().unwrap().push("restored")),
        );
        make_sdl_host_gl_context_current(host).expect("make the first context current");
        let first = (gl.acquire)(surface, None).expect("acquire the first context");
        assert_eq!(
            clear_and_read(&first, [1.0, 0.0, 0.0, 1.0]),
            [255, 0, 0, 255]
        );
        // SAFETY: the first context is current on this thread.
        let old_texture = unsafe {
            let old = flight_render_gl::create_gl_context(&first).expect("glow context");
            let texture = old.create_texture().expect("texture on the first context");
            old.bind_texture(glow::TEXTURE_2D, Some(texture));
            assert!(old.is_texture(texture));
            texture
        };

        force_sdl_host_gl_context_loss(host).unwrap();
        force_sdl_host_gl_context_loss(host).unwrap();
        assert_eq!(*events.lock().unwrap(), ["lost"]);
        assert!(!is_sdl_host_gl_context_current(host));
        assert!(make_sdl_host_gl_context_current(host).is_err());
        assert!((gl.acquire)(surface, None).is_none());
        restore_sdl_host_gl_context(host).expect("replace the context");
        assert_eq!(*events.lock().unwrap(), ["lost", "restored"]);
        assert!(is_sdl_host_gl_context_current(host));
        let second = (gl.acquire)(surface, None).expect("acquire the replacement context");
        assert!(!Arc::ptr_eq(&first.handle, &second.handle));
        assert_eq!(only_sdl_window_id(), window_before);
        assert_eq!(
            clear_and_read(&second, [0.0, 1.0, 0.0, 1.0]),
            [0, 255, 0, 255]
        );
        // SAFETY: the replacement context is current on this thread.
        unsafe {
            let new = flight_render_gl::create_gl_context(&second).expect("glow context");
            assert!(!new.is_texture(old_texture));
        }
        present_sdl_host_gl(host).expect("present on the replacement context");

        restore_sdl_host_gl_context(host).expect("replace the context again");
        assert_eq!(
            *events.lock().unwrap(),
            ["lost", "restored", "lost", "restored"]
        );
        make_sdl_host_gl_context_current(host).expect("make the third context current");
        release();
    }

    #[test]
    fn is_exercised_on_the_main_thread() {}
}

mod run_sdl_host {
    #[test]
    fn is_exercised_on_the_main_thread() {}
}
