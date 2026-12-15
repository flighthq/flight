//! flight-compiler: target-native

use std::sync::{Arc, Mutex};

use flight_host::{InputIngressSource, ProviderRef};
use flight_input::contract::*;
use flight_signals::connect_signal;

fn create_source() -> InputIngressSource {
    return InputIngressSource {
        provider: identity(),
        handle: identity(),
    };
}

#[derive(Clone)]
struct Recorder {
    attachments: Arc<Mutex<Vec<(String, InputIngressSource)>>>,
    releases: Arc<Mutex<Vec<String>>>,
    sinks: Arc<Mutex<Vec<InputIngressSink>>>,
}

fn create_recorder() -> Recorder {
    return Recorder {
        attachments: Arc::new(Mutex::new(Vec::new())),
        releases: Arc::new(Mutex::new(Vec::new())),
        sinks: Arc::new(Mutex::new(Vec::new())),
    };
}

fn recording_host(recorder: Recorder) -> HostInputIngressCapability {
    let attach = |kind: &'static str| -> InputIngressAttach {
        let recorded = recorder.clone();
        return Arc::new(
            move |source: &InputIngressSource,
                  sink: InputIngressSink,
                  _options: Option<&AttachInputOptions>| {
                recorded
                    .attachments
                    .lock()
                    .unwrap()
                    .push((kind.to_string(), source.clone()));
                recorded.sinks.lock().unwrap().push(sink);
                let releases = recorded.releases.clone();
                let release: InputIngressRelease = Arc::new(move || {
                    releases.lock().unwrap().push(kind.to_string());
                });
                return release;
            },
        );
    };
    return HostInputIngressCapability {
        provider: identity(),
        attach_gamepad: attach("gamepad"),
        attach_keyboard: attach("keyboard"),
        attach_pointer: attach("pointer"),
        attach_relative_pointer: attach("relativePointer"),
        attach_text: attach("text"),
        attach_wheel: attach("wheel"),
    };
}

fn pointer_data(x: f64, y: f64, width: f64, height: f64) -> InputPointerData {
    return InputPointerData {
        alt_key: false,
        button: 0,
        buttons: 1,
        ctrl_key: false,
        delta_x: 0.0,
        delta_y: 0.0,
        device_id: -1,
        height,
        is_primary: true,
        meta_key: false,
        pointer_id: 1,
        pointer_type: PointerType::Touch,
        pressure: 0.5,
        shift_key: false,
        tilt_x: 0.0,
        tilt_y: 0.0,
        time_stamp: 0.0,
        twist: 0.0,
        wheel_mode: MouseWheelMode::Unknown,
        width,
        x,
        y,
    };
}

fn keyboard_data(key_code: i32) -> InputKeyboardData {
    return InputKeyboardData {
        alt_key: false,
        caps_lock: false,
        code: String::new(),
        ctrl_key: false,
        key: String::new(),
        key_code,
        location: 0,
        meta_key: false,
        modifier: 0,
        num_lock: false,
        repeat: false,
        shift_key: false,
        time_stamp: 0.0,
    };
}

mod attach_gamepad_input {
    use super::*;

    #[test]
    fn binds_the_exact_source_through_the_ingress_provider() {
        let recorder = create_recorder();
        let host = recording_host(recorder.clone());
        let manager = create_input_manager();
        let source: InputIngressSource = create_source();
        attach_gamepad_input(&host, &manager, &source, None);
        let attachments = recorder.attachments.lock().unwrap();
        assert_eq!(attachments.len(), 1);
        assert_eq!(attachments[0].0, "gamepad");
        let attached: InputIngressSource = attachments[0].1.clone();
        assert!(Arc::ptr_eq(&attached.handle, &source.handle));
    }
}

mod attach_keyboard_input {
    use super::*;

