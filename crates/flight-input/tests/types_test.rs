//! flight-compiler: target-native

use flight_input::contract::*;

mod gamepad_axis_kind {
    use super::*;

    #[test]
    fn looks_up_exact_axis_keys_as_native_discriminants() {
        for (key, index, axis) in [
            ("StickLeftX", 0, GamepadAxisKind::StickLeftX),
            ("StickLeftY", 1, GamepadAxisKind::StickLeftY),
            ("StickRightX", 2, GamepadAxisKind::StickRightX),
            ("StickRightY", 3, GamepadAxisKind::StickRightY),
        ] {
            assert_eq!(flight_input::gamepad_axis_kind(key), Some(axis as u32));
            assert_eq!(
                get_gamepad_axis_name(GamepadMapping::Standard, index),
                Some(axis)
            );
        }
        for key in ["stickLeftX", "StickLeftZ", "", "Unknown"] {
            assert_eq!(flight_input::gamepad_axis_kind(key), None);
        }
    }
}

mod gamepad_button_kind {
    use super::*;

    #[test]
    fn looks_up_exact_button_keys_as_native_discriminants() {
        for (value, string) in BUTTON_KIND_LABELS {
            assert_eq!(
                flight_input::gamepad_button_kind(string),
                Some(value as u32)
            );
        }
    }

    #[test]
    fn rejects_unknown_button_namespace_keys() {
        for key in ["buttonEast", "ButtonUp", "ButtonEast ", "", "Unknown"] {
            assert_eq!(flight_input::gamepad_button_kind(key), None);
        }
    }
}

mod gamepad_mapping {
    use super::*;

    #[test]
    fn looks_up_exact_mapping_keys_as_native_discriminants() {
        for (key, mapping) in [
            ("Standard", GamepadMapping::Standard),
            ("Raw", GamepadMapping::Raw),
            ("Unspecified", GamepadMapping::Unspecified),
        ] {
            assert_eq!(flight_input::gamepad_mapping(key), Some(mapping as u32));
        }
        for key in ["standard", "raw", "unspecified", "", "Unknown"] {
            assert_eq!(flight_input::gamepad_mapping(key), None);
        }
    }
}

mod get_gamepad_axis_kind_string {
    use super::*;

    #[test]
    fn returns_every_exact_ts_value() {
        let cases: [(GamepadAxisKind, &str); 4] = [
            (GamepadAxisKind::StickLeftX, "StickLeftX"),
            (GamepadAxisKind::StickLeftY, "StickLeftY"),
            (GamepadAxisKind::StickRightX, "StickRightX"),
            (GamepadAxisKind::StickRightY, "StickRightY"),
        ];
        for (value, string) in cases {
            assert_eq!(get_gamepad_axis_kind_string(value), string);
        }
    }
}

mod get_gamepad_button_kind_string {
    use super::*;

    #[test]
    fn returns_every_exact_ts_value() {
        for (value, string) in BUTTON_KIND_LABELS {
            assert_eq!(get_gamepad_button_kind_string(value), string);
        }
    }
}

mod get_gamepad_mapping_string {
    use super::*;

    #[test]
    fn returns_the_exact_ts_mapping_strings_including_the_empty_one() {
        assert_eq!(
            get_gamepad_mapping_string(GamepadMapping::Standard),
            "standard"
        );
        assert_eq!(get_gamepad_mapping_string(GamepadMapping::Raw), "raw");
        assert_eq!(get_gamepad_mapping_string(GamepadMapping::Unspecified), "");
    }
}

mod get_input_pointer_lock_exit_reason_string {
    use super::*;

    #[test]
    fn returns_every_exact_ts_reason() {
        assert_eq!(
            get_input_pointer_lock_exit_reason_string(InputPointerLockExitReason::Ok),
            "ok"
        );
        assert_eq!(
            get_input_pointer_lock_exit_reason_string(InputPointerLockExitReason::ApiUnavailable),
            "api-unavailable"
        );
        assert_eq!(
            get_input_pointer_lock_exit_reason_string(InputPointerLockExitReason::OperationFailed),
            "operation-failed"
        );
    }
}

mod get_input_pointer_lock_request_reason_string {
    use super::*;

    #[test]
    fn returns_every_exact_ts_reason() {
        assert_eq!(
            get_input_pointer_lock_request_reason_string(InputPointerLockRequestReason::Ok),
            "ok"
        );
        assert_eq!(
            get_input_pointer_lock_request_reason_string(
                InputPointerLockRequestReason::ApiUnavailable
            ),
            "api-unavailable"
        );
        assert_eq!(
            get_input_pointer_lock_request_reason_string(InputPointerLockRequestReason::Denied),
            "denied"
        );
        assert_eq!(
            get_input_pointer_lock_request_reason_string(
                InputPointerLockRequestReason::OperationFailed
            ),
            "operation-failed"
        );
        assert_eq!(
            get_input_pointer_lock_request_reason_string(
                InputPointerLockRequestReason::TargetNotFound
            ),
            "target-not-found"
        );
    }
}

