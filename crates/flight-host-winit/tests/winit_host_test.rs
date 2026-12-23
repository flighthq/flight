use std::process::Command;
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use flight_host_winit::*;
use flight_power::contract::explain_host_power_capabilities;
use flight_power::{
    HostPowerCapabilities, HostPowerKeepAwakeCapability, PowerKeepAwakeAcquireReason,
    PowerKeepAwakeMode, PowerKeepAwakeReleaseReason, acquire_power_keep_awake,
    is_power_keep_awake_active, release_power_keep_awake,
};
use futures::executor::block_on;

fn assert_borrowed_lifetimes<'host>(host: &'host WinitHost) {
    let _: &'host flight_app::HostAppLocaleCapability = get_winit_host_app_locale_capability(host);
    let _: &'host Arc<dyn flight_interaction::CursorBackend> = get_winit_host_cursor_backend(host);
    let _: &'host flight_app::HostElementFullscreenCapability =
        get_winit_host_element_fullscreen_capability(host);
    let _: &'host flight_entity::Ref<flight_app::FullscreenTargetHandle> =
        get_winit_host_fullscreen_target(host);
    let _: &'host flight_input::HostInputCapabilities = get_winit_host_input_capabilities(host);
    let _: &'host flight_input::HostInputDropFileCapability =
        get_winit_host_input_drop_file_capability(host);
    let _: &'host flight_input::HostInputFocusCapability =
        get_winit_host_input_focus_capability(host);
    let _: &'host flight_input::HostInputPointerLockCapability =
        get_winit_host_input_pointer_lock_capability(host);
    let _: &'host flight_entity::Ref<flight_input::InputTargetHandle> =
        get_winit_host_input_target(host);
    let _: &'host flight_input::HostInputCursorPositionCapability =
        get_winit_host_input_cursor_position_capability(host);
    let _: &'host flight_input::HostInputTextInputCapability =
        get_winit_host_input_text_input_capability(host);
    let _: &'host HostPowerCapabilities = get_winit_host_power_capabilities(host);
    let _: Option<&'host flight_screen::HostScreenDisplayModeCapability> =
        get_winit_host_screen_display_mode_capability(host);
    let _: &'host flight_host::WgpuDevice = get_winit_host_wgpu_device(host).unwrap();
    let _: Option<&'host flight_screen::HostScreenQueryCapability> =
        get_winit_host_screen_query_capability(host);
    let _: &'host flight_shell::HostShellExternalCapability =
        get_winit_host_shell_external_capability(host);
    let _: Option<&'host flight_surface::HostSurfaceDisplayCapability> =
        get_winit_host_surface_display_capability(host);
    let _: Option<&'host flight_surface::HostSurfaceResizeCapability> =
        get_winit_host_surface_resize_capability(host);
    let _: Option<&'host flight_app::HostWindowAppearanceCapability> =
        get_winit_host_window_appearance_capability(host);
    let _: Option<&'host flight_app::HostWindowAttentionCapability> =
        get_winit_host_window_attention_capability(host);
    let _: Option<&'host flight_app::HostWindowFocusCapability> =
        get_winit_host_window_focus_capability(host);
    let _: Option<&'host flight_app::HostWindowFullscreenCapability> =
        get_winit_host_window_fullscreen_capability(host);
    let _: Option<&'host flight_app::HostWindowGeometryCapability> =
        get_winit_host_window_geometry_capability(host);
    let _: Option<&'host flight_app::HostWindowLifecycleCapability> =
        get_winit_host_window_lifecycle_capability(host);
    let _: Option<&'host flight_app::HostWindowSizeConstraintsCapability> =
        get_winit_host_window_size_constraints_capability(host);
    let _: Option<&'host flight_app::HostWindowStateCapability> =
        get_winit_host_window_state_capability(host);
    let _: Option<&'host flight_app::HostWindowVisibilityCapability> =
        get_winit_host_window_visibility_capability(host);
    let _: Option<&'host flight_app::HostWindowZOrderCapability> =
        get_winit_host_window_z_order_capability(host);
}

macro_rules! assert_leaf {
    ($actual:expr, $stored:expr, $provider:expr) => {{
        let actual = $actual.expect("the documented leaf is filled");
        let stored = $stored.as_ref().expect("the aggregate leaf is filled");
        assert!(std::ptr::eq(actual, stored));
        assert!(Arc::ptr_eq(&actual.provider, $provider));
    }};
}

const TITLE: &str = "Flight winit API test";

fn acquire(host: &WinitHost) -> flight_surface::WgpuHostAcquisition {
    return futures::executor::block_on(flight_render_wgpu::create_wgpu_acquisition(
        get_winit_host_wgpu_capability(host),
        &create_winit_host_surface(host),
        None,
    ))
    .expect("host acquisition");
}

fn display_available() -> bool {
    return std::env::var_os("DISPLAY").is_some() || std::env::var_os("WAYLAND_DISPLAY").is_some();
}

fn pump_for(host: &mut WinitHost, duration: Duration) {
    let deadline = Instant::now() + duration;
    while Instant::now() < deadline {
        assert_eq!(
            pump_winit_host(host).expect("pump"),
            WinitPumpStatus::Continue
        );
        std::thread::sleep(Duration::from_millis(5));
    }
}

// Counts mapped X11 windows titled `TITLE`; None when the X11 tools are absent or on Wayland.
fn visible_x11_windows() -> Option<usize> {
    if std::env::var_os("WAYLAND_DISPLAY").is_some() || std::env::var_os("DISPLAY").is_none() {
        return None;
    }
    let output = Command::new("xdotool")
        .args(["search", "--onlyvisible", "--name", TITLE])
        .output()
        .ok()?;
    return Some(String::from_utf8_lossy(&output.stdout).lines().count());
}

// winit requires the event loop on the process main thread and permits one per process, so every
// per-export scenario below runs from `main` against the one live host. The `#[test]` markers exist
// for flight-lint's per-export module rule; a `harness = false` target compiles them out.
fn main() {
    explain_winit_host_failure::verify();
    explain_winit_pump_status::verify();
    let options = create_winit_host_options::verify();
    if !display_available() {
        eprintln!("SKIP winit host API: no DISPLAY or WAYLAND_DISPLAY");
        return;
    }

    let event_loop = create_winit_event_loop::verify();
    let mut host = create_winit_event_loop_host::verify(&event_loop, &options);
    // No event pump or app subscriptions have populated this entity.
    let queries = get_winit_host_window_capabilities(&host);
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
    // Wayland may withhold the monitor and minimized state before the first configure.
    if std::env::var_os("WAYLAND_DISPLAY").is_none() {
        assert!(screen.is_some_and(|id| id >= 1.0));
        assert!(minimized.is_some());
    }
    get_winit_host_window_handle::verify(&host);
    get_winit_host_display_handle::verify(&host);
    create_winit_host::verify(&options);
    pump_for(&mut host, Duration::from_millis(200));
    destroy_winit_event_loop::verify(event_loop, &mut host);
    assert_borrowed_lifetimes(&host);
    let provider = get_winit_host_wgpu_capability(&host).provider.clone();
    get_winit_host_wgpu_device::verify(&host, &provider);
    get_winit_host_native_window::verify(&host, &provider);
    get_winit_host_input_source::verify(&host, &provider);
    get_winit_host_screen_capabilities::verify(&host, &provider);
    get_winit_host_screen_display_mode_capability::verify(&host);
    get_winit_host_screen_query_capability::verify(&host);
    get_winit_host_shell_external_capability::verify(&host);
    get_winit_host_surface_capabilities::verify(&host, &provider);
    get_winit_host_window_capabilities::verify(&host, &provider);
    create_winit_host_surface::verify(&host, &provider);
    get_winit_host_wgpu_capability::verify(&host);
    get_winit_host_adapter_backend::verify(&host);
    get_winit_host_adapter_name::verify(&host);
    is_winit_host_software_adapter::verify(&host);
    get_winit_host_app_locale_capability::verify(&host, &provider);
    get_winit_host_app_loop_capability::verify(&mut host);
    get_winit_host_cursor_backend::verify(&host);
    get_winit_host_element_fullscreen_capability::verify(&mut host);
    get_winit_host_fullscreen_target::verify(&host);
    get_winit_host_lifecycle_capability::verify(&host);
    get_winit_host_input_capabilities::verify(&host, &provider);
    get_winit_host_input_cursor_position_capability::verify(&host);
    get_winit_host_input_drop_file_capability::verify(&host);
    get_winit_host_input_focus_capability::verify(&host);
    get_winit_host_input_ingress_capability::verify(&mut host);
    get_winit_host_input_pointer_lock_capability::verify(&mut host);
    get_winit_host_input_target::verify(&host);
    get_winit_host_input_text_input_capability::verify(&host);
    get_winit_host_surface_display_capability::verify(&mut host);
    get_winit_host_surface_resize_capability::verify(&mut host);
    get_winit_host_window_appearance_capability::verify(&host);
    get_winit_host_window_attention_capability::verify(&mut host);
    get_winit_host_window_focus_capability::verify(&host);
    get_winit_host_window_geometry_capability::verify(&mut host);
    get_winit_host_window_fullscreen_capability::verify(&mut host);
    get_winit_host_window_lifecycle_capability::verify(&mut host);
    get_winit_host_window_size_constraints_capability::verify(&host);
    get_winit_host_window_state_capability::verify(&mut host);
    get_winit_host_window_visibility_capability::verify(&mut host);
    get_winit_host_window_z_order_capability::verify(&host);
    enable_winit_host_screen_copy::verify(&host);
    enable_winit_host_presented_frame_capture::verify(&mut host);
    read_winit_host_presented_frame::verify(&host);
    pump_winit_host::verify(&mut host);
    run_winit_host::verify(&mut host);
    let keep_awake = get_winit_host_power_capabilities::verify(&host);
    destroy_winit_host::verify(host, keep_awake);
}

