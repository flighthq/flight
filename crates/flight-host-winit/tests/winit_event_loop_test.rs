//! Two windows share one winit event loop: a close request or resize sent to one window reaches
//! only that window, it closes and is destroyed while the other keeps pumping and presenting, and
//! the loop may be released before its last window.

// The pump example's scene; this test draws it but never moves its shape.
#[allow(dead_code)]
#[path = "../examples/pump/scene.rs"]
mod scene;

use std::process::Command;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, RwLock};
use std::time::{Duration, Instant};

use flight_entity::allocate_entity;
use flight_host_winit::*;
use flight_render::RenderProxies2D;
use flight_render_wgpu::{
    WgpuRenderTarget, create_wgpu_render_state, create_wgpu_screen_render_target,
};
use flight_scene2d_wgpu::register_wgpu_scene2d_render_preset;
use scene::{create_pump_scene, render_pump_scene_frame};

const BACKGROUND: [u8; 3] = [8, 10, 18];
const FIRST: &str = "Flight winit loop first";
const SECOND: &str = "Flight winit loop second";

struct Counters {
    close_requests: Arc<AtomicUsize>,
    closed: Arc<AtomicUsize>,
    resizes: Arc<AtomicUsize>,
}

fn main() {
    if std::env::var_os("DISPLAY").is_none() || std::env::var_os("WAYLAND_DISPLAY").is_some() {
        eprintln!("SKIP winit event loop: needs an X11 DISPLAY; run under xvfb-run -a");
        return;
    }

    let event_loop = create_winit_event_loop::verify();
    let mut first = create_winit_event_loop_host::verify(&event_loop, FIRST);
    let mut second = create_winit_event_loop_host::verify(&event_loop, SECOND);
    assert!(is_winit_host_transparent(&first));
    assert!(!is_winit_host_transparent(&second));
    let first_counts = observe(&first);
    let second_counts = observe(&second);
    settle(&mut first, &mut second);
    let first_id = x11_window(FIRST);
    let second_id = x11_window(SECOND);
    assert_ne!(first_id, second_id);
    let baseline = (
        first_counts.resizes.load(Ordering::Acquire),
        second_counts.resizes.load(Ordering::Acquire),
    );

    // A real X11 resize of the second window reaches only the second window's listeners.
    run(&["xdotool", "windowsize", &second_id, "200", "150"]);
    wait_until(&mut first, &mut second, || {
        return second_counts.resizes.load(Ordering::Acquire) > baseline.1;
    });
    assert_eq!(first_counts.resizes.load(Ordering::Acquire), baseline.0);

    // The second window drains winit's queue first, yet the close request names the first window,
    // so only the first window sees it and only the first window exits.
    send_close_request(&first_id);
    let deadline = Instant::now() + Duration::from_secs(10);
    loop {
        assert_eq!(pump(&mut second), WinitPumpStatus::Continue);
        if matches!(pump(&mut first), WinitPumpStatus::Exit(_)) {
            break;
        }
        assert!(Instant::now() < deadline, "the first window never closed");
        std::thread::sleep(Duration::from_millis(10));
    }
    assert_eq!(first_counts.close_requests.load(Ordering::Acquire), 1);
    assert_eq!(first_counts.closed.load(Ordering::Acquire), 1);
    assert_eq!(second_counts.close_requests.load(Ordering::Acquire), 0);
    destroy_winit_host(first).expect("destroy the closed window while the other stays live");

    // The surviving window keeps pumping and presenting, before and after the caller releases the
    // shared loop.
    assert_eq!(render_frames(&mut second), BACKGROUND);
    destroy_winit_event_loop::verify(event_loop);
    assert_eq!(render_frames(&mut second), BACKGROUND);
    assert_eq!(second_counts.close_requests.load(Ordering::Acquire), 0);

    send_close_request(&second_id);
    let deadline = Instant::now() + Duration::from_secs(10);
    while !matches!(pump(&mut second), WinitPumpStatus::Exit(_)) {
        assert!(Instant::now() < deadline, "the second window never closed");
        std::thread::sleep(Duration::from_millis(10));
    }
    destroy_winit_host(second).expect("destroy the last window");
    println!("flight-host-winit shared event loop: ok");
}