    #[test]
    fn forwards_normalized_events_and_respects_the_enabled_flag() {
        let recorder = create_recorder();
        let host = recording_host(recorder.clone());
        let manager = create_input_manager();
        let events: Arc<Mutex<Vec<&str>>> = Arc::new(Mutex::new(Vec::new()));
        let captured = events.clone();
        connect_signal(
            &manager.read().unwrap().on_key_down.clone(),
            Arc::new(move |_data: &InputKeyboardData| captured.lock().unwrap().push("key")),
            None,
        );
        attach_keyboard_input(&host, &manager, &create_source(), None);
        let sink = recorder.sinks.lock().unwrap()[0].clone();
        (sink.key_down)(&keyboard_data(65));
        dispatch_input_key_down(&manager, &keyboard_data(66));
        assert_eq!(events.lock().unwrap().len(), 2);

        manager.write().unwrap().enabled = false;
        (sink.key_down)(&keyboard_data(65));
        dispatch_input_key_down(&manager, &keyboard_data(66));
        assert_eq!(events.lock().unwrap().len(), 2);
    }
}

mod attach_pointer_input {
    use super::*;

    #[test]
    fn forwards_pointer_position_and_contact_size_as_exact_doubles() {
        // 0.1 has no exact f32 and f32 spacing at 1e9 is 64: both survive only as doubles.
        let recorder = create_recorder();
        let host = recording_host(recorder.clone());
        let manager = create_input_manager();
        let seen = Arc::new(Mutex::new(Vec::new()));
        let captured = seen.clone();
        connect_signal(
            &manager.read().unwrap().on_pointer_down.clone(),
            Arc::new(move |data: &InputPointerData| {
                captured.lock().unwrap().push((
                    data.x,
                    data.y,
                    data.width,
                    data.height,
                    data.pointer_type,
                ));
            }),
            None,
        );
        attach_pointer_input(&host, &manager, &create_source(), None);
        let sink = recorder.sinks.lock().unwrap()[0].clone();

        let data = pointer_data(0.1, 1_000_000_000.5, 0.1, 1_000_000_000.5);
        (sink.pointer_down)(&data);
        dispatch_input_pointer_down(&manager, &data);

        assert_eq!(
            *seen.lock().unwrap(),
            [
                (
                    0.1,
                    1_000_000_000.5,
                    0.1,
                    1_000_000_000.5,
                    PointerType::Touch
                ),
                (
                    0.1,
                    1_000_000_000.5,
                    0.1,
                    1_000_000_000.5,
                    PointerType::Touch
                ),
            ]
        );
    }

    #[test]
    fn forwards_a_pointer_enter_with_its_device_while_enabled() {
        let recorder = create_recorder();
        let host = recording_host(recorder.clone());
        let manager = create_input_manager();
        let seen = Arc::new(Mutex::new(Vec::new()));
        let captured = seen.clone();
        connect_signal(
            &manager.read().unwrap().on_pointer_enter.clone(),
            Arc::new(move |data: &InputPointerData| {
                captured.lock().unwrap().push((data.x, data.device_id));
            }),
            None,
        );
        attach_pointer_input(&host, &manager, &create_source(), None);
        let sink = recorder.sinks.lock().unwrap()[0].clone();
        let mut data = pointer_data(7.0, 4.0, 1.0, 1.0);
        data.device_id = 2;
        (sink.pointer_enter)(&data);
        manager.write().unwrap().enabled = false;
        (sink.pointer_enter)(&data);

        assert_eq!(*seen.lock().unwrap(), [(7.0, 2)]);
    }

    #[test]
    fn forwards_a_pointer_leave_with_its_device_while_enabled() {
        let recorder = create_recorder();
        let host = recording_host(recorder.clone());
        let manager = create_input_manager();
        let seen = Arc::new(Mutex::new(Vec::new()));
        let captured = seen.clone();
        connect_signal(
            &manager.read().unwrap().on_pointer_leave.clone(),
            Arc::new(move |data: &InputPointerData| {
                captured.lock().unwrap().push((data.x, data.device_id));
            }),
            None,
        );
        attach_pointer_input(&host, &manager, &create_source(), None);
        let sink = recorder.sinks.lock().unwrap()[0].clone();
        let mut data = pointer_data(12.0, 4.0, 1.0, 1.0);
        data.device_id = 3;
        (sink.pointer_leave)(&data);
        manager.write().unwrap().enabled = false;
        (sink.pointer_leave)(&data);

        assert_eq!(*seen.lock().unwrap(), [(12.0, 3)]);
    }