mod create_winit_event_loop {
    use super::*;

    pub fn verify() -> WinitEventLoop {
        let event_loop = create_winit_event_loop().expect("create the shared winit event loop");
        let second = create_winit_event_loop()
            .err()
            .expect("winit refuses a second event loop");
        assert_eq!(second.kind, WinitHostFailureKind::EventLoop);
        return event_loop;
    }

    #[test]
    fn is_verified_by_main_on_the_creator_thread() {}
}

mod create_winit_event_loop_host {
    use super::*;

    pub fn verify(event_loop: &WinitEventLoop, options: &WinitHostOptions) -> WinitHost {
        return create_winit_event_loop_host(event_loop, options).expect("create host");
    }

    #[test]
    fn is_verified_by_main_on_the_creator_thread() {}
}

mod create_winit_host {
    use super::*;

    // The single-call host claims a private loop, so it is refused while the shared loop is live.
    pub fn verify(options: &WinitHostOptions) {
        let refused = create_winit_host(options)
            .err()
            .expect("one event loop per process");
        assert_eq!(refused.kind, WinitHostFailureKind::EventLoop);
        assert!(explain_winit_host_failure(&refused).contains("winit event-loop creation"));
    }

    #[test]
    fn is_verified_by_main_on_the_creator_thread() {}
}

mod create_winit_host_options {
    use super::*;

    pub fn verify() -> WinitHostOptions {
        let options = create_winit_host_options(TITLE, 160.0, 120.0, true);
        assert_eq!(
            options,
            WinitHostOptions {
                title: TITLE.to_string(),
                width: 160.0,
                height: 120.0,
                visible: true,
                frame: true,
                transparent: false,
                power_preference: WinitHostPowerPreference::None,
                render_backend: flight_host_winit::WinitHostRenderBackend::Wgpu,
            }
        );
        // A preference is a hint, so a host that prefers the high-performance adapter is still
        // created on a machine with only one.
        return WinitHostOptions {
            power_preference: WinitHostPowerPreference::HighPerformance,
            ..options
        };
    }

    #[test]
    fn is_verified_by_main_on_the_creator_thread() {}
}

mod create_winit_host_surface {
    use super::*;

    pub fn verify(host: &WinitHost, provider: &flight_host::ProviderRef) {
        let surface = create_winit_host_surface(host);
        let same_surface = create_winit_host_surface(host);
        assert!(Arc::ptr_eq(&surface, &same_surface));
        let handle = {
            let surface = surface.read().unwrap();
            flight_surface::get_surface_handle(&*surface).expect("canonical surface handle")
        };
        assert!(Arc::ptr_eq(provider, &handle.provider));
        assert!(Arc::ptr_eq(
            &handle.handle,
            &get_winit_host_native_window(host).handle
        ));
    }

    #[test]
    fn is_verified_by_main_on_the_creator_thread() {}
}

mod destroy_winit_event_loop {
    use super::*;

    // Releasing the caller's loop leaves its window pumping for the rest of this test.
    pub fn verify(event_loop: WinitEventLoop, host: &mut WinitHost) {
        destroy_winit_event_loop(event_loop).expect("release the shared loop");
        assert_eq!(
            pump_winit_host(host).expect("pump"),
            WinitPumpStatus::Continue
        );
    }

    #[test]
    fn is_verified_by_main_on_the_creator_thread() {}
}

mod destroy_winit_host {
    use super::*;

    // Held clones must fail closed after destroy: no window mutation, no frame scheduling, no
    // acquisition, and the native window is gone.
    pub fn verify(host: WinitHost, keep_awake: Option<HostPowerKeepAwakeCapability>) {
        let appearance = get_winit_host_window_appearance_capability(&host)
            .unwrap()
            .clone();
        let cursor = get_winit_host_cursor_backend(&host).clone();
        let fullscreen = get_winit_host_element_fullscreen_capability(&host).clone();
        let fullscreen_target = get_winit_host_fullscreen_target(&host).clone();
        let geometry = get_winit_host_window_geometry_capability(&host)
            .unwrap()
            .clone();
        let app_loop = get_winit_host_app_loop_capability(&host).clone();
        let ingress = get_winit_host_input_ingress_capability(&host).clone();
        let input_source = get_winit_host_input_source(&host).clone();
        let shell_external = get_winit_host_shell_external_capability(&host).clone();
        let wgpu = get_winit_host_wgpu_capability(&host).clone();
        let surface = create_winit_host_surface(&host);
        let device = get_winit_host_wgpu_device(&host).unwrap().clone();
        destroy_winit_host(host).expect("destroy on the creator thread");
        if let Some(capability) = &keep_awake {
            assert!(!is_power_keep_awake_active(capability));
            assert_eq!(
                block_on(acquire_power_keep_awake(capability, None)).reason,
                PowerKeepAwakeAcquireReason::Unavailable,
            );
        }

        cursor.set_cursor(Some("pointer"));
        let window = flight_app::create_app_window();
        (appearance.set_title)(&window, "after destroy");
        let mut bounds = flight_app::WindowBounds {
            x: 0.0,
            y: 0.0,
            width: 0.0,
            height: 0.0,
        };
        bounds.width = -1.0;
        (geometry.get_bounds)(&mut bounds, &window);
        assert_eq!(bounds.width, -1.0, "no window is read after destroy");
        let fired = Arc::new(AtomicU32::new(0));
        let counter = fired.clone();
        let handle = (app_loop.request_frame)(Arc::new(move |_| {
            counter.fetch_add(1, Ordering::AcqRel);
        }));
        assert_eq!(handle.0, 0);
        assert!(!(wgpu.is_supported)());
        assert!((wgpu.create)(&window, 10.0, 10.0).is_none());
        assert_eq!(
            futures::executor::block_on((shell_external.open)("https://stale\0".to_string()))
                .reason,
            flight_shell::ShellExternalReason::OperationFailed
        );
        let options = flight_surface::WgpuHostAcquisitionOptions {
            format: None,
            power_preference: None,
        };
        assert!(futures::executor::block_on((wgpu.acquire)(&surface, &options)).is_err());
        let attachment = flight_surface::WgpuSurfaceAttachment {
            alpha_mode: flight_surface::GpuCanvasAlphaMode::Opaque,
            device,
            format: "bgra8unorm".to_string(),
        };
        assert!((wgpu.attach_surface)(&surface, &attachment).is_none());
        assert!(!futures::executor::block_on((fullscreen.exit)()).expect("settle fullscreen exit"));
        assert!(
            !futures::executor::block_on((fullscreen.request)(&fullscreen_target))
                .expect("settle fullscreen request")
        );
        let enabled_checks = Arc::new(AtomicU32::new(0));
        let checks = enabled_checks.clone();
        let mut sink = super::get_winit_host_input_ingress_capability::inert_sink();
        sink.is_enabled = Arc::new(move || {
            checks.fetch_add(1, Ordering::AcqRel);
            true
        });
        (ingress.attach_gamepad)(&input_source, sink, None)();
        assert_eq!(enabled_checks.load(Ordering::Acquire), 0);
        assert_eq!(fired.load(Ordering::Acquire), 0);
        if let Some(visible) = visible_x11_windows() {
            assert_eq!(visible, 0, "the native window is destroyed");
        }
    }

