//! SDL3-backed gamepad ingress for the windowless service host.

//! flight-compiler: target-native

// flight-lint: allow-file(contract-vocabulary, f64, hidden-state) SDL is a private native input implementation detail, while Flight input records carry f64 timestamps

use std::collections::{BTreeMap, BTreeSet};

use flight_input::{
    GamepadAxisKind, GamepadButtonKind, GamepadMapping, GamepadRumbleOptions, InputGamepadAxisData,
    InputGamepadButtonData, InputGamepadConnectData,
};
use sdl3::gamepad::{Axis, Button, Gamepad};
use sdl3::joystick::{Joystick, JoystickId};
use sdl3::{GamepadSubsystem, JoystickSubsystem, Sdl};

const TRIGGER_PRESS_THRESHOLD: f32 = 0.5;
const STANDARD_AXES: [Axis; 6] = [
    Axis::LeftX,
    Axis::LeftY,
    Axis::RightX,
    Axis::RightY,
    Axis::TriggerLeft,
    Axis::TriggerRight,
];
const STANDARD_BUTTONS: [Button; 26] = [
    Button::North,
    Button::East,
    Button::South,
    Button::West,
    Button::Back,
    Button::Guide,
    Button::Start,
    Button::LeftStick,
    Button::RightStick,
    Button::LeftShoulder,
    Button::RightShoulder,
    Button::DPadUp,
    Button::DPadDown,
    Button::DPadLeft,
    Button::DPadRight,
    Button::Misc1,
    Button::Misc2,
    Button::Misc3,
    Button::Misc4,
    Button::Misc5,
    Button::Misc6,
    Button::RightPaddle1,
    Button::LeftPaddle1,
    Button::RightPaddle2,
    Button::LeftPaddle2,
    Button::Touchpad,
];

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

/// Private native gamepad observer. The service owner drives state updates explicitly; this backend
/// never claims or drains SDL's process-wide event queue.
pub(crate) struct NativeGamepadBackend {
    subsystem: GamepadSubsystem,
    joystick_subsystem: JoystickSubsystem,
    gamepads: BTreeMap<JoystickId, Gamepad>,
    joysticks: BTreeMap<JoystickId, Joystick>,
    ids: GamepadIds,
    connected: BTreeMap<i32, InputGamepadConnectData>,
    axes: BTreeMap<(i32, i32), i16>,
    buttons: BTreeMap<(i32, i32), bool>,
    trigger_buttons: BTreeMap<(i32, i32), bool>,
}

impl NativeGamepadBackend {
    pub(crate) fn new(sdl: &Sdl, mappings: &[String]) -> Result<Self, String> {
        let subsystem = sdl.gamepad().map_err(|error| error.to_string())?;
        for mapping in mappings {
            subsystem
                .add_mapping(mapping)
                .map_err(|error| error.to_string())?;
        }
        let joystick_subsystem = sdl.joystick().map_err(|error| error.to_string())?;
        let mut backend = Self {
            subsystem,
            joystick_subsystem,
            gamepads: BTreeMap::new(),
            joysticks: BTreeMap::new(),
            ids: GamepadIds::default(),
            connected: BTreeMap::new(),
            axes: BTreeMap::new(),
            buttons: BTreeMap::new(),
            trigger_buttons: BTreeMap::new(),
        };
        let initial = backend
            .joystick_subsystem
            .joysticks()
            .map_err(|error| error.to_string())?;
        for joystick in initial {
            backend.open(joystick)?;
        }
        return Ok(backend);
    }

    pub(crate) fn connected(&self) -> BTreeMap<i32, InputGamepadConnectData> {
        return self.connected.clone();
    }

