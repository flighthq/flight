//! Windowless SDL gamepad service-host proof.

//! flight-compiler: target-native

use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, MutexGuard};

use flight_host_sdl::{
    SdlServiceGamepadEventKind, SdlServiceHost, get_sdl_service_gamepad_connection,
    get_sdl_service_gamepad_events, set_sdl_service_gamepad_raw_mapped,
};
use flight_host_sdl::{
    create_sdl_service_host, create_sdl_service_host_options, destroy_sdl_service_host,
    get_sdl_service_gamepad_input_ingress_capability, get_sdl_service_gamepad_input_source,
    get_sdl_service_gamepad_rumble_capability, pump_sdl_service_host,
};
use flight_input::{GamepadMapping, InputGamepadConnectData, InputIngressSink};
#[cfg(not(any(feature = "clipboard", feature = "dialogs")))]
use sdl3::sys::init::SDL_INIT_VIDEO;
use sdl3::sys::init::{SDL_INIT_GAMEPAD, SDL_WasInit};

#[test]
fn gamepad_service_is_windowless_and_caller_driven() {
    let _serial = serialize();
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

// SDL keeps one process-wide joystick and event state, so these tests take turns.
fn serialize() -> MutexGuard<'static, ()> {
    static SERIAL: Mutex<()> = Mutex::new(());
    return SERIAL
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());
}

#[derive(Clone, Debug, PartialEq)]
enum Recorded {
    Axis(i32, i32, f32),
    Connect(InputGamepadConnectData),
    Disconnect(InputGamepadConnectData),
    Down(i32, i32),
    Up(i32, i32),
}

fn recording_sink(recorded: &Arc<Mutex<Vec<(Recorded, f64)>>>) -> InputIngressSink {
    let mut sink = inert_sink();
    let axis = recorded.clone();
    sink.gamepad_axis_move = Arc::new(move |data| {
        axis.lock().unwrap().push((
            Recorded::Axis(data.gamepad, data.axis, data.value),
            data.time_stamp,
        ));
    });
    let down = recorded.clone();
    sink.gamepad_button_down = Arc::new(move |data| {
        down.lock()
            .unwrap()
            .push((Recorded::Down(data.gamepad, data.button), data.time_stamp));
    });
    let up = recorded.clone();
    sink.gamepad_button_up = Arc::new(move |data| {
        up.lock()
            .unwrap()
            .push((Recorded::Up(data.gamepad, data.button), data.time_stamp));
    });
    let connect = recorded.clone();
    sink.gamepad_connect = Arc::new(move |data| {
        connect
            .lock()
            .unwrap()
            .push((Recorded::Connect(data.clone()), 0.0));
    });
    let disconnect = recorded.clone();
    sink.gamepad_disconnect = Arc::new(move |data| {
        disconnect
            .lock()
            .unwrap()
            .push((Recorded::Disconnect(data.clone()), 0.0));
    });
    return sink;
}

fn create_host(name: &str) -> SdlServiceHost {
    let root = std::env::current_dir()
        .expect("current directory")
        .join(PathBuf::from(format!("target/flight-sdl-gamepad-{name}")));
    let options = create_sdl_service_host_options(root, name);
    return create_sdl_service_host(&options).expect("create gamepad service host");
}

fn take(recorded: &Arc<Mutex<Vec<(Recorded, f64)>>>) -> Vec<Recorded> {
    return std::mem::take(&mut *recorded.lock().unwrap())
        .into_iter()
        .map(|(event, _)| event)
        .collect();
}