    #[test]
    fn reattaching_the_same_source_releases_the_old_origin_once() {
        let recorder = create_recorder();
        let host = recording_host(recorder.clone());
        let manager = create_input_manager();
        let source = create_source();
        attach_pointer_input(&host, &manager, &source, None);
        attach_pointer_input(&host, &manager, &source, None);
        assert_eq!(
            *recorder.releases.lock().unwrap(),
            vec!["pointer".to_string()]
        );
        detach_pointer_input(&manager, &source);
        detach_pointer_input(&manager, &source);
        assert_eq!(recorder.releases.lock().unwrap().len(), 2);
    }
}

mod attach_relative_pointer_input {
    use super::*;

    #[test]
    fn binds_relative_pointer_ingress() {
        let recorder = create_recorder();
        let host = recording_host(recorder.clone());
        attach_relative_pointer_input(&host, &create_input_manager(), &create_source(), None);
        assert_eq!(recorder.attachments.lock().unwrap()[0].0, "relativePointer");
    }
}

mod attach_text_input {
    use super::*;

    #[test]
    fn binds_text_ingress() {
        let recorder = create_recorder();
        let host = recording_host(recorder.clone());
        attach_text_input(&host, &create_input_manager(), &create_source(), None);
        assert_eq!(recorder.attachments.lock().unwrap()[0].0, "text");
    }
}

mod attach_wheel_input {
    use super::*;

    #[test]
    fn binds_wheel_ingress() {
        let recorder = create_recorder();
        let host = recording_host(recorder.clone());
        attach_wheel_input(&host, &create_input_manager(), &create_source(), None);
        assert_eq!(recorder.attachments.lock().unwrap()[0].0, "wheel");
    }
}

mod detach_gamepad_input {
    use super::*;

    #[test]
    fn releases_the_attachment() {
        let recorder = create_recorder();
        let host = recording_host(recorder.clone());
        let manager = create_input_manager();
        let source = create_source();
        attach_gamepad_input(&host, &manager, &source, None);
        detach_gamepad_input(&manager, &source);
        detach_gamepad_input(&manager, &source);
        assert_eq!(
            *recorder.releases.lock().unwrap(),
            vec!["gamepad".to_string()]
        );
    }
}

mod detach_keyboard_input {
    use super::*;

    #[test]
    fn ends_only_its_own_binding() {
        let recorder = create_recorder();
        let host = recording_host(recorder.clone());
        let manager = create_input_manager();
        let kept = create_source();
        let dropped = create_source();
        attach_keyboard_input(&host, &manager, &kept, None);
        attach_keyboard_input(&host, &manager, &dropped, None);
        detach_keyboard_input(&manager, &dropped);
        assert_eq!(recorder.releases.lock().unwrap().len(), 1);
        detach_keyboard_input(&manager, &kept);
        assert_eq!(recorder.releases.lock().unwrap().len(), 2);
    }
}

mod detach_pointer_input {
    use super::*;

    #[test]
    fn is_idempotent_when_never_attached() {
        let manager = create_input_manager();
        detach_pointer_input(&manager, &create_source());
        detach_pointer_input(&manager, &create_source());
    }
}

mod detach_relative_pointer_input {
    use super::*;

    #[test]
    fn releases_relative_pointer_ingress() {
        let recorder = create_recorder();
        let host = recording_host(recorder.clone());
        let manager = create_input_manager();
        let source = create_source();
        attach_relative_pointer_input(&host, &manager, &source, None);
        detach_relative_pointer_input(&manager, &source);
        assert_eq!(recorder.releases.lock().unwrap().len(), 1);
    }
}

mod detach_text_input {
    use super::*;

    #[test]
    fn releases_text_ingress() {
        let recorder = create_recorder();
        let host = recording_host(recorder.clone());
        let manager = create_input_manager();
        let source = create_source();
        attach_text_input(&host, &manager, &source, None);
        detach_text_input(&manager, &source);
        assert_eq!(recorder.releases.lock().unwrap().len(), 1);
    }
}

mod detach_wheel_input {
    use super::*;

