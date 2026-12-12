//! Windowless SDL gamepad service-host proof.

//! flight-compiler: target-native

use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use flight_host_sdl::{
    create_sdl_service_host, create_sdl_service_host_options, destroy_sdl_service_host,
    get_sdl_service_gamepad_input_ingress_capability, get_sdl_service_gamepad_input_source,
    get_sdl_service_gamepad_rumble_capability, pump_sdl_service_host,
};
use flight_input::InputIngressSink;
#[cfg(not(any(feature = "clipboard", feature = "dialogs")))]
use sdl3::sys::init::SDL_INIT_VIDEO;
use sdl3::sys::init::{SDL_INIT_GAMEPAD, SDL_WasInit};

#[test]
fn gamepad_service_is_windowless_and_caller_driven() {
    let queue_owner = sdl3::init().expect("create the caller's SDL owner");
    let queue_events = queue_owner
        .event()
        .expect("obtain the caller's event sender");
    let mut queue_pump = queue_owner
        .event_pump()
        .expect("obtain the caller's sole event pump");
    let root = std::env::current_dir()
        .expect("current directory")
        .join(PathBuf::from("target/flight-sdl-gamepad-windowless-test"));
    let options = create_sdl_service_host_options(root, "gamepad-windowless-test");
    assert!(options.gamepad_mappings.is_empty());
    let mut host = create_sdl_service_host(&options).expect("create gamepad-only service host");

    // SAFETY: the service host is alive on this test's creator thread. The windowless assertion is
    // specific to a gamepad-only host; aggregate configurations also enable video-backed services.
    #[cfg(not(any(feature = "clipboard", feature = "dialogs")))]
    assert_eq!(unsafe { SDL_WasInit(SDL_INIT_VIDEO) }.value(), 0);
    // SAFETY: the service host is alive on this test's creator thread.
    assert_ne!(unsafe { SDL_WasInit(SDL_INIT_GAMEPAD) }.value(), 0);

    let ingress = get_sdl_service_gamepad_input_ingress_capability(&host).clone();
    let source = get_sdl_service_gamepad_input_source(&host).clone();
    assert!(Arc::ptr_eq(&ingress.provider, &source.provider));
    let rumble = get_sdl_service_gamepad_rumble_capability(&host);
    assert!(Arc::ptr_eq(&ingress.provider, &rumble.provider));
    assert!(!(rumble.reset)(-1));

    let enabled_checks = Arc::new(AtomicUsize::new(0));
    let checks = enabled_checks.clone();
    let mut sink = inert_sink();
    sink.is_enabled = Arc::new(move || {
        checks.fetch_add(1, Ordering::AcqRel);
        true
    });
    let release = (ingress.attach_gamepad)(&source, sink, None);
    queue_events
        .push_event(sdl3::event::Event::Quit { timestamp: 1 })
        .expect("queue a caller-owned event");
    pump_sdl_service_host(&mut host).expect("caller-driven gamepad pump");
    assert!(
        queue_pump
            .poll_iter()
            .any(|event| matches!(event, sdl3::event::Event::Quit { .. }))
    );
    release();

    destroy_sdl_service_host(host).expect("destroy gamepad-only service host");
    let checks_before_stale_attach = enabled_checks.load(Ordering::Acquire);
    let stale_checks = enabled_checks.clone();
    let mut stale_sink = inert_sink();
    stale_sink.is_enabled = Arc::new(move || {
        stale_checks.fetch_add(1, Ordering::AcqRel);
        true
    });
    (ingress.attach_gamepad)(&source, stale_sink, None)();
    assert_eq!(
        enabled_checks.load(Ordering::Acquire),
        checks_before_stale_attach
    );
    drop(queue_pump);
    drop(queue_events);
    drop(queue_owner);
    // SAFETY: explicit teardown completed on this test's creator thread.
    assert_eq!(unsafe { SDL_WasInit(SDL_INIT_GAMEPAD) }.value(), 0);
}

fn inert_sink() -> InputIngressSink {
    return InputIngressSink {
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
        pointer_leave: Arc::new(|_| {}),
        pointer_move: Arc::new(|_| {}),
        pointer_move_relative: Arc::new(|_| {}),
        pointer_up: Arc::new(|_| {}),
        text_edit: Arc::new(|_| {}),
        text_input: Arc::new(|_| {}),
        wheel: Arc::new(|_| {}),
    };
}
