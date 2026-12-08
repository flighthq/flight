//! SDL3-backed gamepad ingress for the winit host.

//! flight-compiler: target-native

// flight-lint: allow-file(contract-vocabulary, f64, hidden-state) SDL is a private native input implementation detail, while Flight input records carry f64 timestamps

use std::collections::BTreeMap;

use flight_input::{
    GamepadAxisKind, GamepadButtonKind, GamepadMapping, InputGamepadAxisData,
    InputGamepadButtonData, InputGamepadConnectData,
};
use sdl3::event::Event;
use sdl3::gamepad::{Axis, Button, Gamepad};
use sdl3::joystick::JoystickId;
use sdl3::{EventPump, GamepadSubsystem, Sdl};

const TRIGGER_PRESS_THRESHOLD: f32 = 0.5;

pub(crate) enum NativeGamepadEvent {
    Axis(InputGamepadAxisData),
    Button {
        data: InputGamepadButtonData,
        pressed: bool,
    },
    Connect(InputGamepadConnectData),
    Disconnect(InputGamepadConnectData),
}

#[derive(Default)]
struct GamepadIds {
    by_flight: BTreeMap<i32, JoystickId>,
    by_sdl: BTreeMap<JoystickId, i32>,
}

/// Private native gamepad pump. SDL supplies only gamepad discovery/events; winit still owns the
/// window and application loop.
pub(crate) struct NativeGamepadBackend {
    _sdl: Sdl,
    subsystem: GamepadSubsystem,
    event_pump: EventPump,
    gamepads: BTreeMap<JoystickId, Gamepad>,
    ids: GamepadIds,
    connected: BTreeMap<i32, InputGamepadConnectData>,
    trigger_buttons: BTreeMap<(i32, i32), bool>,
}

impl NativeGamepadBackend {
    pub(crate) fn new() -> Result<Self, String> {
        let sdl = sdl3::init().map_err(|error| error.to_string())?;
        let subsystem = sdl.gamepad().map_err(|error| error.to_string())?;
        let event_pump = sdl.event_pump().map_err(|error| error.to_string())?;
        let mut backend = Self {
            _sdl: sdl,
            subsystem,
            event_pump,
            gamepads: BTreeMap::new(),
            ids: GamepadIds::default(),
            connected: BTreeMap::new(),
            trigger_buttons: BTreeMap::new(),
        };
        let initial = backend
            .subsystem
            .gamepads()
            .map_err(|error| error.to_string())?;
        for joystick in initial {
            backend.open(joystick)?;
        }
        return Ok(backend);
    }

    pub(crate) fn connected(&self) -> BTreeMap<i32, InputGamepadConnectData> {
        return self.connected.clone();
    }

    pub(crate) fn poll(&mut self) -> Result<Vec<NativeGamepadEvent>, String> {
        let native_events: Vec<Event> = self.event_pump.poll_iter().collect();
        let mut events = Vec::new();
        for event in native_events {
            match event {
                Event::GamepadAdded { which, .. } => {
                    if let Some(data) = self.open(which)? {
                        events.push(NativeGamepadEvent::Connect(data));
                    }
                }
                Event::GamepadRemoved { which, .. } => {
                    if let Some(data) = self.remove(which) {
                        events.push(NativeGamepadEvent::Disconnect(data));
                    }
                }
                Event::GamepadAxisMotion {
                    timestamp,
                    which,
                    axis,
                    value,
                } => self.translate_axis(which, axis, value, timestamp, &mut events),
                Event::GamepadButtonDown {
                    timestamp,
                    which,
                    button,
                } => self.translate_button(which, button, true, timestamp, &mut events),
                Event::GamepadButtonUp {
                    timestamp,
                    which,
                    button,
                } => self.translate_button(which, button, false, timestamp, &mut events),
                _ => {}
            }
        }
        return Ok(events);
    }

    fn open(&mut self, joystick: JoystickId) -> Result<Option<InputGamepadConnectData>, String> {
        if self.gamepads.contains_key(&joystick) {
            return Ok(None);
        }
        let gamepad = self
            .subsystem
            .open(joystick)
            .map_err(|error| error.to_string())?;
        let id = self.ids.connect(joystick);
        let label = gamepad
            .name()
            .unwrap_or_else(|| format!("SDL gamepad {}", self.subsystem.guid_for_id(joystick)));
        let data = InputGamepadConnectData {
            gamepad: id,
            id: label,
            mapping: GamepadMapping::Standard,
        };
        self.gamepads.insert(joystick, gamepad);
        self.connected.insert(id, data.clone());
        return Ok(Some(data));
    }

    fn remove(&mut self, joystick: JoystickId) -> Option<InputGamepadConnectData> {
        self.gamepads.remove(&joystick);
        let id = self.ids.disconnect(joystick)?;
        self.trigger_buttons
            .retain(|(gamepad, _), _| *gamepad != id);
        return self.connected.remove(&id);
    }

