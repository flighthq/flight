//! Two GL windows share one SDL event loop: a window event reaches only the window it names, one
//! window closes and is destroyed while the other keeps pumping and rendering, and the loop may be
//! released before its last window.

use flight_host_sdl::*;
use flight_render::{RenderProxies2D, RenderTargetClear};
use flight_render_gl::{
    GlRenderState, begin_gl_render_pass, create_gl_context, create_gl_context_state,
    create_gl_render_state, create_gl_screen_render_target, destroy_gl_render_state,
    end_gl_render_pass,
};
use glow::{HasContext, PixelPackData};

const WIDTH: u32 = 64;
const HEIGHT: u32 = 48;

fn display_available() -> bool {
    return std::env::var_os("DISPLAY").is_some() || std::env::var_os("WAYLAND_DISPLAY").is_some();
}

fn main() {
    if !display_available() {
        eprintln!("SKIP SDL event loop: no DISPLAY or WAYLAND_DISPLAY");
        return;
    }

    let event_loop = create_sdl_event_loop().unwrap_or_else(|failure| panic!("{failure}"));
    let second = match create_sdl_event_loop() {
        Ok(_) => panic!("a second SDL event loop must be refused"),
        Err(failure) => failure,
    };
    assert_eq!(second.kind, SdlHostFailureKind::Sdl);
    assert!(
        create_sdl_host(&window_options("Flight SDL single")).is_err(),
        "a single-call host must not claim SDL while a shared loop is live"
    );

    let mut options = window_options("Flight SDL first");
    options.transparent = true;
    let hint = "SDL_VIDEO_X11_NET_WM_BYPASS_COMPOSITOR";
    let previous = sdl3::hint::get(hint);
    let mut first = create_sdl_event_loop_host(&event_loop, &options)
        .unwrap_or_else(|failure| panic!("{failure}"));
    assert_eq!(sdl3::hint::get(hint), previous);
    assert!(!first.shares_gl_objects());
    let mut second_options = window_options("Flight SDL second");
    assert!(second_options.gl_share_with.is_none());
    second_options.gl_share_with = Some(first.gl_share_source().expect("live GL source"));
    let mut second = create_sdl_event_loop_host(&event_loop, &second_options)
        .unwrap_or_else(|failure| panic!("{failure}"));
    assert!(is_sdl_host_transparent(&first));
    assert!(!is_sdl_host_transparent(&second));
    assert_eq!(render_frames(&mut first, [0.0, 0.0, 0.0, 0.4])[3], 102);
    use flight_host_sdl::desktop::{DesktopFeature, DesktopWindow};
    assert!(first.supports_desktop_feature(DesktopFeature::DisplayScale));
    assert!(first.desktop_metrics().unwrap().display_scale > 0.0);
    if std::env::var("FLIGHT_X11_WM_TEST").as_deref() == Ok("1") {
        let app_window = flight_app::create_app_window();
        let capability = get_sdl_host_window_fullscreen_capability(&first).unwrap();
        for enabled in [true, false] {
            (capability.set_fullscreen)(&app_window, enabled);
            assert_eq!(first.desktop_fullscreen(), Some(enabled));
            assert_eq!(
                capability.is_fullscreen.as_ref().unwrap()(&app_window),
                Some(enabled)
            );
        }
    }
    let first_id = sdl_window_id("Flight SDL first");
    let second_id = sdl_window_id("Flight SDL second");
    assert_ne!(first_id, second_id);
    for host in [&mut first, &mut second] {
        assert_eq!(pump(host), SdlPumpStatus::Continue);
    }

    verify_drop_parts(&mut first, &mut second, first_id);

    // The second window drains SDL's queue first, yet the close request names the first window,
    // so only the first window sees it.
    push_close_request(first_id);
    assert_eq!(pump(&mut second), SdlPumpStatus::Continue);
    assert!(matches!(pump(&mut first), SdlPumpStatus::Exit(_)));
    assert_eq!(pump(&mut second), SdlPumpStatus::Continue);

    destroy_sdl_host(first).expect("destroy the closed window while the other stays live");

    // The surviving window keeps pumping and presenting known pixels, before and after the caller
    // releases the shared loop.
    assert_eq!(
        render_frames(&mut second, [0.2, 0.8, 0.4, 1.0]),
        [51, 204, 102, 255]
    );
    destroy_sdl_event_loop(event_loop).expect("release the shared loop before its last window");
    assert!(
        create_sdl_event_loop().is_err(),
        "SDL stays owned while a window of the released loop is live"
    );
    assert_eq!(
        render_frames(&mut second, [0.2, 0.4, 0.8, 1.0]),
        [51, 102, 204, 255]
    );

    // A close request for the destroyed window's id reaches nobody.
    push_close_request(first_id);
    assert_eq!(pump(&mut second), SdlPumpStatus::Continue);
    push_close_request(second_id);
    assert!(matches!(pump(&mut second), SdlPumpStatus::Exit(_)));
    destroy_sdl_host(second).expect("destroy the last window");

    let single = create_sdl_host(&window_options("Flight SDL single"))
        .expect("SDL is free again once the loop and all of its windows are gone");
    destroy_sdl_host(single).expect("destroy the single-call host");
    println!("flight-host-sdl event loop: ok");
}