    #[test]
    fn releases_wheel_ingress() {
        let recorder = create_recorder();
        let host = recording_host(recorder.clone());
        let manager = create_input_manager();
        let source = create_source();
        attach_wheel_input(&host, &manager, &source, None);
        detach_wheel_input(&manager, &source);
        assert_eq!(recorder.releases.lock().unwrap().len(), 1);
    }
}

mod dispatch_input_pointer_enter {
    use super::*;

    #[test]
    fn emits_on_pointer_enter_only_while_the_manager_is_enabled() {
        let manager = create_input_manager();
        let seen = Arc::new(Mutex::new(Vec::new()));
        let captured = seen.clone();
        connect_signal(
            &manager.read().unwrap().on_pointer_enter.clone(),
            Arc::new(move |data: &InputPointerData| captured.lock().unwrap().push(data.x)),
            None,
        );
        dispatch_input_pointer_enter(&manager, &pointer_data(5.0, 6.0, 1.0, 1.0));
        manager.write().unwrap().enabled = false;
        dispatch_input_pointer_enter(&manager, &pointer_data(7.0, 6.0, 1.0, 1.0));
        assert_eq!(*seen.lock().unwrap(), [5.0]);
    }
}

mod dispatch_input_pointer_leave {
    use super::*;

    #[test]
    fn emits_on_pointer_leave_only_while_the_manager_is_enabled() {
        let manager = create_input_manager();
        let seen = Arc::new(Mutex::new(Vec::new()));
        let captured = seen.clone();
        connect_signal(
            &manager.read().unwrap().on_pointer_leave.clone(),
            Arc::new(move |data: &InputPointerData| captured.lock().unwrap().push(data.x)),
            None,
        );
        dispatch_input_pointer_leave(&manager, &pointer_data(5.0, 6.0, 1.0, 1.0));
        manager.write().unwrap().enabled = false;
        dispatch_input_pointer_leave(&manager, &pointer_data(7.0, 6.0, 1.0, 1.0));
        assert_eq!(*seen.lock().unwrap(), [5.0]);
    }
}

mod explicit_input_ingress_parameter {
    use super::*;

    #[test]
    fn passes_each_exact_source_identity_through_all_six_families_and_releases_each_once() {
        let recorder = create_recorder();
        let host = recording_host(recorder.clone());
        let manager = create_input_manager();
        let sources = [
            create_source(),
            create_source(),
            create_source(),
            create_source(),
            create_source(),
            create_source(),
        ];
        attach_gamepad_input(&host, &manager, &sources[0], None);
        attach_keyboard_input(&host, &manager, &sources[1], None);
        attach_pointer_input(&host, &manager, &sources[2], None);
        attach_relative_pointer_input(&host, &manager, &sources[3], None);
        attach_text_input(&host, &manager, &sources[4], None);
        attach_wheel_input(&host, &manager, &sources[5], None);
        let attachments = recorder.attachments.lock().unwrap().clone();
        assert_eq!(attachments.len(), 6);
        for index in 0..attachments.len() {
            let attached: InputIngressSource = attachments[index].1.clone();
            let expected: InputIngressSource = sources[index].clone();
            assert!(Arc::ptr_eq(&attached.handle, &expected.handle));
        }
        detach_gamepad_input(&manager, &sources[0]);
        detach_keyboard_input(&manager, &sources[1]);
        detach_pointer_input(&manager, &sources[2]);
        detach_relative_pointer_input(&manager, &sources[3]);
        detach_text_input(&manager, &sources[4]);
        detach_wheel_input(&manager, &sources[5]);
        detach_gamepad_input(&manager, &sources[0]);
        detach_keyboard_input(&manager, &sources[1]);
        detach_pointer_input(&manager, &sources[2]);
        detach_relative_pointer_input(&manager, &sources[3]);
        detach_text_input(&manager, &sources[4]);
        detach_wheel_input(&manager, &sources[5]);
        assert_eq!(recorder.releases.lock().unwrap().len(), 6);
    }
}

mod provider_identity {
    use super::*;

    fn host_with(provider: ProviderRef, attach: InputIngressAttach) -> HostInputIngressCapability {
        return HostInputIngressCapability {
            provider,
            attach_gamepad: attach.clone(),
            attach_keyboard: attach.clone(),
            attach_pointer: attach.clone(),
            attach_relative_pointer: attach.clone(),
            attach_text: attach.clone(),
            attach_wheel: attach,
        };
    }