    fn translate_axis(
        &mut self,
        joystick: JoystickId,
        axis: Axis,
        value: i16,
        timestamp: u64,
        events: &mut Vec<NativeGamepadEvent>,
    ) {
        let Some(gamepad) = self.ids.get(joystick) else {
            return;
        };
        if let Some(data) = build_axis_data(gamepad, axis, value, timestamp) {
            events.push(NativeGamepadEvent::Axis(data));
            return;
        }
        let Some(data) = build_trigger_data(gamepad, axis, value, timestamp) else {
            return;
        };
        let pressed = data.value >= TRIGGER_PRESS_THRESHOLD;
        let key = (gamepad, data.button);
        let previous = self.trigger_buttons.get(&key).copied().unwrap_or(false);
        if previous == pressed {
            return;
        }
        if pressed {
            self.trigger_buttons.insert(key, true);
        } else {
            self.trigger_buttons.remove(&key);
        }
        events.push(NativeGamepadEvent::Button { data, pressed });
    }

    fn translate_button(
        &self,
        joystick: JoystickId,
        button: Button,
        pressed: bool,
        timestamp: u64,
        events: &mut Vec<NativeGamepadEvent>,
    ) {
        let Some(gamepad) = self.ids.get(joystick) else {
            return;
        };
        let Some(data) = build_button_data(gamepad, button, pressed, timestamp) else {
            return;
        };
        events.push(NativeGamepadEvent::Button { data, pressed });
    }
}

impl GamepadIds {
    fn connect(&mut self, joystick: JoystickId) -> i32 {
        if let Some(id) = self.by_sdl.get(&joystick) {
            return *id;
        }
        let mut id = 0;
        while self.by_flight.contains_key(&id) {
            id += 1;
        }
        self.by_sdl.insert(joystick, id);
        self.by_flight.insert(id, joystick);
        return id;
    }

    fn disconnect(&mut self, joystick: JoystickId) -> Option<i32> {
        let id = self.by_sdl.remove(&joystick)?;
        self.by_flight.remove(&id);
        return Some(id);
    }

    fn get(&self, joystick: JoystickId) -> Option<i32> {
        return self.by_sdl.get(&joystick).copied();
    }
}

fn build_axis_data(
    gamepad: i32,
    axis: Axis,
    value: i16,
    timestamp: u64,
) -> Option<InputGamepadAxisData> {
    let axis = match axis {
        Axis::LeftX => GamepadAxisKind::StickLeftX,
        Axis::LeftY => GamepadAxisKind::StickLeftY,
        Axis::RightX => GamepadAxisKind::StickRightX,
        Axis::RightY => GamepadAxisKind::StickRightY,
        Axis::TriggerLeft | Axis::TriggerRight => return None,
    };
    return Some(InputGamepadAxisData {
        axis: axis as i32,
        gamepad,
        time_stamp: timestamp_milliseconds(timestamp),
        value: normalize_stick(value),
    });
}

fn build_button_data(
    gamepad: i32,
    button: Button,
    pressed: bool,
    timestamp: u64,
) -> Option<InputGamepadButtonData> {
    let button = translate_button(button)?;
    return Some(InputGamepadButtonData {
        button: standard_button_index(button),
        gamepad,
        time_stamp: timestamp_milliseconds(timestamp),
        value: if pressed { 1.0 } else { 0.0 },
    });
}

fn build_trigger_data(
    gamepad: i32,
    axis: Axis,
    value: i16,
    timestamp: u64,
) -> Option<InputGamepadButtonData> {
    let button = match axis {
        Axis::TriggerLeft => GamepadButtonKind::TriggerLeft,
        Axis::TriggerRight => GamepadButtonKind::TriggerRight,
        _ => return None,
    };
    return Some(InputGamepadButtonData {
        button: standard_button_index(button),
        gamepad,
        time_stamp: timestamp_milliseconds(timestamp),
        value: normalize_trigger(value),
    });
}

fn normalize_stick(value: i16) -> f32 {
    return if value < 0 {
        f32::from(value) / 32_768.0
    } else {
        f32::from(value) / 32_767.0
    };
}

fn normalize_trigger(value: i16) -> f32 {
    return f32::from(value.max(0)) / 32_767.0;
}