mod get_mouse_wheel_mode_string {
    use super::*;

    #[test]
    fn returns_every_exact_ts_value() {
        let cases: [(MouseWheelMode, &str); 4] = [
            (MouseWheelMode::Lines, "lines"),
            (MouseWheelMode::Pages, "pages"),
            (MouseWheelMode::Pixels, "pixels"),
            (MouseWheelMode::Unknown, "unknown"),
        ];
        for (value, string) in cases {
            assert_eq!(get_mouse_wheel_mode_string(value), string);
        }
    }
}

mod get_pointer_type_string {
    use super::*;

    #[test]
    fn returns_every_exact_ts_value() {
        let cases: [(PointerType, &str); 4] = [
            (PointerType::Mouse, "mouse"),
            (PointerType::Pen, "pen"),
            (PointerType::Touch, "touch"),
            (PointerType::Unknown, "unknown"),
        ];
        for (value, string) in cases {
            assert_eq!(get_pointer_type_string(value), string);
        }
    }
}

mod input_pointer_data {
    use super::*;

    #[test]
    fn defaults_to_an_unreported_device() {
        let data = InputPointerData::default();
        assert_eq!(data.device_id, -1);
        assert_eq!(data.pointer_id, 0);
        assert_eq!(data.pointer_type, PointerType::Unknown);
    }
}

mod input_text_data {
    use super::*;

    #[test]
    fn defaults_to_an_unavailable_composition_selection() {
        let data = InputTextData::default();
        assert_eq!(data.selection_begin_index, -1);
        assert_eq!(data.selection_end_index, -1);
    }
}

mod parse_gamepad_axis_kind {
    use super::*;

    #[test]
    fn round_trips_exact_strings_and_rejects_others() {
        let values = [
            GamepadAxisKind::StickLeftX,
            GamepadAxisKind::StickLeftY,
            GamepadAxisKind::StickRightX,
            GamepadAxisKind::StickRightY,
        ];
        for value in values {
            assert_eq!(
                parse_gamepad_axis_kind(get_gamepad_axis_kind_string(value)),
                Some(value)
            );
        }
        assert_eq!(parse_gamepad_axis_kind("stickleftx"), None);
    }
}

mod parse_gamepad_button_kind {
    use super::*;

    #[test]
    fn round_trips_every_exact_string_and_rejects_others() {
        let values = [
            GamepadButtonKind::ButtonEast,
            GamepadButtonKind::ButtonNorth,
            GamepadButtonKind::ButtonSouth,
            GamepadButtonKind::ButtonWest,
            GamepadButtonKind::DpadDown,
            GamepadButtonKind::DpadLeft,
            GamepadButtonKind::DpadRight,
            GamepadButtonKind::DpadUp,
            GamepadButtonKind::Home,
            GamepadButtonKind::Select,
            GamepadButtonKind::ShoulderLeft,
            GamepadButtonKind::ShoulderRight,
            GamepadButtonKind::Start,
            GamepadButtonKind::StickLeft,
            GamepadButtonKind::StickRight,
            GamepadButtonKind::Touchpad,
            GamepadButtonKind::TriggerLeft,
            GamepadButtonKind::TriggerRight,
            GamepadButtonKind::Misc1,
            GamepadButtonKind::Misc2,
            GamepadButtonKind::Misc3,
            GamepadButtonKind::Misc4,
            GamepadButtonKind::Misc5,
            GamepadButtonKind::Misc6,
            GamepadButtonKind::RightPaddle1,
            GamepadButtonKind::LeftPaddle1,
            GamepadButtonKind::RightPaddle2,
            GamepadButtonKind::LeftPaddle2,
        ];
        for value in values {
            assert_eq!(
                parse_gamepad_button_kind(get_gamepad_button_kind_string(value)),
                Some(value)
            );
        }
        assert_eq!(parse_gamepad_button_kind("Button"), None);
    }
}

mod parse_gamepad_mapping {
    use super::*;

    #[test]
    fn round_trips_standard_raw_and_empty_and_rejects_others() {
        assert_eq!(
            parse_gamepad_mapping("standard"),
            Some(GamepadMapping::Standard)
        );
        assert_eq!(parse_gamepad_mapping("raw"), Some(GamepadMapping::Raw));
        assert_eq!(parse_gamepad_mapping(""), Some(GamepadMapping::Unspecified));
        assert_eq!(parse_gamepad_mapping("other"), None);
    }
}