    #[test]
    fn is_verified_by_main_on_the_creator_thread() {}
}

mod enable_winit_host_presented_frame_capture {
    use super::*;

    // The presented pixels themselves are compared in presented_scene_test, which draws a scene.
    pub fn verify(host: &mut WinitHost) {
        assert!(read_winit_host_presented_frame(host, 1_000).is_none());
        enable_winit_host_presented_frame_capture(host);
        pump_for(host, Duration::from_millis(30));
        // Nothing was presented through a render target yet, so there is no frame to read.
        assert!(read_winit_host_presented_frame(host, 1_000).is_none());
    }

    #[test]
    fn is_verified_by_main_on_the_creator_thread() {}
}

mod enable_winit_host_screen_copy {
    use super::*;

    pub fn verify(host: &WinitHost) {
        let supported = enable_winit_host_screen_copy(host);
        assert_eq!(enable_winit_host_screen_copy(host), supported);
        assert!(read_winit_host_presented_frame(host, 1_000).is_none());
    }

    #[test]
    fn is_verified_by_main_on_the_creator_thread() {}
}

mod explain_winit_host_failure {
    use super::*;

    pub fn verify() {
        let failure = WinitHostFailure {
            kind: WinitHostFailureKind::Window,
            message: "fixture".to_string(),
        };
        assert_eq!(
            explain_winit_host_failure(&failure),
            "flight-host-winit native window creation failed: fixture"
        );
        let failure = WinitHostFailure {
            kind: WinitHostFailureKind::Adapter,
            message: "none".to_string(),
        };
        assert_eq!(
            explain_winit_host_failure(&failure),
            "flight-host-winit GPU adapter selection failed: none"
        );
    }

    #[test]
    fn is_verified_by_main_on_the_creator_thread() {}
}

mod explain_winit_pump_status {
    use super::*;

    pub fn verify() {
        assert_eq!(
            explain_winit_pump_status(WinitPumpStatus::Unavailable),
            "pump mode is unavailable after the event loop has been consumed; use run_winit_host on platforms that require an OS-owned loop"
        );
        assert_eq!(
            explain_winit_pump_status(WinitPumpStatus::Continue),
            "the winit host is alive"
        );
        assert_eq!(
            explain_winit_pump_status(WinitPumpStatus::Exit(0)),
            "the winit host event loop exited"
        );
    }

    #[test]
    fn is_verified_by_main_on_the_creator_thread() {}
}

mod get_winit_host_adapter_backend {
    use super::*;

    pub fn verify(host: &WinitHost) {
        let backend = get_winit_host_adapter_backend(host);
        assert!(
            ["dx12", "gl", "metal", "vulkan"].contains(&backend),
            "{backend}"
        );
    }

    #[test]
    fn is_verified_by_main_on_the_creator_thread() {}
}

mod get_winit_host_adapter_name {
    use super::*;

    pub fn verify(host: &WinitHost) {
        assert!(!get_winit_host_adapter_name(host).is_empty());
    }

    #[test]
    fn is_verified_by_main_on_the_creator_thread() {}
}

mod get_winit_host_app_locale_capability {
    use super::*;

    pub fn verify(host: &WinitHost, provider: &flight_host::ProviderRef) {
        let locale = get_winit_host_app_locale_capability(host);
        assert!(Arc::ptr_eq(provider, &locale.provider));
        let mut preferred = Vec::new();
        flight_app::get_app_preferred_system_languages(&mut preferred, locale);
        assert_eq!(preferred, (locale.get_preferred_system_languages)());
        if let Some(first) = preferred.first() {
            assert_eq!(flight_app::get_app_locale(locale), *first);
        }
    }

    #[test]
    fn is_verified_by_main_on_the_creator_thread() {}
}

mod get_winit_host_app_loop_capability {
    use super::*;

    // A requested frame fires exactly once at the pump frame point; a cancelled one never does.
    pub fn verify(host: &mut WinitHost) {
        let app_loop = get_winit_host_app_loop_capability(host).clone();
        let kept = Arc::new(AtomicU32::new(0));
        let cancelled = Arc::new(AtomicU32::new(0));
        let (kept_counter, cancelled_counter) = (kept.clone(), cancelled.clone());
        let handle = (app_loop.request_frame)(Arc::new(move |_| {
            kept_counter.fetch_add(1, Ordering::AcqRel);
        }));
        assert!(handle.0 > 0);
        let dropped = (app_loop.request_frame)(Arc::new(move |_| {
            cancelled_counter.fetch_add(1, Ordering::AcqRel);
        }));
        (app_loop.cancel_frame)(dropped);
        pump_for(host, Duration::from_millis(60));
        assert_eq!(kept.load(Ordering::Acquire), 1);
        assert_eq!(cancelled.load(Ordering::Acquire), 0);
        let before = (app_loop.now)();
        std::thread::sleep(Duration::from_millis(10));
        assert!((app_loop.now)() - before >= 9.0);
    }

    #[test]
    fn is_verified_by_main_on_the_creator_thread() {}
}

mod get_winit_host_cursor_backend {
    use super::*;

    pub fn verify(host: &WinitHost) {
        let cursor = get_winit_host_cursor_backend(host);
        cursor.set_cursor(Some("pointer"));
        cursor.set_cursor(Some("none"));
        cursor.set_cursor(None);
    }

    #[test]
    fn is_verified_by_main_on_the_creator_thread() {}
}

mod get_winit_host_display_handle {
    use super::*;
    use winit::raw_window_handle::{HasDisplayHandle, RawDisplayHandle};

    // On X11 the lent display is the live Xlib Display the window belongs to.
    pub fn verify(host: &WinitHost) {
        let raw = get_winit_host_display_handle(host)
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
                panic!("an X11 winit window lends an Xlib display, got {raw:?}");
            };
            assert!(display.display.is_some());
        }
    }

    #[test]
    fn is_verified_by_main_on_the_creator_thread() {}
}

mod get_winit_host_element_fullscreen_capability {
    use super::*;

    pub fn verify(host: &mut WinitHost) {
        let capability = get_winit_host_element_fullscreen_capability(host).clone();
        let target = get_winit_host_fullscreen_target(host).clone();
        assert!(Arc::ptr_eq(
            &capability.provider,
            &get_winit_host_native_window(host).provider
        ));
        let foreign: flight_entity::Ref<flight_app::FullscreenTargetHandle> =
            Arc::new(std::sync::RwLock::new(flight_entity::allocate_entity()));
        assert!(
            !futures::executor::block_on((capability.request)(&foreign))
                .expect("reject foreign target")
        );

        let reports = Arc::new(Mutex::new(Vec::new()));
        let received = reports.clone();
        let release = (capability.subscribe.as_ref().expect("fullscreen reports"))(Arc::new(
            move |fullscreen| received.lock().unwrap().push(fullscreen),
        ));
        assert!(
            futures::executor::block_on((capability.request)(&target)).expect("enter fullscreen")
        );
        pump_for(host, Duration::from_millis(60));
        assert!(futures::executor::block_on((capability.exit)()).expect("leave fullscreen"));
        pump_for(host, Duration::from_millis(60));
        assert_eq!(*reports.lock().unwrap(), [true, false]);
        release();
    }

    #[test]
    fn is_verified_by_main_on_the_creator_thread() {}
}