// Attaches an SDL virtual joystick. A gamepad-typed one gets SDL's standard mapping; any other type
// stays a raw joystick.
fn attach_virtual(gamepad: bool, buttons: u16, hats: u16) -> sdl3::sys::joystick::SDL_JoystickID {
    use sdl3::sys::gamepad::{SDL_GAMEPAD_AXIS_COUNT, SDL_GAMEPAD_BUTTON_COUNT};
    use sdl3::sys::joystick::*;
    // SAFETY: SDL's joystick subsystem is initialized by the live service host on this thread.
    unsafe {
        let mut descriptor = SDL_VirtualJoystickDesc::new();
        if gamepad {
            descriptor.r#type = SDL_JOYSTICK_TYPE_GAMEPAD.0 as u16;
            descriptor.naxes = SDL_GAMEPAD_AXIS_COUNT.0 as u16;
            descriptor.nbuttons = SDL_GAMEPAD_BUTTON_COUNT.0 as u16;
        } else {
            descriptor.r#type = SDL_JOYSTICK_TYPE_UNKNOWN.0 as u16;
            descriptor.naxes = 2;
            descriptor.nbuttons = buttons;
            descriptor.nhats = hats;
        }
        descriptor.vendor_id = 0x28de;
        descriptor.product_id = 0x11ff;
        descriptor.name = c"Flight SDL virtual pad".as_ptr();
        let id = SDL_AttachVirtualJoystick(&descriptor);
        assert_ne!(id.0, 0, "attach virtual joystick");
        return id;
    }
}

#[test]
fn delivers_a_press_and_release_between_two_updates_in_order_and_leaves_the_caller_queue() {
    use sdl3::sys::gamepad::{SDL_GAMEPAD_AXIS_LEFTX, SDL_GAMEPAD_BUTTON_SOUTH};
    use sdl3::sys::joystick::*;
    let _serial = serialize();
    let owner = sdl3::init().expect("create the caller's SDL owner");
    let mut caller_pump = owner.event_pump().expect("the caller's event pump");
    let mut host = create_host("ordered");
    let ingress = get_sdl_service_gamepad_input_ingress_capability(&host).clone();
    let source = get_sdl_service_gamepad_input_source(&host).clone();
    let recorded = Arc::new(Mutex::new(Vec::new()));
    let release = (ingress.attach_gamepad)(&source, recording_sink(&recorded), None);
    let pad = attach_virtual(true, 0, 0);
    pump_sdl_service_host(&mut host).expect("pump the connect");
    let connected = take(&recorded);
    assert!(
        matches!(&connected[..], [Recorded::Connect(data)] if data.mapping == GamepadMapping::Standard),
        "{connected:?}"
    );
    assert!(get_sdl_service_gamepad_events(&host).is_empty());
    assert!(set_sdl_service_gamepad_raw_mapped(&mut host, true));
    caller_pump.poll_iter().for_each(drop);

    // SAFETY: the virtual joystick stays attached while this test drives it on its creator thread.
    unsafe {
        let joystick = SDL_OpenJoystick(pad);
        assert!(!joystick.is_null());
        // Three separate SDL updates happen before the service updates once.
        SDL_SetJoystickVirtualButton(joystick, SDL_GAMEPAD_BUTTON_SOUTH.0, true);
        SDL_UpdateJoysticks();
        SDL_SetJoystickVirtualAxis(joystick, SDL_GAMEPAD_AXIS_LEFTX.0, i16::MAX);
        SDL_UpdateJoysticks();
        SDL_SetJoystickVirtualButton(joystick, SDL_GAMEPAD_BUTTON_SOUTH.0, false);
        SDL_UpdateJoysticks();
        pump_sdl_service_host(&mut host).expect("one service update");
        let delivered = std::mem::take(&mut *recorded.lock().unwrap());
        let events: Vec<_> = delivered.iter().map(|(event, _)| event.clone()).collect();
        assert_eq!(
            events,
            vec![
                Recorded::Down(0, 0),
                Recorded::Axis(0, 0, 1.0),
                Recorded::Up(0, 0)
            ]
        );
        assert!(delivered.windows(2).all(|pair| pair[0].1 <= pair[1].1));

        let physical: Vec<_> = get_sdl_service_gamepad_events(&host)
            .iter()
            .map(|event| {
                assert_eq!(event.instance_id, pad.0);
                assert_eq!(event.gamepad, 0);
                (event.kind, event.index, event.value)
            })
            .collect();
        // SDL may emit the initial neutral axis value before its first motion. The raw
        // view preserves even that sample, while the normalized view above suppresses it.
        let queued: Vec<_> = caller_pump.poll_iter().collect();
        let raw: Vec<_> = queued
            .iter()
            .filter_map(|event| match event {
                sdl3::event::Event::JoyButtonDown { button_idx, .. } => {
                    Some((SdlServiceGamepadEventKind::RawButton, *button_idx, 1))
                }
                sdl3::event::Event::JoyButtonUp { button_idx, .. } => {
                    Some((SdlServiceGamepadEventKind::RawButton, *button_idx, 0))
                }
                sdl3::event::Event::JoyAxisMotion {
                    axis_idx, value, ..
                } => Some((
                    SdlServiceGamepadEventKind::RawAxis,
                    *axis_idx,
                    i32::from(*value),
                )),
                _ => None,
            })
            .collect();
        assert_eq!(physical, raw);
        // SDL can repeat axis samples and initialize undriven triggers to i16::MIN.
        // Check the gesture separately from the exact queue comparison above.
        let mut gesture: Vec<_> = physical
            .into_iter()
            .filter(|(kind, index, value)| {
                *kind != SdlServiceGamepadEventKind::RawAxis || (*index == 0 && *value != 0)
            })
            .collect();
        gesture.dedup_by(|a, b| a.0 == SdlServiceGamepadEventKind::RawAxis && a == b);
        assert_eq!(
            gesture,
            [
                (SdlServiceGamepadEventKind::RawButton, 0, 1),
                (SdlServiceGamepadEventKind::RawAxis, 0, i32::from(i16::MAX)),
                (SdlServiceGamepadEventKind::RawButton, 0, 0),
            ]
        );
        let caller: Vec<_> = queued
            .iter()
            .filter_map(|event| match event {
                sdl3::event::Event::GamepadButtonDown { .. } => Some("down"),
                sdl3::event::Event::GamepadButtonUp { .. } => Some("up"),
                _ => None,
            })
            .collect();
        assert_eq!(caller, vec!["down", "up"]);
        SDL_CloseJoystick(joystick);
        assert!(SDL_DetachVirtualJoystick(pad));
    }
    release();
    destroy_sdl_service_host(host).expect("destroy the service host");
}