mod parse_input_pointer_lock_exit_reason {
    use super::*;

    #[test]
    fn round_trips_exact_strings_and_rejects_others() {
        let values = [
            InputPointerLockExitReason::Ok,
            InputPointerLockExitReason::ApiUnavailable,
            InputPointerLockExitReason::OperationFailed,
        ];
        for value in values {
            assert_eq!(
                parse_input_pointer_lock_exit_reason(get_input_pointer_lock_exit_reason_string(
                    value
                )),
                Some(value)
            );
        }
        assert_eq!(parse_input_pointer_lock_exit_reason("denied"), None);
    }
}

mod parse_input_pointer_lock_request_reason {
    use super::*;

    #[test]
    fn round_trips_exact_strings_and_rejects_others() {
        let values = [
            InputPointerLockRequestReason::Ok,
            InputPointerLockRequestReason::ApiUnavailable,
            InputPointerLockRequestReason::Denied,
            InputPointerLockRequestReason::OperationFailed,
            InputPointerLockRequestReason::TargetNotFound,
        ];
        for value in values {
            assert_eq!(
                parse_input_pointer_lock_request_reason(
                    get_input_pointer_lock_request_reason_string(value)
                ),
                Some(value)
            );
        }
        assert_eq!(parse_input_pointer_lock_request_reason("missing"), None);
    }
}

mod parse_mouse_wheel_mode {
    use super::*;

    #[test]
    fn round_trips_exact_strings_and_rejects_others() {
        let values = [
            MouseWheelMode::Lines,
            MouseWheelMode::Pages,
            MouseWheelMode::Pixels,
            MouseWheelMode::Unknown,
        ];
        for value in values {
            assert_eq!(
                parse_mouse_wheel_mode(get_mouse_wheel_mode_string(value)),
                Some(value)
            );
        }
        assert_eq!(parse_mouse_wheel_mode("delta"), None);
    }
}

mod parse_pointer_type {
    use super::*;

    #[test]
    fn round_trips_exact_strings_and_rejects_others() {
        let values = [
            PointerType::Mouse,
            PointerType::Pen,
            PointerType::Touch,
            PointerType::Unknown,
        ];
        for value in values {
            assert_eq!(
                parse_pointer_type(get_pointer_type_string(value)),
                Some(value)
            );
        }
        assert_eq!(parse_pointer_type("stylus"), None);
    }
}

const BUTTON_KIND_LABELS: [(GamepadButtonKind, &str); 28] = [
    (GamepadButtonKind::ButtonEast, "ButtonEast"),
    (GamepadButtonKind::ButtonNorth, "ButtonNorth"),
    (GamepadButtonKind::ButtonSouth, "ButtonSouth"),
    (GamepadButtonKind::ButtonWest, "ButtonWest"),
    (GamepadButtonKind::DpadDown, "DpadDown"),
    (GamepadButtonKind::DpadLeft, "DpadLeft"),
    (GamepadButtonKind::DpadRight, "DpadRight"),
    (GamepadButtonKind::DpadUp, "DpadUp"),
    (GamepadButtonKind::Home, "Home"),
    (GamepadButtonKind::Select, "Select"),
    (GamepadButtonKind::ShoulderLeft, "ShoulderLeft"),
    (GamepadButtonKind::ShoulderRight, "ShoulderRight"),
    (GamepadButtonKind::Start, "Start"),
    (GamepadButtonKind::StickLeft, "StickLeft"),
    (GamepadButtonKind::StickRight, "StickRight"),
    (GamepadButtonKind::Touchpad, "Touchpad"),
    (GamepadButtonKind::TriggerLeft, "TriggerLeft"),
    (GamepadButtonKind::TriggerRight, "TriggerRight"),
    (GamepadButtonKind::Misc1, "Misc1"),
    (GamepadButtonKind::Misc2, "Misc2"),
    (GamepadButtonKind::Misc3, "Misc3"),
    (GamepadButtonKind::Misc4, "Misc4"),
    (GamepadButtonKind::Misc5, "Misc5"),
    (GamepadButtonKind::Misc6, "Misc6"),
    (GamepadButtonKind::RightPaddle1, "RightPaddle1"),
    (GamepadButtonKind::LeftPaddle1, "LeftPaddle1"),
    (GamepadButtonKind::RightPaddle2, "RightPaddle2"),
    (GamepadButtonKind::LeftPaddle2, "LeftPaddle2"),
];