mod get_winit_host_fullscreen_target {
    use super::*;

    pub fn verify(host: &WinitHost) {
        assert!(Arc::ptr_eq(
            get_winit_host_fullscreen_target(host),
            get_winit_host_fullscreen_target(host)
        ));
    }

    #[test]
    fn is_verified_by_main_on_the_creator_thread() {}
}

mod get_winit_host_input_capabilities {
    use super::*;

    pub fn verify(host: &WinitHost, provider: &flight_host::ProviderRef) {
        let input = get_winit_host_input_capabilities(host);
        assert!(std::ptr::eq(
            input.cursor_position.as_ref().unwrap(),
            get_winit_host_input_cursor_position_capability(host)
        ));
        assert!(std::ptr::eq(
            input.drop_file.as_ref().unwrap(),
            get_winit_host_input_drop_file_capability(host)
        ));
        assert!(std::ptr::eq(
            input.focus.as_ref().unwrap(),
            get_winit_host_input_focus_capability(host)
        ));
        assert!(std::ptr::eq(
            input.pointer_lock.as_ref().unwrap(),
            get_winit_host_input_pointer_lock_capability(host)
        ));
        let ingress = input.ingress.as_ref().unwrap();
        assert!(Arc::ptr_eq(&ingress.provider, provider));
        assert!(std::ptr::eq(
            input.text_input.as_ref().unwrap(),
            get_winit_host_input_text_input_capability(host)
        ));
        assert!(input.gamepad_rumble.is_none() && input.target.is_none());
    }

    #[test]
    fn is_verified_by_main_on_the_creator_thread() {}
}

mod get_winit_host_input_cursor_position_capability {
    use super::*;

    pub fn verify(host: &WinitHost) {
        let capability = get_winit_host_input_cursor_position_capability(host);
        let source = get_winit_host_input_source(host);
        let foreign = flight_host::InputIngressSource {
            provider: source.provider.clone(),
            handle: Arc::new(()),
        };
        assert!(!flight_input::set_input_cursor_position(
            capability, &foreign, 8.0, 6.0
        ));
        assert!(!flight_input::set_input_cursor_position(
            capability,
            source,
            f64::NAN,
            6.0
        ));
        // X11 warps the pointer for any client; Wayland refuses an unlocked request.
        assert_eq!(
            flight_input::set_input_cursor_position(capability, source, 8.0, 6.0),
            std::env::var_os("WAYLAND_DISPLAY").is_none()
        );
    }

    #[test]
    fn is_verified_by_main_on_the_creator_thread() {}
}

mod get_winit_host_input_drop_file_capability {
    use super::*;

    pub fn verify(host: &WinitHost) {
        let capability = get_winit_host_input_drop_file_capability(host);
        let target = get_winit_host_input_target(host).read().unwrap();
        let foreign = flight_input::create_input_target_handle();
        let received = Arc::new(AtomicU32::new(0));
        let counter = received.clone();
        let release = (capability.subscribe)(
            &target,
            Arc::new(move |path: &str| {
                assert!(!path.is_empty());
                counter.fetch_add(1, Ordering::AcqRel);
            }),
        );
        let inert = (capability.subscribe)(&foreign.read().unwrap(), Arc::new(|_: &str| {}));
        inert();
        release();
        assert_eq!(received.load(Ordering::Acquire), 0);
    }

    #[test]
    fn is_verified_by_main_on_the_creator_thread() {}
}

mod get_winit_host_input_focus_capability {
    use super::*;

    pub fn verify(host: &WinitHost) {
        let capability = get_winit_host_input_focus_capability(host);
        let target = get_winit_host_input_target(host).read().unwrap();
        let foreign = flight_input::create_input_target_handle();
        let release = (capability.subscribe)(&target, Arc::new(|| {}), Arc::new(|| {}));
        let inert =
            (capability.subscribe)(&foreign.read().unwrap(), Arc::new(|| {}), Arc::new(|| {}));
        inert();
        release();
    }

    #[test]
    fn is_verified_by_main_on_the_creator_thread() {}
}

mod get_winit_host_input_ingress_capability {
    use super::*;

    // Text attachments toggle IME idempotently; foreign sources stay inert and gamepad ingress is
    // explicitly absent without probing the sink. On X11 a real pointer crossing reports a leave
    // and then an enter.
    pub fn verify(host: &mut WinitHost) {
        let ingress = get_winit_host_input_ingress_capability(host).clone();
        let source = get_winit_host_input_source(host).clone();
        let first = (ingress.attach_text)(&source, inert_sink(), None);
        let second = (ingress.attach_text)(&source, inert_sink(), None);
        first();
        first();
        second();
        let foreign = flight_host::InputIngressSource {
            provider: source.provider.clone(),
            handle: Arc::new(()),
        };
        (ingress.attach_keyboard)(&foreign, inert_sink(), None)();
        let enabled_checks = Arc::new(AtomicU32::new(0));
        let checks = enabled_checks.clone();
        let mut gamepad = inert_sink();
        gamepad.is_enabled = Arc::new(move || {
            checks.fetch_add(1, Ordering::AcqRel);
            true
        });
        (ingress.attach_gamepad)(&source, gamepad, None)();
        assert_eq!(enabled_checks.load(Ordering::Acquire), 0);
        verify_x11_pointer_crossing(host, &ingress, &source);
    }

    fn verify_x11_pointer_crossing(
        host: &mut WinitHost,
        ingress: &flight_input::HostInputIngressCapability,
        source: &flight_host::InputIngressSource,
    ) {
        if std::env::var_os("WAYLAND_DISPLAY").is_some() {
            return;
        }
        let Ok(found) = Command::new("xdotool")
            .args(["search", "--name", &format!("^{TITLE}$")])
            .output()
        else {
            eprintln!("SKIP winit pointer crossing: xdotool is unavailable");
            return;
        };
        let Some(id) = String::from_utf8_lossy(&found.stdout)
            .lines()
            .next()
            .map(|line| line.trim().to_string())
        else {
            eprintln!("SKIP winit pointer crossing: the host window is not mapped");
            return;
        };
        let crossings = Arc::new(Mutex::new(Vec::new()));
        let mut sink = inert_sink();
        let entered = crossings.clone();
        sink.pointer_enter = Arc::new(move |_| entered.lock().unwrap().push("enter"));
        let left = crossings.clone();
        sink.pointer_leave = Arc::new(move |_| left.lock().unwrap().push("leave"));
        let release = (ingress.attach_pointer)(source, sink, None);
        let move_pointer = |args: &[&str]| {
            let status = Command::new("xdotool").args(args).status().unwrap();
            assert!(status.success(), "xdotool {args:?}");
        };
        move_pointer(&["mousemove", "--window", &id, "4", "4"]);
        pump_for(host, Duration::from_millis(100));
        crossings.lock().unwrap().clear();
        // A point just past the window's bottom-right corner, in screen coordinates.
        let geometry = Command::new("xdotool")
            .args(["getwindowgeometry", "--shell", &id])
            .output()
            .unwrap();
        let geometry = String::from_utf8_lossy(&geometry.stdout).to_string();
        let field = |name: &str| -> i32 {
            return geometry
                .lines()
                .find_map(|line| line.strip_prefix(&format!("{name}=")))
                .and_then(|value| value.trim().parse().ok())
                .unwrap();
        };
        let outside_x = (field("X") + field("WIDTH") + 8).to_string();
        let outside_y = (field("Y") + field("HEIGHT") + 8).to_string();
        move_pointer(&["mousemove", &outside_x, &outside_y]);
        pump_for(host, Duration::from_millis(100));
        move_pointer(&["mousemove", "--window", &id, "6", "6"]);
        pump_for(host, Duration::from_millis(100));
        release();
        assert_eq!(*crossings.lock().unwrap(), ["leave", "enter"]);
    }

    pub(super) fn inert_sink() -> flight_input::InputIngressSink {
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
            pointer_down: Arc::new(|_| {}),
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

    #[test]
    fn is_verified_by_main_on_the_creator_thread() {}
}

mod get_winit_host_input_pointer_lock_capability {
    use super::*;

