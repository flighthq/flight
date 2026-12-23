//! Real backends must create their process event loop on the main thread.
use flight_host_native_loop::*;

#[cfg(any(feature = "sdl", feature = "winit"))]
fn exercise(kind: NativeBackendKind, create: impl Fn(&NativeEventLoop) -> NativeWindow) {
    let owner = create_native_event_loop(kind);
    assert_eq!(get_native_event_loop_pump_failure(&owner), None);
    let first = create(&owner);
    let second = create(&owner);
    let wake = match kind {
        #[cfg(feature = "sdl")]
        NativeBackendKind::Sdl => borrow_sdl_native_window(&first)
            .unwrap()
            .wake_handle()
            .unwrap(),
        #[cfg(feature = "winit")]
        NativeBackendKind::Winit => borrow_winit_native_window(&first)
            .unwrap()
            .wake_handle()
            .unwrap(),
        #[cfg(feature = "test-support")]
        NativeBackendKind::Test => unreachable!(),
    };
    let sender = wake.clone();
    assert!(std::thread::spawn(move || sender.wake()).join().unwrap());
    let start = std::time::Instant::now();
    assert_eq!(
        pump_native_event_loop_timeout(&owner, 2000),
        NativePumpStatus::Continue
    );
    assert!(start.elapsed() < std::time::Duration::from_secs(1));
    assert_eq!(pump_native_event_loop(&owner), NativePumpStatus::Continue);
    #[cfg(feature = "sdl")]
    if kind == NativeBackendKind::Sdl {
        let mut called = false;
        run_sdl_native_window(&first, false, |time| {
            called = true;
            assert!(time >= 0.0);
            assert!(borrow_sdl_native_window(&first).is_some());
            assert_eq!(
                pump_native_event_loop(&owner),
                NativePumpStatus::Unavailable
            );
            assert!(
                get_native_event_loop_pump_failure(&owner)
                    .is_some_and(|reason| reason.contains("already dispatching"))
            );
            assert!(!destroy_native_window(&first));
            return false;
        })
        .unwrap();
        assert!(called);
    } else {
        assert!(request_native_window_exit(&first));
    }
    #[cfg(not(feature = "sdl"))]
    assert!(request_native_window_exit(&first));
    assert_eq!(pump_native_event_loop(&owner), NativePumpStatus::Continue);
    assert!(!is_native_window_open(&first));
    assert!(is_native_window_open(&second));
    assert!(!destroy_native_event_loop(&owner));
    assert!(destroy_native_window(&first));
    assert_eq!(pump_native_window(&first), NativePumpStatus::Unavailable);
    assert_eq!(
        get_native_window_pump_failure(&second).as_deref(),
        Some("the native window was destroyed")
    );
    assert_eq!(pump_native_window(&second), NativePumpStatus::Continue);
    assert!(request_native_window_exit(&second));
    assert_eq!(pump_native_event_loop(&owner), NativePumpStatus::Exit(0));
    assert!(!destroy_native_event_loop(&owner));
    assert!(destroy_native_window(&second));
    assert_eq!(pump_native_event_loop(&owner), NativePumpStatus::Continue);
    assert!(request_native_event_loop_exit(&owner));
    assert_eq!(pump_native_event_loop(&owner), NativePumpStatus::Exit(0));
    assert!(destroy_native_event_loop(&owner));
    assert!(!wake.wake());
}

fn main() {
    if cfg!(target_os = "linux")
        && std::env::var_os("DISPLAY").is_none()
        && std::env::var_os("WAYLAND_DISPLAY").is_none()
    {
        eprintln!("native_windows requires a display");
        return;
    }
    #[cfg(feature = "sdl")]
    exercise(NativeBackendKind::Sdl, |owner| {
        let options = flight_host_sdl::create_default_sdl_host_options();
        assert_eq!((options.width, options.height), (800.0, 600.0));
        create_sdl_native_window(owner, &options).unwrap()
    });
    #[cfg(feature = "winit")]
    exercise(NativeBackendKind::Winit, |owner| {
        let options = flight_host_winit::create_winit_window_options(None, 64.0, 48.0, true);
        assert_eq!(options.title, "Flight");
        create_winit_native_window(owner, &options).unwrap()
    });
}
