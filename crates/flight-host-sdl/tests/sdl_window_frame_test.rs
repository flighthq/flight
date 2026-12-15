//! Native chrome follows Flight's frame option on a real SDL window: host options open it
//! borderless, `open_window` with `frame: Some(true)` restores the border, and `set_window_frame`
//! removes it again on the next pump.

use flight_app::{WindowOptions, create_app_window, open_window, set_window_frame};
use flight_host_sdl::*;

fn main() {
    if std::env::var_os("DISPLAY").is_none() && std::env::var_os("WAYLAND_DISPLAY").is_none() {
        eprintln!("SKIP SDL window frame: no DISPLAY or WAYLAND_DISPLAY");
        return;
    }

    let mut options = create_sdl_host_options(
        "Flight SDL frame",
        64.0,
        48.0,
        true,
        SdlHostRenderBackend::Gl,
    );
    assert!(
        options.frame,
        "SDL host options open with native chrome by default"
    );
    options.frame = false;
    let mut host = create_sdl_host(&options).unwrap_or_else(|failure| panic!("{failure}"));
    pump(&mut host);
    assert!(
        is_borderless(),
        "frame: false host options open a borderless window"
    );

    let appearance = get_sdl_host_window_appearance_capability(&host)
        .expect("appearance capability")
        .clone();
    let lifecycle = get_sdl_host_window_lifecycle_capability(&host)
        .expect("lifecycle capability")
        .clone();
    let geometry = get_sdl_host_window_geometry_capability(&host)
        .expect("geometry capability")
        .clone();
    let win = create_app_window();
    let opened = WindowOptions {
        frame: Some(true),
        ..WindowOptions::default()
    };
    assert!(open_window(&lifecycle, &geometry, &win, Some(&opened)));
    pump(&mut host);
    assert!(
        !is_borderless(),
        "open_window with frame: Some(true) restores the border"
    );

    set_window_frame(&appearance, &win, false);
    assert!(!win.read().unwrap().frame);
    pump(&mut host);
    assert!(
        is_borderless(),
        "set_window_frame(false) removes the border"
    );

    set_window_frame(&appearance, &win, true);
    pump(&mut host);
    assert!(
        !is_borderless(),
        "set_window_frame(true) restores the border"
    );

    destroy_sdl_host(host).expect("destroy the SDL host");
    println!("flight-host-sdl window frame: ok");
}

fn is_borderless() -> bool {
    let mut count = 0;
    // SAFETY: SDL owns the live host window; SDL_GetWindows returns an SDL-allocated pointer array.
    let windows = unsafe { sdl3::sys::video::SDL_GetWindows(&mut count) };
    assert_eq!(count, 1);
    assert!(!windows.is_null());
    // SAFETY: `count == 1`, so the first returned pointer is initialized and remains SDL-owned.
    let flags = unsafe { sdl3::sys::video::SDL_GetWindowFlags(*windows) };
    // SAFETY: SDL_GetWindows documents this pointer array must be released with SDL_free.
    unsafe { sdl3::sys::stdinc::SDL_free(windows.cast()) };
    return flags & sdl3::sys::video::SDL_WINDOW_BORDERLESS != 0;
}

fn pump(host: &mut SdlHost) {
    let status = pump_sdl_host(host).unwrap_or_else(|failure| panic!("{failure}"));
    assert_eq!(status, SdlPumpStatus::Continue);
}