#[test]
fn passes_over_an_addition_whose_device_left_before_the_update() {
    let _serial = serialize();
    let mut host = create_host("stale");
    let ingress = get_sdl_service_gamepad_input_ingress_capability(&host).clone();
    let source = get_sdl_service_gamepad_input_source(&host).clone();
    let recorded = Arc::new(Mutex::new(Vec::new()));
    let release = (ingress.attach_gamepad)(&source, recording_sink(&recorded), None);
    pump_sdl_service_host(&mut host).expect("first pump");
    for gamepad in [true, false] {
        let pad = attach_virtual(gamepad, 2, 0);
        // SAFETY: the id names the virtual joystick this test attached on the creator thread.
        assert!(unsafe { sdl3::sys::joystick::SDL_DetachVirtualJoystick(pad) });
        pump_sdl_service_host(&mut host).expect("a stale addition does not fail the pump");
        assert_eq!(take(&recorded), Vec::new());
    }
    release();
    destroy_sdl_service_host(host).expect("destroy gamepad service host");
}

#[test]
fn reports_raw_hats_as_four_directional_buttons_after_the_native_buttons() {
    use sdl3::sys::joystick::*;
    let _serial = serialize();
    let _owner = sdl3::init().expect("create the caller's SDL owner");
    let mut host = create_host("hats");
    let ingress = get_sdl_service_gamepad_input_ingress_capability(&host).clone();
    let source = get_sdl_service_gamepad_input_source(&host).clone();
    let recorded = Arc::new(Mutex::new(Vec::new()));
    let release = (ingress.attach_gamepad)(&source, recording_sink(&recorded), None);
    let pad = attach_virtual(false, 2, 1);
    pump_sdl_service_host(&mut host).expect("pump the connect");
    let connected = take(&recorded);
    assert!(
        matches!(&connected[..], [Recorded::Connect(data)] if data.mapping == GamepadMapping::Raw),
        "{connected:?}"
    );

    // SAFETY: the virtual joystick stays attached while this test drives it on its creator thread.
    unsafe {
        let joystick = SDL_OpenJoystick(pad);
        assert!(!joystick.is_null());
        let connection = get_sdl_service_gamepad_connection(&host, 0).unwrap();
        assert_eq!(connection.axis_count, Some(2));
        assert_eq!(connection.button_count, Some(2));
        assert_eq!(connection.hat_count, Some(1));
        // Two native buttons put hat 0 at raw buttons 2 up, 3 right, 4 down, 5 left.
        for state in [
            SDL_HAT_UP,
            SDL_HAT_RIGHTUP,
            SDL_HAT_RIGHT,
            SDL_HAT_LEFTDOWN,
            SDL_HAT_CENTERED,
        ] {
            SDL_SetJoystickVirtualHat(joystick, 0, state);
            SDL_UpdateJoysticks();
        }
        pump_sdl_service_host(&mut host).expect("one service update");
        assert_eq!(
            take(&recorded),
            vec![
                Recorded::Down(0, 2),
                Recorded::Down(0, 3),
                Recorded::Up(0, 2),
                // Leaving a direction releases before entering the new ones.
                Recorded::Up(0, 3),
                Recorded::Down(0, 4),
                Recorded::Down(0, 5),
                Recorded::Up(0, 4),
                Recorded::Up(0, 5),
            ]
        );
        SDL_CloseJoystick(joystick);
        assert!(SDL_DetachVirtualJoystick(pad));
    }
    release();
    destroy_sdl_service_host(host).expect("destroy the service host");
}