fn standard_button_index(button: GamepadButtonKind) -> i32 {
    return match button {
        GamepadButtonKind::ButtonSouth => 0,
        GamepadButtonKind::ButtonEast => 1,
        GamepadButtonKind::ButtonWest => 2,
        GamepadButtonKind::ButtonNorth => 3,
        GamepadButtonKind::ShoulderLeft => 4,
        GamepadButtonKind::ShoulderRight => 5,
        GamepadButtonKind::TriggerLeft => 6,
        GamepadButtonKind::TriggerRight => 7,
        GamepadButtonKind::Select => 8,
        GamepadButtonKind::Start => 9,
        GamepadButtonKind::StickLeft => 10,
        GamepadButtonKind::StickRight => 11,
        GamepadButtonKind::DpadUp => 12,
        GamepadButtonKind::DpadDown => 13,
        GamepadButtonKind::DpadLeft => 14,
        GamepadButtonKind::DpadRight => 15,
        GamepadButtonKind::Home => 16,
        GamepadButtonKind::Touchpad => 17,
    };
}

fn timestamp_milliseconds(timestamp_ns: u64) -> f64 {
    return timestamp_ns as f64 / 1_000_000.0;
}

fn translate_button(button: Button) -> Option<GamepadButtonKind> {
    return match button {
        Button::South => Some(GamepadButtonKind::ButtonSouth),
        Button::East => Some(GamepadButtonKind::ButtonEast),
        Button::West => Some(GamepadButtonKind::ButtonWest),
        Button::North => Some(GamepadButtonKind::ButtonNorth),
        Button::Back => Some(GamepadButtonKind::Select),
        Button::Guide => Some(GamepadButtonKind::Home),
        Button::Start => Some(GamepadButtonKind::Start),
        Button::LeftStick => Some(GamepadButtonKind::StickLeft),
        Button::RightStick => Some(GamepadButtonKind::StickRight),
        Button::LeftShoulder => Some(GamepadButtonKind::ShoulderLeft),
        Button::RightShoulder => Some(GamepadButtonKind::ShoulderRight),
        Button::DPadUp => Some(GamepadButtonKind::DpadUp),
        Button::DPadDown => Some(GamepadButtonKind::DpadDown),
        Button::DPadLeft => Some(GamepadButtonKind::DpadLeft),
        Button::DPadRight => Some(GamepadButtonKind::DpadRight),
        Button::Touchpad => Some(GamepadButtonKind::Touchpad),
        Button::Misc1
        | Button::Misc2
        | Button::Misc3
        | Button::Misc4
        | Button::Misc5
        | Button::Misc6
        | Button::RightPaddle1
        | Button::LeftPaddle1
        | Button::RightPaddle2
        | Button::LeftPaddle2 => None,
    };
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn normalizes_sticks_triggers_and_timestamps() {
        for (axis, expected) in [
            (Axis::LeftX, GamepadAxisKind::StickLeftX),
            (Axis::LeftY, GamepadAxisKind::StickLeftY),
            (Axis::RightX, GamepadAxisKind::StickRightX),
            (Axis::RightY, GamepadAxisKind::StickRightY),
        ] {
            let data = build_axis_data(2, axis, i16::MIN, 12_500_000).unwrap();
            assert_eq!(data.axis, expected as i32);
            assert_eq!(data.value, -1.0);
            assert_eq!(data.time_stamp, 12.5);
        }
        assert_eq!(normalize_stick(i16::MAX), 1.0);
        assert_eq!(normalize_trigger(i16::MIN), 0.0);
        assert_eq!(normalize_trigger(i16::MAX), 1.0);
    }

    #[test]
    fn assigns_dense_reusable_ids() {
        let mut ids = GamepadIds::default();
        assert_eq!(ids.connect(JoystickId::new(71)), 0);
        assert_eq!(ids.connect(JoystickId::new(99)), 1);
        assert_eq!(ids.connect(JoystickId::new(71)), 0);
        assert_eq!(ids.disconnect(JoystickId::new(71)), Some(0));
        assert_eq!(ids.connect(JoystickId::new(123)), 0);
    }

    #[test]
    fn maps_standard_buttons_and_ignores_extensions() {
        for (button, expected) in [
            (Button::South, 0),
            (Button::East, 1),
            (Button::West, 2),
            (Button::North, 3),
            (Button::LeftShoulder, 4),
            (Button::RightShoulder, 5),
            (Button::Back, 8),
            (Button::Start, 9),
            (Button::LeftStick, 10),
            (Button::RightStick, 11),
            (Button::DPadUp, 12),
            (Button::DPadDown, 13),
            (Button::DPadLeft, 14),
            (Button::DPadRight, 15),
            (Button::Guide, 16),
            (Button::Touchpad, 17),
        ] {
            let pressed = build_button_data(4, button, true, 2_000_000).unwrap();
            assert_eq!(pressed.button, expected);
            assert_eq!(pressed.value, 1.0);
            assert_eq!(pressed.time_stamp, 2.0);
        }
        assert!(build_button_data(4, Button::Misc1, true, 0).is_none());
        assert_eq!(
            build_trigger_data(4, Axis::TriggerRight, i16::MAX, 0)
                .unwrap()
                .button,
            7
        );
    }
}