    pub fn verify(host: &mut WinitHost) {
        let capability = get_winit_host_input_pointer_lock_capability(host).clone();
        let target = get_winit_host_input_target(host).clone();
        let foreign = flight_input::create_input_target_handle();
        let refused = futures::executor::block_on((capability.request)(&foreign.read().unwrap()));
        assert_eq!(
            refused.reason,
            flight_input::InputPointerLockRequestReason::TargetNotFound
        );
        // A display server without a window manager may refuse the grab; either way the request
        // settles, and a granted lock releases.
        let granted = futures::executor::block_on((capability.request)(&target.read().unwrap()));
        pump_for(host, Duration::from_millis(30));
        if granted.reason == flight_input::InputPointerLockRequestReason::Ok {
            verify_x11_confined_relative_motion(host);
            let exit = futures::executor::block_on((capability.exit)());
            assert_eq!(exit.reason, flight_input::InputPointerLockExitReason::Ok);
        } else {
            assert_eq!(
                granted.reason,
                flight_input::InputPointerLockRequestReason::OperationFailed
            );
        }
    }

    // X11 has no locked pointer, so the lock confines the cursor instead. Under that grab the X
    // server delivers each raw motion twice, once for the root selection and once to the grabbing
    // client; the host must report each movement once, exactly as it does unlocked.
    fn verify_x11_confined_relative_motion(host: &mut WinitHost) {
        if std::env::var_os("WAYLAND_DISPLAY").is_some() {
            return;
        }
        if Command::new("xdotool").arg("version").output().is_err() {
            eprintln!("SKIP winit confined relative motion: xdotool is unavailable");
            return;
        }
        let ingress = get_winit_host_input_ingress_capability(host).clone();
        let source = get_winit_host_input_source(host).clone();
        let deltas = Arc::new(Mutex::new(Vec::<(f64, f64)>::new()));
        let mut sink = super::get_winit_host_input_ingress_capability::inert_sink();
        let record = deltas.clone();
        sink.pointer_move_relative = Arc::new(move |data| {
            record.lock().unwrap().push((data.delta_x, data.delta_y));
        });
        let release = (ingress.attach_relative_pointer)(&source, sink, None);
        pump_for(host, Duration::from_millis(50));
        deltas.lock().unwrap().clear();
        // Repeated identical moves with a click between them: each real movement must survive the
        // interleaved button, only the grab copy drops.
        for step in 0..5 {
            let args: &[&str] = if step == 2 {
                &["click", "1"]
            } else {
                &["mousemove_relative", "--", "7", "3"]
            };
            let status = Command::new("xdotool").args(args).status().unwrap();
            assert!(status.success(), "xdotool {args:?}");
            pump_for(host, Duration::from_millis(40));
        }
        pump_for(host, Duration::from_millis(100));
        release();
        assert_eq!(*deltas.lock().unwrap(), [(7.0, 3.0); 4]);
    }

    #[test]
    fn is_verified_by_main_on_the_creator_thread() {}
}

mod get_winit_host_input_source {
    use super::*;

    pub fn verify(host: &WinitHost, provider: &flight_host::ProviderRef) {
        let source = get_winit_host_input_source(host);
        assert!(Arc::ptr_eq(provider, &source.provider));
        assert!(Arc::ptr_eq(
            &source.handle,
            &get_winit_host_native_window(host).handle
        ));
    }

    #[test]
    fn is_verified_by_main_on_the_creator_thread() {}
}

mod get_winit_host_input_target {
    use super::*;

    pub fn verify(host: &WinitHost) {
        assert!(Arc::ptr_eq(
            get_winit_host_input_target(host),
            get_winit_host_input_target(host)
        ));
    }

    #[test]
    fn is_verified_by_main_on_the_creator_thread() {}
}

mod get_winit_host_input_text_input_capability {
    use super::*;

    pub fn verify(host: &WinitHost) {
        let capability = get_winit_host_input_text_input_capability(host);
        let source = get_winit_host_input_source(host);
        let rectangle = flight_input::InputTextCandidateRectangle {
            height: 20.0,
            width: 2.0,
            x: 10.0,
            y: 12.0,
        };
        assert!((capability.set_candidate_rectangle)(source, &rectangle));
        let foreign = flight_host::InputIngressSource {
            provider: source.provider.clone(),
            handle: Arc::new(()),
        };
        assert!(!(capability.set_candidate_rectangle)(&foreign, &rectangle));
    }

    #[test]
    fn is_verified_by_main_on_the_creator_thread() {}
}

mod get_winit_host_lifecycle_capability {
    use super::*;

    pub fn verify(host: &WinitHost) {
        let lifecycle = get_winit_host_lifecycle_capability(host);
        assert_ne!(
            (lifecycle.get_state)(),
            flight_lifecycle::AppLifecycleState::Background
        );
        let release = (lifecycle.subscribe)(Arc::new(|| {}));
        release();
        assert_eq!(
            (lifecycle.get_launch_kind.as_ref().unwrap())(),
            flight_lifecycle::AppLaunchKind::Cold
        );
    }

    #[test]
    fn is_verified_by_main_on_the_creator_thread() {}
}

mod get_winit_host_native_window {
    use super::*;

    // The native window handle is an identity token: retaining it cannot keep the window alive.
    pub fn verify(host: &WinitHost, provider: &flight_host::ProviderRef) {
        let native = get_winit_host_native_window(host);
        assert!(Arc::ptr_eq(provider, &native.provider));
        assert!(
            native
                .handle
                .downcast_ref::<winit::window::Window>()
                .is_none()
        );
    }

    #[test]
    fn is_verified_by_main_on_the_creator_thread() {}
}

mod get_winit_host_power_capabilities {
    use super::*;

    pub fn verify(host: &WinitHost) -> Option<HostPowerKeepAwakeCapability> {
        let power = get_winit_host_power_capabilities(host);
        let keep_awake = power.keep_awake.clone();
        let mut explanation = flight_host::HostExplanation {
            capabilities: Vec::new(),
            groups: Vec::new(),
        };
        explain_host_power_capabilities(&mut explanation, power);
        assert_eq!(explanation.capabilities[0].is_present, keep_awake.is_some());
        if let Some(capability) = &keep_awake {
            assert_eq!(
                block_on(acquire_power_keep_awake(
                    capability,
                    Some(PowerKeepAwakeMode::PreventAppSuspension),
                ))
                .reason,
                PowerKeepAwakeAcquireReason::Unavailable
            );
            assert_eq!(
                block_on(acquire_power_keep_awake(capability, None)).reason,
                PowerKeepAwakeAcquireReason::Ok,
            );
            assert!(is_power_keep_awake_active(capability));
            assert_eq!(
                block_on(release_power_keep_awake(capability)).reason,
                PowerKeepAwakeReleaseReason::Ok,
            );
            assert!(!is_power_keep_awake_active(capability));
            assert_eq!(
                block_on(acquire_power_keep_awake(capability, None)).reason,
                PowerKeepAwakeAcquireReason::Ok,
            );
        }
        return keep_awake;
    }

    #[test]
    fn is_verified_by_main_on_the_creator_thread() {}
}

mod get_winit_host_screen_capabilities {
    use super::*;

    pub fn verify(host: &WinitHost, provider: &flight_host::ProviderRef) {
        let screen = get_winit_host_screen_capabilities(host);
        assert_leaf!(
            get_winit_host_screen_query_capability(host),
            screen.query,
            provider
        );
        assert!(screen.change.is_none() && screen.details.is_none());
        assert!(screen.permission_change.is_none());
    }

    #[test]
    fn is_verified_by_main_on_the_creator_thread() {}
}

mod get_winit_host_screen_display_mode_capability {
    use super::*;

    pub fn verify(host: &WinitHost) {
        let capability = get_winit_host_screen_display_mode_capability(host).unwrap();
        let mut screens = Vec::new();
        (get_winit_host_screen_query_capability(host)
            .unwrap()
            .get_screens)(&mut screens);
        let mut modes = Vec::new();
        let listed = flight_screen::get_screen_display_modes(&mut modes, capability, screens[0].id);
        assert_eq!(listed, !modes.is_empty());
        assert!(
            modes
                .iter()
                .all(|mode| mode.width > 0.0 && mode.height > 0.0)
        );
        assert!(!flight_screen::get_screen_display_modes(
            &mut modes, capability, 0.0
        ));
    }