fn pump(host: &mut SdlHost) -> SdlPumpStatus {
    return pump_sdl_host(host).unwrap_or_else(|failure| panic!("{failure}"));
}

// Clears the window to `color` over several pumped and presented frames, then reads back the
// centre pixel of its default framebuffer.
fn render_frames(host: &mut SdlHost, color: [f32; 4]) -> [u8; 4] {
    make_sdl_host_gl_context_current(host).expect("make the window's GL context current");
    let surface = create_sdl_host_surface(host);
    let context = (get_sdl_host_gl_capability(host)
        .expect("GL capability")
        .acquire)(&surface, None)
    .expect("lend the window's GL context");
    // SAFETY: the host made this exact native context current on this creator thread.
    let gl = unsafe { create_gl_context(&context) }.expect("create glow context");
    let context_state = create_gl_context_state(gl.clone()).expect("create GL context state");
    let mut render_state: GlRenderState = create_gl_render_state(context_state, None);
    let screen = create_gl_screen_render_target(gl.clone(), WIDTH, HEIGHT);
    let clear = RenderTargetClear {
        color: Some(color),
        colors: None,
        depth: Some(1.0),
        stencil: None,
    };
    let mut pixel = [0_u8; 4];
    for _ in 0..3 {
        assert_eq!(pump(host), SdlPumpStatus::Continue);
        let pass = begin_gl_render_pass(&render_state, &screen, Some(&clear), None)
            .expect("begin screen render pass");
        end_gl_render_pass(&render_state, &pass).expect("end screen render pass");
        // SAFETY: framebuffer zero is this window's back buffer on its current context.
        unsafe {
            gl.bind_framebuffer(glow::READ_FRAMEBUFFER, None);
            gl.read_pixels(
                (WIDTH / 2) as i32,
                (HEIGHT / 2) as i32,
                1,
                1,
                glow::RGBA,
                glow::UNSIGNED_BYTE,
                PixelPackData::Slice(Some(&mut pixel)),
            );
        }
        // SAFETY: framebuffer zero must be bound before the SDL window swap, notably on macOS.
        unsafe { gl.bind_framebuffer(glow::DRAW_FRAMEBUFFER, None) };
        present_sdl_host_gl(host).expect("present the window");
    }
    let mut proxies = RenderProxies2D::<GlRenderState>::default();
    destroy_gl_render_state(&mut render_state, &mut proxies);
    return pixel;
}

fn push_close_request(window_id: u32) {
    // SAFETY: SDL is initialized by the live loop's windows on this thread, and the event is a
    // zeroed SDL_Event with its window-event members filled in.
    unsafe {
        let mut event: sdl3::sys::events::SDL_Event = std::mem::zeroed();
        event.window.r#type = sdl3::sys::events::SDL_EVENT_WINDOW_CLOSE_REQUESTED;
        event.window.windowID = sdl3::sys::video::SDL_WindowID(window_id);
        assert!(sdl3::sys::events::SDL_PushEvent(&mut event));
    }
}

fn sdl_window_id(title: &str) -> u32 {
    // SAFETY: SDL owns the returned window array until it is freed with SDL_free below.
    unsafe {
        let mut count = 0;
        let windows = sdl3::sys::video::SDL_GetWindows(&mut count);
        assert!(!windows.is_null());
        let mut found = 0;
        for index in 0..count as usize {
            let window = *windows.add(index);
            let name = std::ffi::CStr::from_ptr(sdl3::sys::video::SDL_GetWindowTitle(window));
            if name.to_str() == Ok(title) {
                found = sdl3::sys::video::SDL_GetWindowID(window).0;
            }
        }
        sdl3::sys::stdinc::SDL_free(windows.cast());
        assert_ne!(found, 0, "no SDL window titled {title}");
        return found;
    }
}