#[test]
fn keeps_two_same_model_pads_apart_and_claims_no_identity_without_a_serial() {
    let _serial = serialize();
    let _owner = sdl3::init().expect("create the caller's SDL owner");
    let mut host = create_host("identity");
    let ingress = get_sdl_service_gamepad_input_ingress_capability(&host).clone();
    let source = get_sdl_service_gamepad_input_source(&host).clone();
    let recorded = Arc::new(Mutex::new(Vec::new()));
    let release = (ingress.attach_gamepad)(&source, recording_sink(&recorded), None);
    let first = attach_virtual(true, 0, 0);
    let second = attach_virtual(true, 0, 0);
    pump_sdl_service_host(&mut host).expect("pump the connects");
    let connects: Vec<_> = take(&recorded)
        .into_iter()
        .filter_map(|event| match event {
            Recorded::Connect(data) => Some(data),
            _ => None,
        })
        .collect();
    assert_eq!(connects.len(), 2);
    assert_eq!(connects[0].id, connects[1].id);
    assert_eq!(connects[0].instance_id, Some(first.0));
    assert_eq!(connects[1].instance_id, Some(second.0));
    assert_eq!(connects[0].model_id.as_deref().unwrap().len(), 32);
    assert_eq!(connects[0].model_id, connects[1].model_id);
    assert_eq!(connects[0].axis_count, Some(6));
    assert_eq!(connects[0].hat_count, Some(0));
    assert_ne!(connects[0].gamepad, connects[1].gamepad);
    // SDL reports no serial for these units, so neither gets a unit identity; a model GUID would
    // have conflated them.
    assert_eq!(connects[0].native_device_id, None);
    assert_eq!(connects[1].native_device_id, None);

    // A reconnect is a new session for the slot and still claims no identity it cannot prove.
    // SAFETY: the virtual joystick ids name joysticks this test attached.
    assert!(unsafe { sdl3::sys::joystick::SDL_DetachVirtualJoystick(first) });
    let again = attach_virtual(true, 0, 0);
    pump_sdl_service_host(&mut host).expect("pump the reconnect");
    let reconnected = take(&recorded);
    assert!(
        matches!(&reconnected[..], [Recorded::Disconnect(gone), Recorded::Connect(back)]
            if gone.gamepad == connects[0].gamepad && back.native_device_id.is_none()
                && back.instance_id == Some(again.0) && gone.instance_id != back.instance_id
                && gone.model_id == back.model_id),
        "{reconnected:?}"
    );
    // SAFETY: as above.
    unsafe {
        assert!(sdl3::sys::joystick::SDL_DetachVirtualJoystick(second));
        assert!(sdl3::sys::joystick::SDL_DetachVirtualJoystick(again));
    }
    release();
    destroy_sdl_service_host(host).expect("destroy the service host");
}