    #[test]
    fn facets_from_one_provider_share_identity_and_distinct_providers_stay_distinct() {
        let provider: ProviderRef = identity();
        let callback: InputIngressRelease = Arc::new(|| {});
        let attach: InputIngressAttach = Arc::new(
            move |_source: &InputIngressSource,
                  _sink: InputIngressSink,
                  _options: Option<&AttachInputOptions>| {
                return callback.clone();
            },
        );
        let first = host_with(provider.clone(), attach.clone());
        let second = host_with(provider, attach.clone());
        assert!(Arc::ptr_eq(&first.provider, &second.provider));
        assert!(Arc::ptr_eq(&first.attach_gamepad, &second.attach_gamepad));

        let other = host_with(identity(), attach);
        assert!(!Arc::ptr_eq(&first.provider, &other.provider));
    }
}

mod play_input_gamepad_rumble {
    use super::*;

    #[test]
    fn delegates_the_gamepad_and_options_to_the_capability() {
        let capability = HostInputGamepadRumbleCapability {
            provider: identity(),
            play: Arc::new(|gamepad, options| {
                return gamepad == 2
                    && (
                        options.duration_ms,
                        options.strong_magnitude,
                        options.weak_magnitude,
                    ) == (120.0, 0.75, 0.25);
            }),
            reset: Arc::new(|_| false),
        };
        let options = GamepadRumbleOptions {
            duration_ms: 120.0,
            strong_magnitude: 0.75,
            weak_magnitude: 0.25,
        };
        assert!(play_input_gamepad_rumble(&capability, 2, &options));
        assert!(!play_input_gamepad_rumble(&capability, 3, &options));
    }
}

mod reset_input_gamepad_rumble {
    use super::*;

    #[test]
    fn delegates_the_gamepad_to_the_capability() {
        let capability = HostInputGamepadRumbleCapability {
            provider: identity(),
            play: Arc::new(|_, _| false),
            reset: Arc::new(|gamepad| gamepad == 1),
        };
        assert!(reset_input_gamepad_rumble(&capability, 1));
        assert!(!reset_input_gamepad_rumble(&capability, 0));
    }
}

mod set_input_cursor_position {
    use super::*;

    #[test]
    fn delegates_the_source_and_logical_position_to_the_capability() {
        let source = create_source();
        let expected_source = source.clone();
        let capability = HostInputCursorPositionCapability {
            provider: identity(),
            set_position: Arc::new(move |source, x, y| {
                assert!(Arc::ptr_eq(&source.provider, &expected_source.provider));
                assert!(Arc::ptr_eq(&source.handle, &expected_source.handle));
                return (x, y) == (12.5, 34.0);
            }),
        };
        assert!(set_input_cursor_position(&capability, &source, 12.5, 34.0));
        assert!(!set_input_cursor_position(&capability, &source, 0.0, 0.0));
    }
}

mod set_input_text_candidate_rectangle {
    use super::*;

    #[test]
    fn delegates_the_source_and_rectangle_to_the_capability() {
        let source = create_source();
        let expected_source = source.clone();
        let rectangle = InputTextCandidateRectangle {
            height: 78.0,
            width: 56.0,
            x: 12.0,
            y: 34.0,
        };
        let capability = HostInputTextInputCapability {
            provider: identity(),
            set_candidate_rectangle: Arc::new(move |source, rectangle| {
                assert!(Arc::ptr_eq(&source.provider, &expected_source.provider));
                assert!(Arc::ptr_eq(&source.handle, &expected_source.handle));
                assert_eq!(
                    rectangle,
                    &InputTextCandidateRectangle {
                        height: 78.0,
                        width: 56.0,
                        x: 12.0,
                        y: 34.0,
                    }
                );
                true
            }),
        };
        assert!(set_input_text_candidate_rectangle(
            &capability,
            &source,
            &rectangle
        ));
    }
}

// An identity-bearing payload: each call allocates a distinct object on every target (an array in
// TypeScript), as a platform handle is. A unit payload has no identity once lowered.
fn identity() -> Arc<Vec<i32>> {
    return Arc::new(Vec::new());
}