    // Reports the state change since the previous update, not SDL's event history: a button
    // pressed and released between two updates produces no events.
    pub(crate) fn update(&mut self) -> Result<Vec<NativeGamepadEvent>, String> {
        let mut events = Vec::new();
        self.joystick_subsystem.update();
        self.subsystem.update();

        let current = self
            .joystick_subsystem
            .joysticks()
            .map_err(|error| error.to_string())?
            .into_iter()
            .collect::<BTreeSet<_>>();
        let known = self
            .gamepads
            .keys()
            .chain(self.joysticks.keys())
            .copied()
            .collect::<BTreeSet<_>>();
        for joystick in known.difference(&current).copied().collect::<Vec<_>>() {
            if let Some(data) = self.remove(joystick) {
                events.push(NativeGamepadEvent::Disconnect(data));
            }
        }
        for joystick in current.difference(&known).copied().collect::<Vec<_>>() {
            if let Some(data) = self.open(joystick)? {
                events.push(NativeGamepadEvent::Connect(data));
            }
        }

        // SDL event timestamps use the same nanosecond clock. Sampling once keeps every transition
        // observed by this explicit update coherent without touching the caller-owned queue.
        let timestamp = unsafe { sdl3::sys::timer::SDL_GetTicksNS() };
        let gamepad_axes = self
            .gamepads
            .iter()
            .flat_map(|(joystick, gamepad)| {
                STANDARD_AXES
                    .into_iter()
                    .filter(|axis| gamepad.has_axis(*axis))
                    .map(|axis| (*joystick, axis, gamepad.axis(axis)))
                    .collect::<Vec<_>>()
            })
            .collect::<Vec<_>>();
        for (joystick, axis, value) in gamepad_axes {
            self.translate_axis(joystick, axis, value, timestamp, &mut events);
        }
        let gamepad_buttons = self
            .gamepads
            .iter()
            .flat_map(|(joystick, gamepad)| {
                STANDARD_BUTTONS
                    .into_iter()
                    .filter(|button| gamepad.has_button(*button))
                    .map(|button| (*joystick, button, gamepad.button(button)))
                    .collect::<Vec<_>>()
            })
            .collect::<Vec<_>>();
        for (joystick, button, pressed) in gamepad_buttons {
            self.translate_button(joystick, button, pressed, timestamp, &mut events);
        }
        let raw_axes = self
            .joysticks
            .iter()
            .flat_map(|(joystick, raw)| {
                (0..raw.num_axes().min(u32::from(u8::MAX) + 1))
                    .filter_map(|axis| {
                        raw.axis(axis)
                            .ok()
                            .map(|value| (*joystick, axis as u8, value))
                    })
                    .collect::<Vec<_>>()
            })
            .collect::<Vec<_>>();
        for (joystick, axis, value) in raw_axes {
            self.translate_raw_axis(joystick, axis, value, timestamp, &mut events);
        }
        let raw_buttons = self
            .joysticks
            .iter()
            .flat_map(|(joystick, raw)| {
                (0..raw.num_buttons().min(u32::from(u8::MAX) + 1))
                    .filter_map(|button| {
                        raw.button(button)
                            .ok()
                            .map(|pressed| (*joystick, button as u8, pressed))
                    })
                    .collect::<Vec<_>>()
            })
            .collect::<Vec<_>>();
        for (joystick, button, pressed) in raw_buttons {
            self.translate_raw_button(joystick, button, pressed, timestamp, &mut events);
        }
        return Ok(events);
    }

    pub(crate) fn rumble(&mut self, gamepad: i32, options: &GamepadRumbleOptions) -> bool {
        let Some(joystick) = self.ids.get_joystick(gamepad) else {
            return false;
        };
        let strong = rumble_magnitude(options.strong_magnitude);
        let weak = rumble_magnitude(options.weak_magnitude);
        let duration = rumble_duration(options.duration_ms);
        if let Some(gamepad) = self.gamepads.get_mut(&joystick) {
            return gamepad.set_rumble(strong, weak, duration).is_ok();
        }
        return self
            .joysticks
            .get_mut(&joystick)
            .is_some_and(|joystick| joystick.set_rumble(strong, weak, duration));
    }

    fn open(&mut self, joystick: JoystickId) -> Result<Option<InputGamepadConnectData>, String> {
        if self.subsystem.is_gamepad(joystick) {
            return self.open_gamepad(joystick);
        }
        return self.open_joystick(joystick);
    }