#[test]
fn keeps_the_session_slot_when_sdl_gains_a_mapping_for_a_raw_joystick() {
    let _serial = serialize();
    let _owner = sdl3::init().expect("create the caller's SDL owner");
    let mut host = create_host("remap");
    let ingress = get_sdl_service_gamepad_input_ingress_capability(&host).clone();
    let source = get_sdl_service_gamepad_input_source(&host).clone();
    let recorded = Arc::new(Mutex::new(Vec::new()));
    let release = (ingress.attach_gamepad)(&source, recording_sink(&recorded), None);
    let pad = attach_virtual(false, 2, 1);
    pump_sdl_service_host(&mut host).expect("pump the raw connect");
    let raw = match &take(&recorded)[..] {
        [Recorded::Connect(data)] if data.mapping == GamepadMapping::Raw => data.clone(),
        other => panic!("{other:?}"),
    };

    // SAFETY: the joystick id names the attached virtual joystick; the buffer holds SDL's GUID text.
    unsafe {
        let mut guid = [0 as std::ffi::c_char; 33];
        let id = sdl3::sys::joystick::SDL_GetJoystickGUIDForID(pad);
        sdl3::sys::guid::SDL_GUIDToString(id, guid.as_mut_ptr(), guid.len() as i32);
        let guid = std::ffi::CStr::from_ptr(guid.as_ptr()).to_string_lossy();
        let mapping = std::ffi::CString::new(format!("{guid},Flight remap pad,a:b0,b:b1,"))
            .expect("mapping text");
        assert_ne!(
            sdl3::sys::gamepad::SDL_AddGamepadMapping(mapping.as_ptr()),
            -1
        );
    }
    pump_sdl_service_host(&mut host).expect("pump the remap");
    let remapped = take(&recorded);
    assert!(
        matches!(&remapped[..], [Recorded::Disconnect(gone), Recorded::Connect(back)]
            if gone.gamepad == raw.gamepad
                && back.gamepad == raw.gamepad
                && back.mapping == GamepadMapping::Standard),
        "{remapped:?}"
    );
    // SAFETY: as above.
    assert!(unsafe { sdl3::sys::joystick::SDL_DetachVirtualJoystick(pad) });
    release();
    destroy_sdl_service_host(host).expect("destroy the service host");
}

#[test]
fn mapped_remaps_and_opt_in_controls_leave_the_queue_and_slot_intact() {
    use sdl3::sys::events::*;
    let _serial = serialize();
    let owner = sdl3::init().unwrap();
    let mut caller = owner.event_pump().unwrap();
    let mut host = create_host("mapped-controls");
    let pad = attach_virtual(true, 0, 0);
    pump_sdl_service_host(&mut host).unwrap();
    caller.poll_iter().for_each(drop);
    let before = get_sdl_service_gamepad_connection(&host, 0).unwrap();
    // SDL's mapping filter expects physical button events under the joystick lock.
    // Drive the attached virtual device so SDL takes that lock and emits the event itself.
    unsafe {
        use sdl3::sys::joystick::*;
        let joystick = SDL_OpenJoystick(pad);
        assert!(!joystick.is_null());
        assert!(SDL_SetJoystickVirtualButton(joystick, 1, true));
        SDL_UpdateJoysticks();
        SDL_CloseJoystick(joystick);
        let mut remap: SDL_Event = std::mem::zeroed();
        remap.gdevice.r#type = SDL_EVENT_GAMEPAD_REMAPPED;
        remap.gdevice.which = pad;
        assert!(SDL_PushEvent(&mut remap));
    }
    pump_sdl_service_host(&mut host).unwrap();
    let events = get_sdl_service_gamepad_events(&host);
    assert_eq!(events.len(), 1);
    assert_eq!(events[0].kind, SdlServiceGamepadEventKind::Remapped);
    assert_eq!(events[0].instance_id, pad.0);
    assert_eq!(get_sdl_service_gamepad_connection(&host, 0), Some(before));
    assert!(
        caller
            .poll_iter()
            .any(|event| matches!(event, sdl3::event::Event::GamepadRemapped { .. }))
    );
    pump_sdl_service_host(&mut host).unwrap();
    assert!(get_sdl_service_gamepad_events(&host).is_empty());
    // SAFETY: the test attached this virtual joystick.
    assert!(unsafe { sdl3::sys::joystick::SDL_DetachVirtualJoystick(pad) });
    destroy_sdl_service_host(host).unwrap();
}

