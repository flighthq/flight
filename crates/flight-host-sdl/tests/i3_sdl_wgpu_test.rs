use std::sync::Arc;

use flight_host_sdl::*;
use flight_render::RenderTargetClear;
use flight_render_wgpu::{
    WgpuRenderTarget, begin_wgpu_render_pass, create_bitmap_from_wgpu_screen_render_target,
    create_wgpu_acquisition, create_wgpu_render_state, enable_wgpu_screen_render_target_capture,
    end_wgpu_render_pass,
};

fn display_available() -> bool {
    return std::env::var_os("DISPLAY").is_some() || std::env::var_os("WAYLAND_DISPLAY").is_some();
}

fn main() {
    if !display_available() {
        eprintln!("SKIP I3 SDL wgpu: no DISPLAY or WAYLAND_DISPLAY");
        return;
    }

    let mut host = create_sdl_host(&create_sdl_host_options(
        "Flight I3 SDL wgpu",
        320.0,
        240.0,
        true,
        SdlHostRenderBackend::Wgpu,
    ))
    .unwrap_or_else(|failure| panic!("{failure}"));
    assert!(
        !is_sdl_host_gl_context_current(&host),
        "a wgpu host never reports a current GL context"
    );
    let host_wgpu = get_sdl_host_wgpu_capability(&host)
        .expect("selected wgpu capability")
        .clone();
    let device = get_sdl_host_wgpu_device(&host)
        .expect("selected wgpu device")
        .clone();
    // The device carries every optional feature Flight gates on that the chosen adapter offers. The
    // host exposes no adapter name, so one of the machine's adapters must account for the device.
    let native = device
        .handle
        .downcast_ref::<flight_render_wgpu::WgpuNativeDevice>()
        .unwrap();
    let instance = wgpu::Instance::new(wgpu::InstanceDescriptor::new_without_display_handle());
    let adapters = futures::executor::block_on(instance.enumerate_adapters(wgpu::Backends::all()));
    assert!(
        adapters.iter().any(|adapter| {
            let immediate = adapter.limits().max_immediate_size
                * u32::from(adapter.features().contains(wgpu::Features::IMMEDIATES));
            return native.device.features() & flight_render_wgpu::WGPU_OPTIONAL_FEATURES
                == flight_render_wgpu::get_wgpu_requested_features(adapter)
                && native.device.limits().max_immediate_size == immediate;
        }),
        "the SDL device lacks an optional feature its adapter offers"
    );
    let surface = create_sdl_host_surface(&host);
    let acquisition =
        futures::executor::block_on(create_wgpu_acquisition(&host_wgpu, &surface, None))
            .expect("host acquisition");
    assert!(Arc::ptr_eq(&acquisition.device.handle, &device.handle));

    let mut render_state = create_wgpu_render_state(&device, None);
    let cached = get_sdl_host_render_target(&host).unwrap();
    assert!(std::ptr::eq(
        cached,
        get_sdl_host_render_target(&host).unwrap()
    ));
    let target = cached.clone();
    let WgpuRenderTarget::Screen(screen) = target.clone() else {
        panic!("expected the window screen target");
    };
    assert_eq!(
        flight_render_wgpu::get_wgpu_texture_format_name(screen.read().unwrap().format),
        acquisition.format.as_str(),
    );
    let clear = RenderTargetClear {
        color: Some([0.08, 0.32, 0.72, 1.0]),
        colors: None,
        depth: Some(1.0),
        stencil: None,
    };

    for _ in 0..4 {
        assert_eq!(
            pump_sdl_host(&mut host).expect("pump"),
            SdlPumpStatus::Continue
        );
        end_wgpu_render_pass(begin_wgpu_render_pass(
            &mut render_state,
            &target,
            Some(&clear),
        ));
    }

    let display = get_sdl_host_surface_display_capability(&host)
        .expect("display capability")
        .clone();
    (display.set_display_size)(&surface, 200.0, 150.0);
    for _ in 0..20 {
        pump_sdl_host(&mut host).expect("real resize event pump");
        if (
            (acquisition.surface.width)(),
            (acquisition.surface.height)(),
        ) == (200.0, 150.0)
        {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(10));
    }
    assert_eq!((acquisition.surface.width)(), 200.0);
    assert_eq!((acquisition.surface.height)(), 150.0);
    let native_context = acquisition
        .context
        .handle
        .downcast_ref::<Arc<dyn flight_render_wgpu::WgpuCanvasContext>>()
        .expect("native wgpu canvas context")
        .clone();
    let worker_context = Arc::clone(&native_context);
    assert!(
        std::thread::spawn(move || {
            matches!(
                worker_context.get_current_texture(),
                Err(flight_render_wgpu::WgpuCanvasFrameError::Lost)
            )
        })
        .join()
        .unwrap()
    );
    let resized_frame = native_context
        .get_current_texture()
        .expect("first frame after host-driven resize is configured");
    assert_eq!(
        (
            resized_frame.texture.width(),
            resized_frame.texture.height()
        ),
        (200, 150)
    );
    assert!(is_sdl_host_wgpu_frame_open(&host));
    std::thread::spawn(move || drop(resized_frame))
        .join()
        .unwrap();
    assert!(!is_sdl_host_wgpu_frame_open(&host));

    // Exercise the activity events on a desktop adapter. No mobile runtime is assumed.
    for kind in [
        sdl3::sys::events::SDL_EVENT_WILL_ENTER_BACKGROUND,
        sdl3::sys::events::SDL_EVENT_DID_ENTER_BACKGROUND,
        sdl3::sys::events::SDL_EVENT_WILL_ENTER_FOREGROUND,
        sdl3::sys::events::SDL_EVENT_DID_ENTER_FOREGROUND,
    ] {
        // SAFETY: the live SDL host owns this thread. Lifecycle events have no payload.
        unsafe {
            let mut event: sdl3::sys::events::SDL_Event = std::mem::zeroed();
            event.window.r#type = kind;
            assert!(sdl3::sys::events::SDL_PushEvent(&mut event));
        }
        pump_sdl_host(&mut host).expect("activity event");
        if kind != sdl3::sys::events::SDL_EVENT_DID_ENTER_FOREGROUND {
            assert_eq!(
                (get_sdl_host_lifecycle_capability(&host).get_state)(),
                flight_lifecycle::AppLifecycleState::Background
            );
            assert!(matches!(
                native_context.get_current_texture(),
                Err(flight_render_wgpu::WgpuCanvasFrameError::Lost)
            ));
        }
    }
    assert_eq!(
        (get_sdl_host_lifecycle_capability(&host).get_state)(),
        flight_lifecycle::AppLifecycleState::Active
    );
    assert!(Arc::ptr_eq(
        &get_sdl_host_wgpu_device(&host).unwrap().handle,
        &device.handle
    ));
    drop(
        native_context
            .get_current_texture()
            .expect("rebound SDL surface"),
    );

    enable_wgpu_screen_render_target_capture(&mut screen.write().unwrap());
    end_wgpu_render_pass(begin_wgpu_render_pass(
        &mut render_state,
        &target,
        Some(&clear),
    ));
    let bitmap = futures::executor::block_on(create_bitmap_from_wgpu_screen_render_target(
        &screen,
        Some(5_000),
    ))
    .expect("bounded screen capture");
    assert_eq!((bitmap.width, bitmap.height), (200, 150));
    assert!(bitmap.data.iter().any(|channel| *channel != 0));
    assert!(
        bitmap
            .data
            .as_chunks::<4>()
            .0
            .iter()
            .any(|pixel| { pixel[0] > 10 && pixel[1] > 50 && pixel[2] > 120 && pixel[3] == 255 })
    );

    let weak = Arc::downgrade(&screen);
    drop(target);
    drop(screen);
    drop(render_state);
    drop(acquisition);
    destroy_sdl_host(host).expect("destroy on creator thread");
    assert!(weak.upgrade().is_none());
}