mod create_winit_event_loop {
    use super::*;

    pub fn verify() -> WinitEventLoop {
        let event_loop = create_winit_event_loop().unwrap_or_else(|failure| panic!("{failure}"));
        let second = create_winit_event_loop()
            .err()
            .expect("winit refuses a second event loop");
        assert_eq!(second.kind, WinitHostFailureKind::EventLoop);
        assert!(
            create_winit_host(&options("Flight winit refused")).is_err(),
            "a single-call host cannot claim a second loop while the shared one is live"
        );
        return event_loop;
    }

    #[test]
    fn is_verified_by_main_on_the_creator_thread() {}
}

mod create_winit_event_loop_host {
    use super::*;

    pub fn verify(event_loop: &WinitEventLoop, title: &str) -> WinitHost {
        let mut options = options(title);
        options.transparent = title == FIRST;
        return create_winit_event_loop_host(event_loop, &options)
            .unwrap_or_else(|failure| panic!("{failure}"));
    }

    #[test]
    fn is_verified_by_main_on_the_creator_thread() {}
}

mod destroy_winit_event_loop {
    use super::*;

    pub fn verify(event_loop: WinitEventLoop) {
        destroy_winit_event_loop(event_loop)
            .expect("release the shared loop before its last window");
    }

    #[test]
    fn is_verified_by_main_on_the_creator_thread() {}
}

fn observe(host: &WinitHost) -> Counters {
    let counters = Counters {
        close_requests: Arc::new(AtomicUsize::new(0)),
        closed: Arc::new(AtomicUsize::new(0)),
        resizes: Arc::new(AtomicUsize::new(0)),
    };
    let lifecycle = get_winit_host_window_lifecycle_capability(host).expect("lifecycle");
    let requests = counters.close_requests.clone();
    let closed = counters.closed.clone();
    let _ = (lifecycle
        .subscribe_close
        .as_ref()
        .expect("close subscription"))(
        Arc::new(move || {
            requests.fetch_add(1, Ordering::AcqRel);
            return false;
        }),
        Arc::new(move || {
            closed.fetch_add(1, Ordering::AcqRel);
        }),
    );
    let geometry = get_winit_host_window_geometry_capability(host).expect("geometry");
    let resizes = counters.resizes.clone();
    let _ = (geometry
        .subscribe_resize
        .as_ref()
        .expect("resize subscription"))(
        &Arc::new(RwLock::new(allocate_entity())),
        Arc::new(move |_width, _height, _scale| {
            resizes.fetch_add(1, Ordering::AcqRel);
        }),
    );
    return counters;
}

fn options(title: &str) -> WinitHostOptions {
    return create_winit_host_options(title, 320.0, 240.0, true);
}

fn pump(host: &mut WinitHost) -> WinitPumpStatus {
    return pump_winit_host(host).unwrap_or_else(|failure| panic!("{failure}"));
}

// Draws the pump scene's background over several pumped frames and returns the presented pixel at
// a corner the scene's shapes never cover.
fn render_frames(host: &mut WinitHost) -> [u8; 3] {
    let host_wgpu = get_winit_host_wgpu_capability(host).clone();
    let surface = create_winit_host_surface(host);
    let mut state = create_wgpu_render_state(get_winit_host_wgpu_device(host).unwrap(), None);
    register_wgpu_scene2d_render_preset(&mut state);
    let target = WgpuRenderTarget::Screen(Arc::new(RwLock::new(create_wgpu_screen_render_target(
        &host_wgpu,
        get_winit_host_wgpu_device(host).unwrap(),
        &surface,
        None,
    ))));
    let scene = create_pump_scene();
    let mut proxies = RenderProxies2D::default();
    enable_winit_host_presented_frame_capture(host);
    for _ in 0..6 {
        assert_eq!(pump(host), WinitPumpStatus::Continue);
        render_pump_scene_frame(&mut state, &mut proxies, &target, &scene);
        std::thread::sleep(Duration::from_millis(10));
    }
    let frame = read_winit_host_presented_frame(host, 5_000).expect("presented frame");
    let offset = (10 * frame.width as usize + 10) * 4;
    return [
        frame.data[offset],
        frame.data[offset + 1],
        frame.data[offset + 2],
    ];
}