#[test]
fn orders_concurrently_generated_events_by_sdl_capture_sequence_and_tears_down_safely() {
    use sdl3::sys::events::*;
    let _serial = serialize();
    let owner = sdl3::init().expect("create the caller's SDL owner");
    let events = owner.event().expect("the caller's event subsystem");
    let mut host = create_host("concurrent");
    let ingress = get_sdl_service_gamepad_input_ingress_capability(&host).clone();
    let source = get_sdl_service_gamepad_input_source(&host).clone();
    let recorded = Arc::new(Mutex::new(Vec::new()));
    let release = (ingress.attach_gamepad)(&source, recording_sink(&recorded), None);
    let pad = attach_virtual(true, 0, 0);
    pump_sdl_service_host(&mut host).expect("pump the connect");
    take(&recorded);

    // The test's own watch sees SDL's dispatch sequence, independently of the service.
    let sequence = Arc::new(Mutex::new(Vec::new()));
    let observed = sequence.clone();
    let watch = events.add_event_watch(move |event: sdl3::event::Event| {
        if let sdl3::event::Event::GamepadButtonDown { button, .. } = event {
            observed.lock().unwrap().push(button as i32);
        }
    });
    // Four threads push button presses at once, with timestamps that run backwards so sorting by
    // time would reorder them.
    let threads: Vec<_> = (0..4u8)
        .map(|button| {
            std::thread::spawn(move || {
                for round in 0..25u64 {
                    // SAFETY: SDL_PushEvent is thread-safe; the event is fully initialized.
                    unsafe {
                        let mut event: SDL_Event = std::mem::zeroed();
                        event.gbutton.r#type = SDL_EVENT_GAMEPAD_BUTTON_DOWN;
                        event.gbutton.timestamp = 1_000_000_000 - round * 4 - u64::from(button);
                        event.gbutton.which = pad;
                        event.gbutton.button = button;
                        event.gbutton.down = true;
                        assert!(SDL_PushEvent(&mut event));
                    }
                }
            })
        })
        .collect();
    for thread in threads {
        thread.join().expect("join an event thread");
    }
    pump_sdl_service_host(&mut host).expect("one service update");
    drop(watch);
    // SDL buttons 0 south, 1 east, 2 west and 3 north are standard buttons 0, 1, 2 and 3.
    let standard = [0, 1, 2, 3];
    let expected: Vec<_> = sequence
        .lock()
        .unwrap()
        .iter()
        .map(|button| Recorded::Down(0, standard[*button as usize]))
        .collect();
    assert_eq!(expected.len(), 100);
    assert_eq!(take(&recorded), expected);

    // Events captured but not yet delivered are dropped with the host, and SDL keeps running
    // normally after the watch is gone.
    // SAFETY: as above.
    unsafe {
        let mut event: SDL_Event = std::mem::zeroed();
        event.gbutton.r#type = SDL_EVENT_GAMEPAD_BUTTON_DOWN;
        event.gbutton.which = pad;
        assert!(SDL_PushEvent(&mut event));
        assert!(sdl3::sys::joystick::SDL_DetachVirtualJoystick(pad));
    }
    release();
    destroy_sdl_service_host(host).expect("destroy with an undelivered capture");
    // SAFETY: as above.
    unsafe {
        let mut event: SDL_Event = std::mem::zeroed();
        event.gbutton.r#type = SDL_EVENT_GAMEPAD_BUTTON_UP;
        event.gbutton.which = pad;
        assert!(SDL_PushEvent(&mut event));
    }
    assert!(recorded.lock().unwrap().is_empty());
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