    #[test]
    fn is_verified_by_main_on_the_creator_thread() {}
}

mod get_winit_host_screen_query_capability {
    use super::*;

    pub fn verify(host: &WinitHost) {
        let query = get_winit_host_screen_query_capability(host).unwrap();
        let mut screens = Vec::new();
        (query.get_screens)(&mut screens);
        assert!(!screens.is_empty());
        assert!(screens.iter().all(|screen| screen.width > 0.0
            && screen.scale_factor > 0.0
            && (screen.refresh_rate == -1.0 || screen.refresh_rate > 0.0)));
    }

    #[test]
    fn is_verified_by_main_on_the_creator_thread() {}
}

mod get_winit_host_shell_external_capability {
    use super::*;

    pub fn verify(host: &WinitHost) {
        let capability = get_winit_host_shell_external_capability(host);
        assert_eq!(
            futures::executor::block_on((capability.open)("https://invalid\0".to_string())).reason,
            flight_shell::ShellExternalReason::OperationFailed
        );
        let capability = capability.clone();
        assert_eq!(
            std::thread::spawn(move || {
                futures::executor::block_on((capability.open)("https://worker.test".to_string()))
                    .reason
            })
            .join()
            .unwrap(),
            flight_shell::ShellExternalReason::OperationFailed
        );
    }

    #[test]
    fn is_verified_by_main_on_the_creator_thread() {}
}

mod get_winit_host_surface_capabilities {
    use super::*;

    pub fn verify(host: &WinitHost, provider: &flight_host::ProviderRef) {
        let surface = get_winit_host_surface_capabilities(host);
        assert_leaf!(
            get_winit_host_surface_display_capability(host),
            surface.display,
            provider
        );
        assert_leaf!(
            get_winit_host_surface_resize_capability(host),
            surface.resize,
            provider
        );
    }

    #[test]
    fn is_verified_by_main_on_the_creator_thread() {}
}

mod get_winit_host_surface_display_capability {
    use super::*;

    // A display-size request resizes the window and reconfigures the live extent on X11 (Resized)
    // and Wayland (immediate size), and notifies resize subscribers.
    pub fn verify(host: &mut WinitHost) {
        let acquisition = acquire(host);
        let resized = Arc::new(Mutex::new(Vec::new()));
        let log = resized.clone();
        let geometry = get_winit_host_window_geometry_capability(host)
            .unwrap()
            .clone();
        // flight-app has no constructor for the resize target; its derived Default is the only one.
        let create_target: fn() -> flight_app::WindowResizeTargetHandle = Default::default;
        let target = Arc::new(std::sync::RwLock::new(create_target()));
        let release = (geometry.subscribe_resize.as_ref().unwrap())(
            &target,
            Arc::new(move |width, height, _scale| log.lock().unwrap().push((width, height))),
        );
        let display = get_winit_host_surface_display_capability(host)
            .unwrap()
            .clone();
        (display.set_display_size)(&create_winit_host_surface(host), 200.0, 150.0);
        pump_for(host, Duration::from_millis(400));
        assert_eq!(
            (
                (acquisition.surface.width)(),
                (acquisition.surface.height)()
            ),
            (200.0, 150.0)
        );
        assert_eq!(resized.lock().unwrap().last(), Some(&(200.0, 150.0)));
        release();
    }

    #[test]
    fn is_verified_by_main_on_the_creator_thread() {}
}

mod get_winit_host_surface_resize_capability {
    use super::*;

    // A zero backing size reports a zero live extent; a nonzero one restores it.
    pub fn verify(host: &mut WinitHost) {
        let acquisition = acquire(host);
        let resize = get_winit_host_surface_resize_capability(host)
            .unwrap()
            .clone();
        let surface = create_winit_host_surface(host);
        (resize.resize)(&surface, 0.0, 0.0);
        assert_eq!((acquisition.surface.width)(), 0.0);
        (resize.resize)(&surface, 200.0, 150.0);
        assert_eq!(
            (
                (acquisition.surface.width)(),
                (acquisition.surface.height)()
            ),
            (200.0, 150.0)
        );
        pump_for(host, Duration::from_millis(20));
    }

    #[test]
    fn is_verified_by_main_on_the_creator_thread() {}
}

mod get_winit_host_wgpu_capability {
    use super::*;

    pub fn verify(host: &WinitHost) {
        let wgpu = get_winit_host_wgpu_capability(host);
        assert!((wgpu.is_supported)());
        let acquisition = acquire(host);
        assert!(Arc::ptr_eq(
            &acquisition.device.handle,
            &get_winit_host_wgpu_device(host).unwrap().handle
        ));
        assert!(
            !acquisition.format.contains("srgb"),
            "{}",
            acquisition.format
        );
    }

    #[test]
    fn is_verified_by_main_on_the_creator_thread() {}
}

mod get_winit_host_wgpu_device {
    use super::*;

    pub fn verify(host: &WinitHost, provider: &flight_host::ProviderRef) {
        assert!(Arc::ptr_eq(
            provider,
            &get_winit_host_wgpu_device(host).unwrap().provider
        ));
        // The device carries every optional feature Flight gates on that the chosen adapter offers.
        let native = get_winit_host_wgpu_device(host)
            .unwrap()
            .handle
            .downcast_ref::<flight_render_wgpu::WgpuNativeDevice>()
            .unwrap();
        let name = get_winit_host_adapter_name(host);
        let instance = wgpu::Instance::new(wgpu::InstanceDescriptor::new_without_display_handle());
        let adapter = block_on(instance.enumerate_adapters(wgpu::Backends::all()))
            .into_iter()
            .find(|adapter| adapter.get_info().name == name)
            .unwrap();
        assert_eq!(
            native.device.features() & flight_render_wgpu::WGPU_OPTIONAL_FEATURES,
            flight_render_wgpu::get_wgpu_requested_features(&adapter)
        );
        assert_eq!(
            native.device.limits().max_immediate_size,
            adapter.limits().max_immediate_size
                * u32::from(adapter.features().contains(wgpu::Features::IMMEDIATES))
        );
    }

    #[test]
    fn is_verified_by_main_on_the_creator_thread() {}
}

mod get_winit_host_window_appearance_capability {
    use super::*;

    pub fn verify(host: &WinitHost) {
        let appearance = get_winit_host_window_appearance_capability(host).unwrap();
        assert!(appearance.set_icon.is_none());
        let window = flight_app::create_app_window();
        (appearance.set_title)(&window, TITLE);
        // A 2x2 opaque red icon; the platform keeps the previous icon if it refuses the size.
        let pixels = [255, 0, 0, 255].repeat(4);
        assert!(flight_app::set_window_icon_pixels(
            appearance, &window, 2, 2, &pixels
        ));
        assert!(!flight_app::set_window_icon_pixels(
            appearance,
            &window,
            2,
            2,
            &pixels[..15]
        ));
    }

    #[test]
    fn is_verified_by_main_on_the_creator_thread() {}
}

mod get_winit_host_window_attention_capability {
    use super::*;

    pub fn verify(host: &mut WinitHost) {
        let attention = get_winit_host_window_attention_capability(host)
            .unwrap()
            .clone();
        assert!(attention.flash_window_frame.is_none());
        let window = flight_app::create_app_window();
        (attention.request_attention)(&window, true);
        pump_for(host, Duration::from_millis(30));
        (attention.request_attention)(&window, false);
    }

    #[test]
    fn is_verified_by_main_on_the_creator_thread() {}
}

mod get_winit_host_window_capabilities {
    use super::*;