fn window_options(title: &str) -> SdlHostOptions {
    return create_sdl_host_options(
        title,
        f64::from(WIDTH),
        f64::from(HEIGHT),
        true,
        SdlHostRenderBackend::Gl,
    );
}

fn verify_drop_parts(first: &mut SdlHost, second: &mut SdlHost, first_id: u32) {
    use flight_host_sdl::desktop::{DesktopFeature, DesktopWindow, DropPart};
    use sdl3::sys::events::*;
    use std::{cell::RefCell, rc::Rc};

    fn push(kind: SDL_EventType, window: u32, data: &'static std::ffi::CStr) {
        let mut event = SDL_Event {
            drop: SDL_DropEvent {
                r#type: kind,
                windowID: sdl3::sys::video::SDL_WindowID(window),
                data: data.as_ptr(),
                ..Default::default()
            },
        };
        // SAFETY: SDL copies the event and the payload has static lifetime.
        assert!(unsafe { SDL_PushEvent(&mut event) });
    }

    let listen = |host: &mut SdlHost| {
        assert!(host.supports_desktop_feature(DesktopFeature::DropFile));
        assert!(host.supports_desktop_feature(DesktopFeature::DropText));
        let parts = Rc::new(RefCell::new(Vec::new()));
        let out = parts.clone();
        assert!(host.set_drop_listener(Some(Box::new(move |id, part| {
            let value = match part {
                DropPart::Begin => "begin".to_owned(),
                DropPart::File(path) => format!("file:{path}"),
                DropPart::Text(text) => format!("text:{text}"),
                DropPart::Complete => "complete".to_owned(),
            };
            out.borrow_mut().push((id, value));
        }))));
        parts
    };
    let files = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
    let paths = files.clone();
    let release = (get_sdl_host_input_drop_file_capability(second).subscribe)(
        &get_sdl_host_pointer_lock_target(second).read().unwrap(),
        std::sync::Arc::new(move |path| paths.lock().unwrap().push(path.to_owned())),
    );
    let a = listen(first);
    let b = listen(second);
    push(SDL_EVENT_DROP_BEGIN, first_id, c"");
    push(SDL_EVENT_DROP_FILE, first_id, c"/a");
    push(SDL_EVENT_DROP_BEGIN, 0, c"");
    assert_eq!(pump(second), SdlPumpStatus::Continue);
    assert_eq!(pump(first), SdlPumpStatus::Continue);
    push(SDL_EVENT_DROP_TEXT, first_id, c"héllo");
    push(SDL_EVENT_DROP_FILE, 0, c"/b");
    push(SDL_EVENT_DROP_FILE, first_id, c"/c");
    push(SDL_EVENT_DROP_COMPLETE, first_id, c"");
    push(SDL_EVENT_DROP_TEXT, 0, c"shared");
    push(SDL_EVENT_DROP_COMPLETE, 0, c"");
    assert_eq!(pump(first), SdlPumpStatus::Continue);
    assert_eq!(pump(second), SdlPumpStatus::Continue);
    let local = a.borrow()[0].0;
    let shared = b.borrow()[0].0;
    assert_ne!(local, shared);
    assert_ne!(local, 0);
    assert_ne!(shared, 0);
    assert_eq!(
        *a.borrow(),
        [
            (local, "begin".into()),
            (local, "file:/a".into()),
            (shared, "begin".into()),
            (local, "text:héllo".into()),
            (shared, "file:/b".into()),
            (local, "file:/c".into()),
            (local, "complete".into()),
            (shared, "text:shared".into()),
            (shared, "complete".into()),
        ]
    );
    assert_eq!(
        *b.borrow(),
        [
            (shared, "begin".into()),
            (shared, "file:/b".into()),
            (shared, "text:shared".into()),
            (shared, "complete".into())
        ]
    );
    assert!(first.set_drop_listener(None));
    assert!(second.set_drop_listener(None));
    push(SDL_EVENT_DROP_FILE, 0, c"/after");
    assert_eq!(pump(first), SdlPumpStatus::Continue);
    assert_eq!(pump(second), SdlPumpStatus::Continue);
    assert_eq!(*files.lock().unwrap(), ["/b", "/after"]);
    release();
    assert_eq!(a.borrow().len(), 9);
    assert_eq!(b.borrow().len(), 4);
}