    fn open_gamepad(
        &mut self,
        joystick: JoystickId,
    ) -> Result<Option<InputGamepadConnectData>, String> {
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
            product_id: gamepad.product_id(),
            vendor_id: gamepad.vendor_id(),
        };
        self.gamepads.insert(joystick, gamepad);
        self.connected.insert(id, data.clone());
        return Ok(Some(data));
    }

    fn open_joystick(
        &mut self,
        joystick: JoystickId,
    ) -> Result<Option<InputGamepadConnectData>, String> {
        if self.joysticks.contains_key(&joystick) || self.gamepads.contains_key(&joystick) {
            return Ok(None);
        }
        let raw = self
            .joystick_subsystem
            .open(joystick)
            .map_err(|error| error.to_string())?;
        let id = self.ids.connect(joystick);
        let data = InputGamepadConnectData {
            gamepad: id,
            id: raw.name(),
            mapping: GamepadMapping::Raw,
            product_id: raw_joystick_product_id(&raw),
            vendor_id: raw_joystick_vendor_id(&raw),
        };
        self.joysticks.insert(joystick, raw);
        self.connected.insert(id, data.clone());
        return Ok(Some(data));
    }

    fn remove(&mut self, joystick: JoystickId) -> Option<InputGamepadConnectData> {
        self.gamepads.remove(&joystick);
        self.joysticks.remove(&joystick);
        let id = self.ids.disconnect(joystick)?;
        self.axes.retain(|(gamepad, _), _| *gamepad != id);
        self.buttons.retain(|(gamepad, _), _| *gamepad != id);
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
            let key = (gamepad, data.axis);
            if self.axes.insert(key, value).is_some_and(|old| old != value) {
                events.push(NativeGamepadEvent::Axis(data));
            }
            return;
        }
        let Some(data) = build_trigger_data(gamepad, axis, value, timestamp) else {
            return;
        };
        let pressed = data.value >= TRIGGER_PRESS_THRESHOLD;
        let key = (gamepad, data.button);
        let Some(previous) = self.trigger_buttons.insert(key, pressed) else {
            return;
        };
        if previous == pressed {
            return;
        }
        events.push(NativeGamepadEvent::Button { data, pressed });
    }

    fn translate_button(
        &mut self,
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
        let key = (gamepad, data.button);
        if !self
            .buttons
            .insert(key, pressed)
            .is_some_and(|old| old != pressed)
        {
            return;
        }
        events.push(NativeGamepadEvent::Button { data, pressed });
    }

    fn translate_raw_axis(
        &mut self,
        joystick: JoystickId,
        axis: u8,
        value: i16,
        timestamp: u64,
        events: &mut Vec<NativeGamepadEvent>,
    ) {
        let Some(gamepad) = self.ids.get(joystick) else {
            return;
        };
        let key = (gamepad, i32::from(axis));
        if self.axes.insert(key, value).is_some_and(|old| old != value) {
            events.push(NativeGamepadEvent::Axis(
                crate::build_sdl_raw_gamepad_axis_data(gamepad, axis, value, timestamp),
            ));
        }
    }

    fn translate_raw_button(
        &mut self,
        joystick: JoystickId,
        button: u8,
        pressed: bool,
        timestamp: u64,
        events: &mut Vec<NativeGamepadEvent>,
    ) {
        if !self.joysticks.contains_key(&joystick) {
            return;
        }
        let Some(gamepad) = self.ids.get(joystick) else {
            return;
        };
        let key = (gamepad, i32::from(button));
        if !self
            .buttons
            .insert(key, pressed)
            .is_some_and(|old| old != pressed)
        {
            return;
        }
        events.push(NativeGamepadEvent::Button {
            data: crate::build_sdl_raw_gamepad_button_data(gamepad, button, pressed, timestamp),
            pressed,
        });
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

    fn get_joystick(&self, gamepad: i32) -> Option<JoystickId> {
        return self.by_flight.get(&gamepad).copied();
    }
}

fn raw_joystick_product_id(joystick: &Joystick) -> Option<u16> {
    // SAFETY: the backend owns this live SDL joystick handle.
    let value = unsafe { sdl3::sys::joystick::SDL_GetJoystickProduct(joystick.raw()) };
    return (value != 0).then_some(value);
}

fn raw_joystick_vendor_id(joystick: &Joystick) -> Option<u16> {
    // SAFETY: the backend owns this live SDL joystick handle.
    let value = unsafe { sdl3::sys::joystick::SDL_GetJoystickVendor(joystick.raw()) };
    return (value != 0).then_some(value);
}

fn rumble_duration(value: f32) -> u32 {
    return if value.is_finite() {
        value.clamp(0.0, u32::MAX as f32).round() as u32
    } else {
        0
    };
}

fn rumble_magnitude(value: f32) -> u16 {
    return if value.is_finite() {
        (value.clamp(0.0, 1.0) * f32::from(u16::MAX)).round() as u16
    } else {
        0
    };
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

    #[test]
    fn clamps_rumble_values_for_sdl() {
        assert_eq!(rumble_duration(-1.0), 0);
        assert_eq!(rumble_duration(12.6), 13);
        assert_eq!(rumble_magnitude(-1.0), 0);
        assert_eq!(rumble_magnitude(0.5), 32_768);
        assert_eq!(rumble_magnitude(2.0), u16::MAX);
    }
}
