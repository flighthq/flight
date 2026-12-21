//! Run on a fresh bare X11 display or with an EWMH window manager. X11 drives the actions
//! and confirms readiness. Only Flight callbacks and queries supply the observed results.

#[cfg(not(target_os = "linux"))]
fn main() {}

#[cfg(target_os = "linux")]
fn main() {
    use std::process::Command;
    use std::sync::{Arc, Mutex};
    use std::time::{Duration, Instant};

    use flight_host_winit::*;
    use winit::raw_window_handle::RawWindowHandle;
    use x11rb::connection::Connection;
    use x11rb::protocol::xproto::{
        ChangeWindowAttributesAux, ConfigureWindowAux, ConnectionExt, CreateWindowAux, MapState,
        WindowClass,
    };

    let bare = std::env::var("FLIGHT_X11_WM_TEST").as_deref() == Ok("bare");
    if !bare && std::env::var("FLIGHT_X11_WM_TEST").as_deref() != Ok("1") {
        eprintln!("SKIP X11 window state: set FLIGHT_X11_WM_TEST=1 under a window manager");
        return;
    }
    let mut host = create_winit_host(&create_winit_host_options(
        "Flight X11 state",
        320.0,
        200.0,
        true,
    ))
    .expect("X11 host");
    let id = match get_winit_host_window_handle(&host).unwrap().as_raw() {
        RawWindowHandle::Xlib(window) => u32::try_from(window.window).unwrap(),
        RawWindowHandle::Xcb(window) => window.window.get(),
        _ => panic!("select X11 by unsetting WAYLAND_DISPLAY"),
    };
    let (connection, _) = x11rb::connect(None).unwrap();
    let appearance = get_winit_host_window_appearance_capability(&host).unwrap();
    let window = flight_app::create_app_window();
    let opacity = connection
        .intern_atom(false, b"_NET_WM_WINDOW_OPACITY")
        .unwrap()
        .reply()
        .unwrap()
        .atom;
    for (alpha, expected) in [(0.5, 0x8000_0000), (1.0, u32::MAX)] {
        flight_app::set_window_opacity(appearance, &window, alpha);
        let reply = connection
            .get_property(
                false,
                id,
                opacity,
                x11rb::protocol::xproto::AtomEnum::CARDINAL,
                0,
                1,
            )
            .unwrap()
            .reply()
            .unwrap();
        assert_eq!(reply.value32().unwrap().next(), Some(expected));
    }
    let atom = connection
        .intern_atom(false, b"WM_STATE")
        .unwrap()
        .reply()
        .unwrap()
        .atom;
    let inspect = || {
        let map = connection
            .get_window_attributes(id)
            .unwrap()
            .reply()
            .unwrap()
            .map_state;
        let property = connection
            .get_property(false, id, atom, atom, 0, 2)
            .unwrap()
            .reply()
            .unwrap();
        let state = property.value32().and_then(|mut values| values.next());
        return (map, state);
    };
    let managed = std::cell::Cell::new(!bare);
    let settle = |host: &mut WinitHost, action: &str, visible: bool, iconic: bool| {
        let deadline = Instant::now() + Duration::from_secs(5);
        let mut stable = None;
        loop {
            assert_eq!(pump_winit_host(host).unwrap(), WinitPumpStatus::Continue);
            let (map, state) = inspect();
            // ICCCM NormalState = 1, IconicState = 3. A withdrawn window may lack WM_STATE.
            if (map == MapState::VIEWABLE) == visible
                && (!managed.get() || !visible || state == Some(1))
                && (state == Some(3)) == iconic
            {
                if stable.get_or_insert_with(Instant::now).elapsed() >= Duration::from_millis(250) {
                    eprintln!("{action}: map={map:?}, WM_STATE={state:?}");
                    break;
                }
            } else {
                stable = None;
            }
            assert!(
                Instant::now() < deadline,
                "{action}: map={map:?}, WM_STATE={state:?}"
            );
            std::thread::sleep(Duration::from_millis(10));
        }
    };
    settle(&mut host, "initial", true, false);
    use flight_host_winit::desktop::{DesktopFeature, DesktopWindow};
    assert!(host.supports_desktop_feature(DesktopFeature::DisplayScale));
    assert!(host.desktop_metrics().unwrap().display_scale > 0.0);
    if bare {
        assert!(!host.supports_desktop_feature(DesktopFeature::Move));
        assert!(
            host.explain_desktop_feature(DesktopFeature::Resize)
                .is_some()
        );
    } else {
        for enabled in [true, false] {
            assert!(host.set_desktop_fullscreen(enabled));
            assert_eq!(host.desktop_fullscreen(), Some(enabled));
            settle(&mut host, "fullscreen", true, false);
        }
    }
    let window = flight_app::create_app_window();
    let state = get_winit_host_window_state_capability(&host)
        .unwrap()
        .clone();
    let visibility = get_winit_host_window_visibility_capability(&host)
        .unwrap()
        .clone();
    let transitions = Arc::new(Mutex::new(Vec::new()));
    let sequence = transitions.clone();
    let states = Arc::new(Mutex::new(Vec::new()));
    let seen = states.clone();
    let release_state = (state.subscribe_state.as_ref().unwrap())(Arc::new(move |min, max| {
        sequence
            .lock()
            .unwrap()
            .push(if min { "minimize" } else { "restore" });
        seen.lock().unwrap().push((min, max));
    }));
    let changes = Arc::new(Mutex::new(Vec::new()));
    let seen = changes.clone();
    let sequence = transitions.clone();
    let release_visibility =
        (visibility.subscribe_visibility.as_ref().unwrap())(Arc::new(move |visible| {
            let event = if visible { "show" } else { "hide" };
            sequence.lock().unwrap().push(event);
            seen.lock().unwrap().push(event);
        }));
    let seen = changes.clone();
    let release_expose = (visibility.subscribe_expose.as_ref().unwrap())(Arc::new(move || {
        seen.lock().unwrap().push("expose");
    }));
    let mut failures = Vec::new();
    for (action, visible, iconic, expected_state) in [
        ("windowunmap", false, false, None),
        ("windowmap", true, false, None),
        ("windowunmap", false, false, None),
        ("windowmap", true, false, None),
        ("expose", true, false, None),
        ("maximize", true, false, Some(false)),
        ("normalize", true, false, Some(false)),
        ("windowminimize", false, true, Some(true)),
        ("windowactivate", true, false, Some(false)),
        ("windowminimize", false, true, Some(true)),
        ("windowactivate", true, false, Some(false)),
        ("hide", false, false, None),
        ("show", true, false, None),
    ] {
        if bare && expected_state.is_some() {
            continue;
        }
        match action {
            "expose" => connection
                .clear_area(true, id, 0, 0, 32, 32)
                .unwrap()
                .check()
                .unwrap(),
            "maximize" => (state.maximize)(&window),
            "normalize" => (state.restore)(&window),
            "hide" => (visibility.hide)(&window),
            "show" => (visibility.show)(&window),
            _ => assert!(
                Command::new("xdotool")
                    .arg(action)
                    .arg(id.to_string())
                    .status()
                    .unwrap()
                    .success()
            ),
        }
        settle(&mut host, action, visible, iconic);
        let sequence = std::mem::take(&mut *transitions.lock().unwrap());
        if action == "windowminimize" {
            assert_eq!(sequence, ["hide", "minimize"]);
        }
        // A WM may keep its frame fully obscured after remapping the client.
        // Test exact restore order below on an unobscured, unmanaged window.
        let reported = std::mem::take(&mut *states.lock().unwrap());
        let events = std::mem::take(&mut *changes.lock().unwrap());
        let minimized = flight_app::get_window_minimized_state(&state, &window);
        eprintln!("{action}: state={reported:?}, events={events:?}, query={minimized:?}");
        let expected: Vec<_> = expected_state
            .into_iter()
            .map(|min| (min, action == "maximize"))
            .collect();
        let ordered = if matches!(action, "expose" | "maximize" | "normalize") {
            (action == "maximize" || !events.is_empty()) && events.iter().all(|e| *e == "expose")
        } else if visible {
            events.starts_with(&["show", "expose"]) && events[1..].iter().all(|e| *e == "expose")
        } else {
            events == ["hide"]
        };
        if minimized != Some(iconic) || reported != expected || !ordered {
            failures.push(action);
        }
    }
    // Mapping alone may give focus under a WM. Observe the activation message too,
    // so automatic focus cannot hide a dropped same-turn request.
    let focus = get_winit_host_window_focus_capability(&host)
        .unwrap()
        .clone();
    let root = connection.query_tree(id).unwrap().reply().unwrap().root;
    let active = connection
        .intern_atom(false, b"_NET_ACTIVE_WINDOW")
        .unwrap()
        .reply()
        .unwrap()
        .atom;
    connection
        .change_window_attributes(
            root,
            &ChangeWindowAttributesAux::new()
                .event_mask(x11rb::protocol::xproto::EventMask::SUBSTRUCTURE_NOTIFY),
        )
        .unwrap()
        .check()
        .unwrap();
    (visibility.hide)(&window);
    settle(&mut host, "hide before focus", false, false);
    while connection.poll_for_event().unwrap().is_some() {}
    (visibility.show)(&window);
    (focus.focus)(&window);
    settle(&mut host, "show and focus", true, false);
    let mut activations = 0;
    while let Some(event) = connection.poll_for_event().unwrap() {
        if let x11rb::protocol::Event::ClientMessage(message) = event
            && message.window == id
            && message.type_ == active
        {
            activations += 1;
        }
    }
    assert_eq!(activations, usize::from(!bare), "WM activation requests");
    assert_eq!((focus.is_focused.as_ref().unwrap())(&window), Some(true));
    assert_eq!(
        connection.get_input_focus().unwrap().reply().unwrap().focus,
        id
    );
    states.lock().unwrap().clear();
    changes.lock().unwrap().clear();
    {
        if !bare {
            // After exercising the managed window, withdraw it before taking control of
            // parenting. Otherwise the WM can reclaim the client from our test parent.
            connection.unmap_window(id).unwrap().check().unwrap();
            settle(&mut host, "withdraw", false, false);
            assert_eq!(
                connection.query_tree(id).unwrap().reply().unwrap().parent,
                root
            );
            managed.set(false);
            connection
                .change_window_attributes(
                    id,
                    &ChangeWindowAttributesAux::new().override_redirect(1),
                )
                .unwrap()
                .check()
                .unwrap();
            connection
                .configure_window(
                    id,
                    &ConfigureWindowAux::new().x(0).y(0).width(320).height(200),
                )
                .unwrap()
                .check()
                .unwrap();
            connection.map_window(id).unwrap().check().unwrap();
            settle(&mut host, "override-redirect client", true, false);
            changes.lock().unwrap().clear();
            states.lock().unwrap().clear();
        }
        // Emulate an ICCCM-only manager on the unmanaged client. A withdrawn window
        // is hidden first. Iconification and restoration can arrive in later pumps
        // without a matching EWMH hidden hint or a second map change.
        use x11rb::protocol::xproto::PropMode;
        use x11rb::wrapper::ConnectionExt as _;
        for _ in 0..2 {
            connection.unmap_window(id).unwrap().check().unwrap();
            settle(&mut host, "plain unmap", false, false);
            assert_eq!(std::mem::take(&mut *changes.lock().unwrap()), ["hide"]);
            assert!(states.lock().unwrap().is_empty());
            for (value, iconic) in [(3, true), (1, false)] {
                connection
                    .change_property32(PropMode::REPLACE, id, atom, atom, &[value, 0])
                    .unwrap()
                    .check()
                    .unwrap();
                settle(&mut host, "WM_STATE only", false, iconic);
                assert_eq!(
                    flight_app::get_window_minimized_state(&state, &window),
                    Some(iconic)
                );
                assert_eq!(
                    std::mem::take(&mut *states.lock().unwrap()),
                    [(iconic, false)]
                );
                assert!(changes.lock().unwrap().is_empty());
            }
            connection.map_window(id).unwrap().check().unwrap();
            settle(&mut host, "plain remap", true, false);
            assert!(std::mem::take(&mut *changes.lock().unwrap()).starts_with(&["show", "expose"]));
            assert!(states.lock().unwrap().is_empty());
        }
        for _ in 0..2 {
            transitions.lock().unwrap().clear();
            connection.unmap_window(id).unwrap().check().unwrap();
            connection
                .change_property32(PropMode::REPLACE, id, atom, atom, &[3, 0])
                .unwrap()
                .check()
                .unwrap();
            settle(&mut host, "iconify", false, true);
            connection.map_window(id).unwrap().check().unwrap();
            connection
                .change_property32(PropMode::REPLACE, id, atom, atom, &[1, 0])
                .unwrap()
                .check()
                .unwrap();
            settle(&mut host, "restore", true, false);
            assert_eq!(
                *transitions.lock().unwrap(),
                ["hide", "minimize", "show", "restore"]
            );
            changes.lock().unwrap().clear();
            states.lock().unwrap().clear();
        }
        // Exercise both an adjacent parent and a covering parent mapped immediately
        // before reparenting. No Flight pump separates the latter two X requests.
        for x in [360, 0] {
            let parent = connection.generate_id().unwrap();
            connection
                .create_window(
                    x11rb::COPY_DEPTH_FROM_PARENT,
                    parent,
                    root,
                    x,
                    0,
                    480,
                    320,
                    0,
                    WindowClass::INPUT_OUTPUT,
                    x11rb::COPY_FROM_PARENT,
                    &CreateWindowAux::new().override_redirect(1),
                )
                .unwrap()
                .check()
                .unwrap();
            if x == 0 {
                // A cover that survives a pump is a real occlusion, even on bare X11.
                connection.map_window(parent).unwrap().check().unwrap();
                settle(&mut host, "covered", true, false);
                assert_eq!(std::mem::take(&mut *changes.lock().unwrap()), ["hide"]);
                connection.unmap_window(parent).unwrap().check().unwrap();
                settle(&mut host, "uncovered", true, false);
                let events = std::mem::take(&mut *changes.lock().unwrap());
                assert!(events.starts_with(&["show", "expose"]), "{events:?}");
            }
            connection.map_window(parent).unwrap().check().unwrap();
            if x != 0 {
                settle(&mut host, "parent beside client", true, false);
                assert!(changes.lock().unwrap().is_empty());
            }
            for destination in [parent, root] {
                connection
                    .reparent_window(id, destination, 0, 0)
                    .unwrap()
                    .check()
                    .unwrap();
                settle(&mut host, "reparent", true, false);
                assert_eq!(
                    connection.query_tree(id).unwrap().reply().unwrap().parent,
                    destination
                );
                let events = std::mem::take(&mut *changes.lock().unwrap());
                eprintln!("reparent x={x}: {events:?}");
                if events.iter().any(|event| *event != "expose")
                    || !states.lock().unwrap().is_empty()
                {
                    failures.push("reparent");
                }
            }
            connection.destroy_window(parent).unwrap().check().unwrap();
        }
    }
    release_expose();
    release_visibility();
    release_state();
    destroy_winit_host(host).unwrap();
    assert!(
        failures.is_empty(),
        "incorrect callback sequences: {failures:?}"
    );
}