    pub fn verify(host: &WinitHost, provider: &flight_host::ProviderRef) {
        let window = get_winit_host_window_capabilities(host);
        assert_leaf!(
            get_winit_host_window_appearance_capability(host),
            window.appearance,
            provider
        );
        assert_leaf!(
            get_winit_host_window_attention_capability(host),
            window.attention,
            provider
        );
        assert_leaf!(
            get_winit_host_window_focus_capability(host),
            window.focus,
            provider
        );
        assert_leaf!(
            get_winit_host_window_fullscreen_capability(host),
            window.fullscreen,
            provider
        );
        assert_leaf!(
            get_winit_host_window_geometry_capability(host),
            window.geometry,
            provider
        );
        assert_leaf!(
            get_winit_host_window_lifecycle_capability(host),
            window.lifecycle,
            provider
        );
        assert_leaf!(
            get_winit_host_window_size_constraints_capability(host),
            window.size_constraints,
            provider
        );
        assert_leaf!(
            get_winit_host_window_state_capability(host),
            window.state,
            provider
        );
        assert_leaf!(
            get_winit_host_window_visibility_capability(host),
            window.visibility,
            provider
        );
        assert_leaf!(
            get_winit_host_window_z_order_capability(host),
            window.z_order,
            provider
        );
        assert!(window.attach.is_none());
        assert!(window.content_protection.is_none() && window.hierarchy.is_none());
        assert!(window.progress.is_none() && window.shadow.is_none() && window.shell.is_none());
    }

    #[test]
    fn is_verified_by_main_on_the_creator_thread() {}
}

mod get_winit_host_window_focus_capability {
    use super::*;

    pub fn verify(host: &WinitHost) {
        (get_winit_host_window_focus_capability(host).unwrap().focus)(
            &flight_app::create_app_window(),
        );
    }

    #[test]
    fn is_verified_by_main_on_the_creator_thread() {}
}

mod get_winit_host_window_fullscreen_capability {
    use super::*;

    pub fn verify(host: &mut WinitHost) {
        let fullscreen = get_winit_host_window_fullscreen_capability(host)
            .unwrap()
            .clone();
        let window = flight_app::create_app_window();
        (fullscreen.set_fullscreen)(&window, true);
        pump_for(host, Duration::from_millis(50));
        (fullscreen.set_fullscreen)(&window, false);
        pump_for(host, Duration::from_millis(50));
        let exclusive = fullscreen
            .set_exclusive_fullscreen
            .as_ref()
            .expect("exclusive fullscreen");
        // A mode no monitor lists is refused without touching the window.
        let mut unlisted = flight_screen::create_screen_mode();
        unlisted.width = 3.0;
        unlisted.height = 3.0;
        assert!(!exclusive(&window, 1.0, &unlisted));
        assert!(!exclusive(&window, 0.5, &unlisted));
    }

    #[test]
    fn is_verified_by_main_on_the_creator_thread() {}
}

mod get_winit_host_window_geometry_capability {
    use super::*;

    // `set_size` reaches the window and the live extent on both display servers.
    pub fn verify(host: &mut WinitHost) {
        let acquisition = acquire(host);
        let geometry = get_winit_host_window_geometry_capability(host)
            .unwrap()
            .clone();
        let window = flight_app::create_app_window();
        (geometry.set_size)(&window, 180.0, 140.0);
        pump_for(host, Duration::from_millis(400));
        let mut bounds = flight_app::WindowBounds {
            x: 0.0,
            y: 0.0,
            width: 0.0,
            height: 0.0,
        };
        (geometry.get_bounds)(&mut bounds, &window);
        assert_eq!((bounds.width, bounds.height), (180.0, 140.0));
        assert_eq!(
            (
                (acquisition.surface.width)(),
                (acquisition.surface.height)()
            ),
            (180.0, 140.0)
        );
        let release = (geometry.subscribe_move.as_ref().unwrap())(Arc::new(|_, _| {}));
        release();
    }

    #[test]
    fn is_verified_by_main_on_the_creator_thread() {}
}

mod get_winit_host_window_handle {
    use super::*;
    use winit::raw_window_handle::{HasWindowHandle, RawWindowHandle};

    // On X11 the lent window is the X window the server knows by the host window's title.
    pub fn verify(host: &WinitHost) {
        let raw = get_winit_host_window_handle(host)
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
            panic!("an X11 winit window lends an Xlib window, got {raw:?}");
        };
        let Ok(found) = Command::new("xdotool")
            .args(["search", "--name", &format!("^{TITLE}$")])
            .output()
        else {
            eprintln!("SKIP winit raw window id check: xdotool is unavailable");
            return;
        };
        let ids: Vec<u64> = String::from_utf8_lossy(&found.stdout)
            .lines()
            .filter_map(|line| line.trim().parse().ok())
            .collect();
        assert!(
            ids.contains(&u64::from(window.window)),
            "lent X window {} is not the window titled {TITLE}: {ids:?}",
            window.window
        );
    }

    #[test]
    fn is_verified_by_main_on_the_creator_thread() {}
}

mod get_winit_host_window_lifecycle_capability {
    use super::*;

    pub fn verify(host: &mut WinitHost) {
        let lifecycle = get_winit_host_window_lifecycle_capability(host)
            .unwrap()
            .clone();
        let release =
            (lifecycle.subscribe_close.as_ref().unwrap())(Arc::new(|| false), Arc::new(|| {}));
        release();
        let window = flight_app::create_app_window();
        {
            let mut guard = window.write().unwrap();
            guard.title = TITLE.to_string();
            guard.x = 40.0;
            guard.y = 30.0;
            guard.width = 160.0;
            guard.height = 120.0;
            guard.visible = true;
        }
        let options = flight_app::WindowOptions {
            title: None,
            x: Some(40.0),
            y: Some(30.0),
            width: None,
            height: None,
            resizable: None,
            always_on_top: None,
            fullscreen: None,
            minimized: None,
            maximized: None,
            visible: None,
            min_width: None,
            min_height: None,
            max_width: None,
            max_height: None,
            center: None,
            frame: None,
            transparent: None,
        };
        assert!((lifecycle.open)(&window, &options));
        pump_for(host, Duration::from_millis(100));
        // Only X11 lets a client place its own window; Wayland reports no position.
        if std::env::var_os("WAYLAND_DISPLAY").is_none() {
            let mut bounds = flight_app::contract::create_window_bounds();
            let geometry = get_winit_host_window_geometry_capability(host)
                .unwrap()
                .clone();
            (geometry.get_bounds)(&mut bounds, &window);
            assert_eq!((bounds.x, bounds.y), (40.0, 30.0));
        }
    }

    #[test]
    fn is_verified_by_main_on_the_creator_thread() {}
}

mod get_winit_host_window_size_constraints_capability {
    use super::*;

    pub fn verify(host: &WinitHost) {
        let constraints = get_winit_host_window_size_constraints_capability(host).unwrap();
        let window = flight_app::create_app_window();
        (constraints.set_minimum_size)(&window, 50.0, 40.0);
        (constraints.set_maximum_size)(&window, 4000.0, 3000.0);
        (constraints.set_resizable.as_ref().unwrap())(&window, true);
    }

    #[test]
    fn is_verified_by_main_on_the_creator_thread() {}
}

mod get_winit_host_window_state_capability {
    use super::*;

    pub fn verify(host: &mut WinitHost) {
        let state = get_winit_host_window_state_capability(host)
            .unwrap()
            .clone();
        let window = flight_app::create_app_window();
        let reports = Arc::new(Mutex::new(Vec::new()));
        let received = reports.clone();
        let release = (state.subscribe_state.as_ref().expect("state reports"))(Arc::new(
            move |minimized, maximized| received.lock().unwrap().push((minimized, maximized)),
        ));
        (state.maximize)(&window);
        pump_for(host, Duration::from_millis(60));
        (state.restore)(&window);
        pump_for(host, Duration::from_millis(60));
        release();
        // A display server without a window manager may not maximize; when it does, the restore is
        // reported too, and every report is a change.
        let reports = reports.lock().unwrap().clone();
        assert!(reports.windows(2).all(|pair| pair[0] != pair[1]));
        if reports.contains(&(false, true)) {
            assert_eq!(reports.last(), Some(&(false, false)));
        }
        verify_window_manager_minimize(host, &state);
    }