fn run(command: &[&str]) -> String {
    let output = Command::new(command[0])
        .args(&command[1..])
        .output()
        .unwrap_or_else(|error| panic!("run {}: {error}", command[0]));
    assert!(
        output.status.success(),
        "{} failed: {}",
        command[0],
        String::from_utf8_lossy(&output.stderr)
    );
    return String::from_utf8_lossy(&output.stdout).into_owned();
}

// Sends the window-manager close request (WM_PROTOCOLS / WM_DELETE_WINDOW) to one X11 window,
// exactly what a title-bar close button delivers.
fn send_close_request(window: &str) {
    run(&["python3", "-I", "-c", SEND_CLOSE_REQUEST, window]);
}

fn settle(first: &mut WinitHost, second: &mut WinitHost) {
    for _ in 0..20 {
        assert_eq!(pump(first), WinitPumpStatus::Continue);
        assert_eq!(pump(second), WinitPumpStatus::Continue);
        std::thread::sleep(Duration::from_millis(10));
    }
}

fn wait_until(first: &mut WinitHost, second: &mut WinitHost, done: impl Fn() -> bool) {
    let deadline = Instant::now() + Duration::from_secs(10);
    while !done() {
        assert!(Instant::now() < deadline, "the routed event never arrived");
        assert_eq!(pump(first), WinitPumpStatus::Continue);
        assert_eq!(pump(second), WinitPumpStatus::Continue);
        std::thread::sleep(Duration::from_millis(10));
    }
}

fn x11_window(title: &str) -> String {
    let found = run(&["xdotool", "search", "--name", &format!("^{title}$")]);
    let windows: Vec<&str> = found.lines().collect();
    assert_eq!(windows.len(), 1, "one X11 window titled {title}");
    return windows[0].to_string();
}

const SEND_CLOSE_REQUEST: &str = r#"
import ctypes, sys
x11 = ctypes.cdll.LoadLibrary("libX11.so.6")
x11.XOpenDisplay.restype = ctypes.c_void_p
x11.XInternAtom.restype = ctypes.c_ulong
x11.XInternAtom.argtypes = [ctypes.c_void_p, ctypes.c_char_p, ctypes.c_int]
class ClientMessage(ctypes.Structure):
    _fields_ = [("type", ctypes.c_int), ("serial", ctypes.c_ulong), ("send_event", ctypes.c_int),
                ("display", ctypes.c_void_p), ("window", ctypes.c_ulong),
                ("message_type", ctypes.c_ulong), ("format", ctypes.c_int),
                ("data", ctypes.c_long * 5)]
class XEvent(ctypes.Union):
    _fields_ = [("xclient", ClientMessage), ("pad", ctypes.c_long * 24)]
x11.XSendEvent.argtypes = [ctypes.c_void_p, ctypes.c_ulong, ctypes.c_int, ctypes.c_long,
                           ctypes.POINTER(XEvent)]
x11.XFlush.argtypes = [ctypes.c_void_p]
x11.XCloseDisplay.argtypes = [ctypes.c_void_p]
display = x11.XOpenDisplay(None)
window = int(sys.argv[1])
event = XEvent()
event.xclient.type = 33
event.xclient.window = window
event.xclient.message_type = x11.XInternAtom(display, b"WM_PROTOCOLS", 0)
event.xclient.format = 32
event.xclient.data[0] = x11.XInternAtom(display, b"WM_DELETE_WINDOW", 0)
assert x11.XSendEvent(display, window, 0, 0, ctypes.byref(event)) != 0
x11.XFlush(display)
x11.XCloseDisplay(display)
"#;