    // Under an EWMH window manager on X11, a minimize and a restore made by the window manager,
    // not by Flight, each reach the subscription exactly once, also while another window holds
    // focus. Without a window manager nothing can minimize the window, so this is skipped.
    fn verify_window_manager_minimize(
        host: &mut WinitHost,
        state: &flight_app::HostWindowStateCapability,
    ) {
        if std::env::var_os("WAYLAND_DISPLAY").is_some() {
            return;
        }
        let has_window_manager = Command::new("xdotool")
            .arg("get_num_desktops")
            .output()
            .is_ok_and(|output| output.status.success());
        if !has_window_manager {
            eprintln!("SKIP winit window-manager minimize: no EWMH window manager");
            return;
        }
        let found = Command::new("xdotool")
            .args(["search", "--name", &format!("^{TITLE}$")])
            .output()
            .unwrap();
        let id = String::from_utf8_lossy(&found.stdout)
            .lines()
            .next()
            .expect("the host window is mapped")
            .trim()
            .to_string();
        let xdotool = |args: &[&str]| {
            let status = Command::new("xdotool").args(args).status().unwrap();
            assert!(status.success(), "xdotool {args:?}");
        };
        // Another window takes focus first, so the minimize is not also a focus change.
        let mut other = Command::new("xlogo").spawn().ok();
        if other.is_some() {
            xdotool(&[
                "search",
                "--sync",
                "--name",
                "^xlogo$",
                "windowactivate",
                "--sync",
            ]);
        }
        pump_for(host, Duration::from_millis(200));
        let reports = Arc::new(Mutex::new(Vec::new()));
        let received = reports.clone();
        let release = (state.subscribe_state.as_ref().expect("state reports"))(Arc::new(
            move |minimized, maximized| received.lock().unwrap().push((minimized, maximized)),
        ));
        xdotool(&["windowminimize", "--sync", &id]);
        pump_for(host, Duration::from_millis(300));
        assert_eq!(*reports.lock().unwrap(), [(true, false)]);
        xdotool(&["windowactivate", "--sync", &id]);
        pump_for(host, Duration::from_millis(300));
        assert_eq!(*reports.lock().unwrap(), [(true, false), (false, false)]);
        release();
        if let Some(other) = other.as_mut() {
            let _ = other.kill();
            let _ = other.wait();
        }
    }

    #[test]
    fn is_verified_by_main_on_the_creator_thread() {}
}

mod get_winit_host_window_visibility_capability {
    use super::*;

    pub fn verify(host: &mut WinitHost) {
        let visibility = get_winit_host_window_visibility_capability(host)
            .unwrap()
            .clone();
        let window = flight_app::create_app_window();
        (visibility.hide)(&window);
        pump_for(host, Duration::from_millis(100));
        if let Some(visible) = visible_x11_windows() {
            assert_eq!(visible, 0);
        }
        (visibility.show)(&window);
        pump_for(host, Duration::from_millis(100));
        if let Some(visible) = visible_x11_windows() {
            assert_eq!(visible, 1);
        }
        let reports = Arc::new(Mutex::new(Vec::new()));
        let received = reports.clone();
        let release = (visibility
            .subscribe_visibility
            .as_ref()
            .expect("visibility reports"))(Arc::new(move |visible| {
            received.lock().unwrap().push(visible)
        }));
        (visibility.show)(&window);
        (visibility.hide)(&window);
        (visibility.show)(&window);
        pump_for(host, Duration::from_millis(100));
        release();
        (visibility.hide)(&window);
        (visibility.show)(&window);
        // A repeated show is not a change; a released listener hears nothing.
        assert_eq!(*reports.lock().unwrap(), [false, true]);
        verify_expose(host, &visibility);
    }

    // A redraw the host requested for a frame is not an exposure; mapping the window again on X11
    // is, and a released listener hears neither.
    fn verify_expose(
        host: &mut WinitHost,
        visibility: &flight_app::HostWindowVisibilityCapability,
    ) {
        let window = flight_app::create_app_window();
        pump_for(host, Duration::from_millis(100));
        let exposures = Arc::new(AtomicU32::new(0));
        let counted = exposures.clone();
        let release = (visibility
            .subscribe_expose
            .as_ref()
            .expect("expose reports"))(Arc::new(move || {
            counted.fetch_add(1, Ordering::AcqRel);
        }));
        let app_loop = get_winit_host_app_loop_capability(host).clone();
        let frames = Arc::new(AtomicU32::new(0));
        let fired = frames.clone();
        (app_loop.request_frame)(Arc::new(move |_| {
            fired.fetch_add(1, Ordering::AcqRel);
        }));
        pump_for(host, Duration::from_millis(100));
        assert_eq!(frames.load(Ordering::Acquire), 1);
        assert_eq!(exposures.load(Ordering::Acquire), 0);
        if std::env::var_os("WAYLAND_DISPLAY").is_none() {
            (visibility.hide)(&window);
            pump_for(host, Duration::from_millis(100));
            (visibility.show)(&window);
            pump_for(host, Duration::from_millis(200));
            assert!(exposures.load(Ordering::Acquire) >= 1);
        }
        release();
        let heard = exposures.load(Ordering::Acquire);
        (visibility.hide)(&window);
        pump_for(host, Duration::from_millis(100));
        (visibility.show)(&window);
        pump_for(host, Duration::from_millis(200));
        assert_eq!(exposures.load(Ordering::Acquire), heard);
    }

    #[test]
    fn is_verified_by_main_on_the_creator_thread() {}
}

mod get_winit_host_window_z_order_capability {
    use super::*;

    pub fn verify(host: &WinitHost) {
        let z_order = get_winit_host_window_z_order_capability(host).unwrap();
        let window = flight_app::create_app_window();
        (z_order.set_always_on_top)(&window, true);
        (z_order.set_always_on_top)(&window, false);
    }

    #[test]
    fn is_verified_by_main_on_the_creator_thread() {}
}

mod is_winit_host_software_adapter {
    use super::*;

    pub fn verify(host: &WinitHost) {
        // Mesa's llvmpipe and lavapipe name themselves; every other adapter here is hardware.
        let name = get_winit_host_adapter_name(host).to_lowercase();
        let named_software = name.contains("llvmpipe") || name.contains("lavapipe");
        if named_software {
            assert!(is_winit_host_software_adapter(host));
        }
    }

    #[test]
    fn is_verified_by_main_on_the_creator_thread() {}
}

mod pump_winit_host {
    use super::*;

    pub fn verify(host: &mut WinitHost) {
        assert_eq!(
            pump_winit_host(host).expect("pump host"),
            WinitPumpStatus::Continue
        );
    }

    #[test]
    fn is_verified_by_main_on_the_creator_thread() {}
}

mod read_winit_host_presented_frame {
    use super::*;

    pub fn verify(host: &WinitHost) {
        // Capture is armed but nothing has been presented: with no copy to map, even a zero timeout
        // (wait indefinitely) returns at once.
        assert!(read_winit_host_presented_frame(host, 0).is_none());
    }

    #[test]
    fn is_verified_by_main_on_the_creator_thread() {}
}

mod run_winit_host {
    use super::*;

    // The blocking loop calls the frame function until it returns false and fires scheduled frames;
    // afterwards the loop is consumed, so pump is Unavailable and a second run fails typed.
    pub fn verify(host: &mut WinitHost) {
        let app_loop = get_winit_host_app_loop_capability(host).clone();
        let fired = Arc::new(AtomicU32::new(0));
        let counter = fired.clone();
        let _ = (app_loop.request_frame)(Arc::new(move |_| {
            counter.fetch_add(1, Ordering::AcqRel);
        }));
        let frames = Arc::new(AtomicU32::new(0));
        let frame_counter = frames.clone();
        run_winit_host(host, move |_time| {
            frame_counter.fetch_add(1, Ordering::AcqRel) + 1 < 5
        })
        .expect("run host");
        assert_eq!(frames.load(Ordering::Acquire), 5);
        assert_eq!(fired.load(Ordering::Acquire), 1);
        assert_eq!(
            pump_winit_host(host).expect("pump after run"),
            WinitPumpStatus::Unavailable
        );
        let again = run_winit_host(host, |_| false).expect_err("loop consumed");
        assert_eq!(again.kind, WinitHostFailureKind::RunLoop);
        if let Some(visible) = visible_x11_windows() {
            assert_eq!(visible, 0, "the run loop released the window as it exited");
        }
    }

    #[test]
    fn is_verified_by_main_on_the_creator_thread() {}
}
