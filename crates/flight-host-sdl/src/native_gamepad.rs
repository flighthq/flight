//! SDL3-backed gamepad ingress for the windowless service host.

//! flight-compiler: target-native

// flight-lint: allow-file(contract-vocabulary, f64, hidden-state) SDL is a private native input implementation detail, while Flight input records carry f64 timestamps

use std::collections::BTreeMap;
use std::sync::{Arc, Mutex};

use flight_input::{
    GamepadMapping, GamepadRumbleOptions, InputGamepadAxisData, InputGamepadButtonData,
    InputGamepadConnectData,
};
use sdl3::event::{Event, EventWatch, EventWatchCallback};
use sdl3::gamepad::{Axis, Button, Gamepad};
use sdl3::joystick::{Joystick, JoystickId};
use sdl3::{EventSubsystem, GamepadSubsystem, JoystickSubsystem, Sdl};

use crate::input_translation::{
    build_sdl_gamepad_axis_data as build_axis_data,
    build_sdl_gamepad_button_data as build_button_data,
    build_sdl_trigger_data as build_trigger_data,
    sdl_timestamp_milliseconds as timestamp_milliseconds,
};
use crate::native_services::{SdlServiceGamepadEvent, SdlServiceGamepadEventKind};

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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::input_translation::{
        normalize_sdl_gamepad_stick as normalize_stick,
        normalize_sdl_gamepad_trigger as normalize_trigger,
    };
    use flight_input::GamepadAxisKind;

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
    fn maps_standard_buttons_and_extensions() {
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
            (Button::Misc1, 18),
            (Button::Misc2, 19),
            (Button::Misc3, 20),
            (Button::Misc4, 21),
            (Button::Misc5, 22),
            (Button::Misc6, 23),
            (Button::RightPaddle1, 24),
            (Button::LeftPaddle1, 25),
            (Button::RightPaddle2, 26),
            (Button::LeftPaddle2, 27),
        ] {
            let pressed = build_button_data(4, button, true, 2_000_000).unwrap();
            assert_eq!(pressed.button, expected);
            assert_eq!(pressed.value, 1.0);
            assert_eq!(pressed.time_stamp, 2.0);
        }
        assert_eq!(
            build_trigger_data(4, Axis::TriggerRight, i16::MAX, 0)
                .unwrap()
                .button,
            7
        );
    }

    #[test]
    fn identifies_a_unit_by_guid_and_serial_and_never_by_guid_alone() {
        let guid = "03000000de280000ff11000001000000";
        assert_eq!(
            format_sdl_device_id(guid, Some("A1")),
            Some(format!("{guid}/A1"))
        );
        // Two units of one model differ by serial; a reconnect of one unit reproduces its value.
        assert_ne!(
            format_sdl_device_id(guid, Some("A1")),
            format_sdl_device_id(guid, Some("B2"))
        );
        assert_eq!(
            format_sdl_device_id(guid, Some("A1")),
            format_sdl_device_id(guid, Some("A1"))
        );
        // Without a serial the GUID names only the model, so there is no unit identity to report.
        assert_eq!(format_sdl_device_id(guid, None), None);
        assert_eq!(format_sdl_device_id(guid, Some("")), None);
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

#[derive(Default)]
struct GamepadIds {
    by_flight: BTreeMap<i32, JoystickId>,
    by_sdl: BTreeMap<JoystickId, i32>,
}

/// Records SDL's joystick and gamepad events, in the order SDL dispatches them, without taking them
/// from the caller-owned queue. SDL calls event watchers one at a time under its watcher lock, so the
/// capture order is SDL's own sequence even when several threads generate events.
struct GamepadEventWatch(Arc<Mutex<Vec<Event>>>);

/// Private native gamepad observer. The service owner drives updates explicitly. The backend never
/// claims or drains SDL's process-wide event queue: a private event watch records every joystick and
/// gamepad event as SDL generates it, and each update delivers them in that order, so a press and a
/// release between two updates both arrive.
pub(crate) struct NativeGamepadBackend {
    // Declared first so the watch is removed before the subsystems it observes are released.
    watch: EventWatch<GamepadEventWatch>,
    captured: Arc<Mutex<Vec<Event>>>,
    _events: EventSubsystem,
    subsystem: GamepadSubsystem,
    joystick_subsystem: JoystickSubsystem,
    gamepads: BTreeMap<JoystickId, Gamepad>,
    joysticks: BTreeMap<JoystickId, Joystick>,
    ids: GamepadIds,
    pub(crate) raw_mapped: bool,
    pub(crate) events: Vec<SdlServiceGamepadEvent>,
    connected: BTreeMap<i32, InputGamepadConnectData>,
    // Last delivered value per axis: SDL can repeat an unchanged value, and a resting axis reads 0.
    axes: BTreeMap<(i32, i32), i16>,
    hats: BTreeMap<(i32, u8), u8>,
    trigger_buttons: BTreeMap<(i32, i32), bool>,
}

fn build_hat_button_data(
    gamepad: i32,
    button: i32,
    pressed: bool,
    timestamp: u64,
) -> InputGamepadButtonData {
    return InputGamepadButtonData {
        button,
        gamepad,
        time_stamp: timestamp_milliseconds(timestamp),
        value: if pressed { 1.0 } else { 0.0 },
    };
}

// Reads an SDL-owned C string, treating null and empty as absent.
unsafe fn c_string(value: *const std::ffi::c_char) -> Option<String> {
    if value.is_null() {
        return None;
    }
    // SAFETY: SDL returns a NUL-terminated string that stays valid while its device is open.
    let text = unsafe { std::ffi::CStr::from_ptr(value) }
        .to_string_lossy()
        .into_owned();
    return (!text.is_empty()).then_some(text);
}

// A unit's persistent identity is its model GUID joined with its serial number. The GUID alone names
// a model, not a unit, so without a serial there is no identity to report: two identical controllers
// are never conflated under one value.
fn format_sdl_device_id(guid: &str, serial: Option<&str>) -> Option<String> {
    let serial = serial.filter(|serial| !serial.is_empty())?;
    return Some(format!("{guid}/{serial}"));
}

// SAFETY: the caller keeps the joystick or its owning gamepad open for these queries.
unsafe fn connection_details(
    joystick: JoystickId,
    handle: *mut sdl3::sys::joystick::SDL_Joystick,
    serial: Option<&str>,
) -> InputGamepadConnectData {
    use sdl3::sys::joystick::{
        SDL_GetNumJoystickAxes, SDL_GetNumJoystickButtons, SDL_GetNumJoystickHats, SDL_JoystickID,
    };
    let model = sdl_guid_string(joystick);
    let instance: SDL_JoystickID = joystick.into();
    let mut data = InputGamepadConnectData {
        instance_id: Some(instance.0),
        native_device_id: format_sdl_device_id(&model, serial),
        model_id: Some(model),
        ..InputGamepadConnectData::default()
    };
    if !handle.is_null() {
        data.axis_count = u32::try_from(unsafe { SDL_GetNumJoystickAxes(handle) }).ok();
        data.button_count = u32::try_from(unsafe { SDL_GetNumJoystickButtons(handle) }).ok();
        data.hat_count = u32::try_from(unsafe { SDL_GetNumJoystickHats(handle) }).ok();
    }
    return data;
}

fn is_gamepad_event(event: &Event) -> bool {
    return matches!(
        event,
        Event::JoyDeviceAdded { .. }
            | Event::JoyDeviceRemoved { .. }
            | Event::JoyAxisMotion { .. }
            | Event::JoyButtonDown { .. }
            | Event::JoyButtonUp { .. }
            | Event::JoyHatMotion { .. }
            | Event::GamepadAdded { .. }
            | Event::GamepadRemoved { .. }
            | Event::GamepadRemapped { .. }
            | Event::GamepadAxisMotion { .. }
            | Event::GamepadButtonDown { .. }
            | Event::GamepadButtonUp { .. }
    );
}

// A device that left before the update read its addition is no longer listed; its removal follows
// in the same queue, so the addition is passed over.
fn is_sdl_joystick_listed(subsystem: &JoystickSubsystem, joystick: JoystickId) -> bool {
    return subsystem
        .joysticks()
        .is_ok_and(|listed| return listed.contains(&joystick));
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

fn sdl_guid_string(joystick: JoystickId) -> String {
    let mut buffer = [0 as std::ffi::c_char; 33];
    // SAFETY: the instance id names a joystick SDL enumerated; the buffer holds SDL's 32 hex digits
    // plus the terminator.
    unsafe {
        let guid = sdl3::sys::joystick::SDL_GetJoystickGUIDForID(joystick.into());
        sdl3::sys::guid::SDL_GUIDToString(guid, buffer.as_mut_ptr(), buffer.len() as i32);
        return std::ffi::CStr::from_ptr(buffer.as_ptr())
            .to_string_lossy()
            .into_owned();
    }
}

impl EventWatchCallback for GamepadEventWatch {
    fn callback(&mut self, event: Event) {
        if is_gamepad_event(&event) {
            self.0.lock().unwrap().push(event);
        }
    }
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
        let events = sdl.event().map_err(|error| error.to_string())?;
        let captured = Arc::new(Mutex::new(Vec::new()));
        let watch = events.add_event_watch(GamepadEventWatch(captured.clone()));
        let mut backend = Self {
            watch,
            captured,
            _events: events,
            subsystem,
            joystick_subsystem,
            gamepads: BTreeMap::new(),
            joysticks: BTreeMap::new(),
            ids: GamepadIds::default(),
            raw_mapped: false,
            events: Vec::new(),
            connected: BTreeMap::new(),
            axes: BTreeMap::new(),
            hats: BTreeMap::new(),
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

    fn axis_changed(&mut self, gamepad: i32, axis: i32, value: i16) -> bool {
        return self.axes.insert((gamepad, axis), value).unwrap_or(0) != value;
    }

    pub(crate) fn connected(&self) -> BTreeMap<i32, InputGamepadConnectData> {
        return self.connected.clone();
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
        // SAFETY: the backend owns this live SDL gamepad handle.
        let serial = unsafe { c_string(sdl3::sys::gamepad::SDL_GetGamepadSerial(gamepad.raw())) };
        // SAFETY: the live gamepad owns the underlying joystick through all count queries.
        let handle = unsafe { sdl3::sys::gamepad::SDL_GetGamepadJoystick(gamepad.raw()) };
        let data = InputGamepadConnectData {
            gamepad: id,
            id: label,
            mapping: GamepadMapping::Standard,
            product_id: gamepad.product_id(),
            vendor_id: gamepad.vendor_id(),
            // SAFETY: the device stays open in this backend until removal.
            ..unsafe { connection_details(joystick, handle, serial.as_deref()) }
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
        // SAFETY: the backend owns this live SDL joystick handle.
        let serial = unsafe { c_string(sdl3::sys::joystick::SDL_GetJoystickSerial(raw.raw())) };
        let data = InputGamepadConnectData {
            gamepad: id,
            id: raw.name(),
            mapping: GamepadMapping::Raw,
            product_id: raw_joystick_product_id(&raw),
            vendor_id: raw_joystick_vendor_id(&raw),
            // SAFETY: the device stays open in this backend until removal.
            ..unsafe { connection_details(joystick, raw.raw(), serial.as_deref()) }
        };
        self.joysticks.insert(joystick, raw);
        self.connected.insert(id, data.clone());
        return Ok(Some(data));
    }

    // Moves a raw joystick that SDL can now map onto the gamepad path, keeping its session slot.
    fn promote(&mut self, joystick: JoystickId) -> Result<Option<[NativeGamepadEvent; 2]>, String> {
        let Some(id) = self.ids.get(joystick) else {
            return Ok(None);
        };
        let Some(previous) = self.connected.get(&id).cloned() else {
            return Ok(None);
        };
        self.joysticks.remove(&joystick);
        self.axes.retain(|(gamepad, _), _| *gamepad != id);
        self.hats.retain(|(gamepad, _), _| *gamepad != id);
        let Some(data) = self.open_gamepad(joystick)? else {
            return Ok(None);
        };
        return Ok(Some([
            NativeGamepadEvent::Disconnect(previous),
            NativeGamepadEvent::Connect(data),
        ]));
    }

    fn remove(&mut self, joystick: JoystickId) -> Option<InputGamepadConnectData> {
        self.gamepads.remove(&joystick);
        self.joysticks.remove(&joystick);
        let id = self.ids.disconnect(joystick)?;
        self.axes.retain(|(gamepad, _), _| *gamepad != id);
        self.hats.retain(|(gamepad, _), _| *gamepad != id);
        self.trigger_buttons
            .retain(|(gamepad, _), _| *gamepad != id);
        return self.connected.remove(&id);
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
            if self.axis_changed(gamepad, data.axis, value) {
                events.push(NativeGamepadEvent::Axis(data));
            }
            return;
        }
        let Some(data) = build_trigger_data(gamepad, axis, value, timestamp) else {
            return;
        };
        let pressed = data.value >= TRIGGER_PRESS_THRESHOLD;
        let previous = self
            .trigger_buttons
            .insert((gamepad, data.button), pressed)
            .unwrap_or(false);
        if previous != pressed {
            events.push(NativeGamepadEvent::Button { data, pressed });
        }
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
        if let Some(data) = build_button_data(gamepad, button, pressed, timestamp) {
            events.push(NativeGamepadEvent::Button { data, pressed });
        }
    }

    // Mapped devices already emit normalized events. Their physical controls must
    // never feed the normalized axis cache, trigger state or hat expansion.
    fn mapped_control(
        &mut self,
        which: JoystickId,
        timestamp: u64,
        kind: SdlServiceGamepadEventKind,
        index: u8,
        value: i32,
    ) -> bool {
        if !self.gamepads.contains_key(&which) {
            return false;
        }
        if self.raw_mapped {
            self.record_mapped_event(which, timestamp, kind, index, value);
        }
        return true;
    }

    fn record_mapped_event(
        &mut self,
        which: JoystickId,
        timestamp: u64,
        kind: SdlServiceGamepadEventKind,
        index: u8,
        value: i32,
    ) {
        if !self.gamepads.contains_key(&which) {
            return;
        }
        let Some(gamepad) = self.ids.get(which) else {
            return;
        };
        let instance: sdl3::sys::joystick::SDL_JoystickID = which.into();
        self.events.push(SdlServiceGamepadEvent {
            gamepad,
            instance_id: instance.0,
            kind,
            index,
            value,
            time_stamp: timestamp_milliseconds(timestamp),
        });
    }

    fn translate_event(
        &mut self,
        event: Event,
        events: &mut Vec<NativeGamepadEvent>,
    ) -> Result<(), String> {
        match event {
            Event::JoyDeviceAdded {
                which, timestamp, ..
            }
            | Event::GamepadAdded {
                which, timestamp, ..
            } if is_sdl_joystick_listed(&self.joystick_subsystem, which) => {
                if self.joysticks.contains_key(&which) && self.subsystem.is_gamepad(which) {
                    // Keep the original slot when SDL adds a mapping to a raw joystick.
                    if let Some(data) = self.promote(which)? {
                        events.extend(data);
                        self.record_mapped_event(
                            which,
                            timestamp,
                            SdlServiceGamepadEventKind::Remapped,
                            0,
                            0,
                        );
                    }
                } else if let Some(data) = self.open(which)? {
                    events.push(NativeGamepadEvent::Connect(data));
                }
            }
            Event::JoyDeviceRemoved { which, .. } | Event::GamepadRemoved { which, .. } => {
                if let Some(data) = self.remove(which) {
                    events.push(NativeGamepadEvent::Disconnect(data));
                }
            }
            Event::GamepadRemapped {
                timestamp, which, ..
            } => {
                if self.joysticks.contains_key(&which)
                    && self.subsystem.is_gamepad(which)
                    && let Some(data) = self.promote(which)?
                {
                    events.extend(data);
                }
                self.record_mapped_event(
                    which,
                    timestamp,
                    SdlServiceGamepadEventKind::Remapped,
                    0,
                    0,
                );
            }
            Event::GamepadAxisMotion {
                timestamp,
                which,
                axis,
                value,
            } if self.gamepads.contains_key(&which) => {
                self.translate_axis(which, axis, value, timestamp, events);
            }
            Event::GamepadButtonDown {
                timestamp,
                which,
                button,
            } if self.gamepads.contains_key(&which) => {
                self.translate_button(which, button, true, timestamp, events);
            }
            Event::GamepadButtonUp {
                timestamp,
                which,
                button,
            } if self.gamepads.contains_key(&which) => {
                self.translate_button(which, button, false, timestamp, events);
            }
            Event::JoyAxisMotion {
                timestamp,
                which,
                axis_idx,
                value,
            } => {
                if self.mapped_control(
                    which,
                    timestamp,
                    SdlServiceGamepadEventKind::RawAxis,
                    axis_idx,
                    i32::from(value),
                ) {
                    return Ok(());
                }
                if let Some(gamepad) = self.ids.get(which)
                    && self.axis_changed(gamepad, i32::from(axis_idx), value)
                {
                    events.push(NativeGamepadEvent::Axis(
                        crate::build_sdl_raw_gamepad_axis_data(gamepad, axis_idx, value, timestamp),
                    ));
                }
            }
            Event::JoyButtonDown {
                timestamp,
                which,
                button_idx,
            } => {
                if self.mapped_control(
                    which,
                    timestamp,
                    SdlServiceGamepadEventKind::RawButton,
                    button_idx,
                    1,
                ) {
                    return Ok(());
                }
                self.translate_raw_button(which, button_idx, true, timestamp, events);
            }
            Event::JoyButtonUp {
                timestamp,
                which,
                button_idx,
            } => {
                if self.mapped_control(
                    which,
                    timestamp,
                    SdlServiceGamepadEventKind::RawButton,
                    button_idx,
                    0,
                ) {
                    return Ok(());
                }
                self.translate_raw_button(which, button_idx, false, timestamp, events);
            }
            Event::JoyHatMotion {
                timestamp,
                which,
                hat_idx,
                state,
            } => {
                if self.mapped_control(
                    which,
                    timestamp,
                    SdlServiceGamepadEventKind::RawHat,
                    hat_idx,
                    i32::from(state.to_raw()),
                ) {
                    return Ok(());
                }
                self.translate_hat(which, hat_idx, state.to_raw(), timestamp, events);
            }
            _ => {}
        }
        return Ok(());
    }

    // An unmapped joystick's hat reads as four directional buttons after the device's own buttons:
    // hat `h` occupies raw buttons `button_count + 4h` up, `+1` right, `+2` down and `+3` left, so a
    // diagonal holds two of them. One hat event releases the directions it left (in that order)
    // before pressing the ones it entered.
    fn translate_hat(
        &mut self,
        joystick: JoystickId,
        hat: u8,
        state: u8,
        timestamp: u64,
        events: &mut Vec<NativeGamepadEvent>,
    ) {
        let (Some(gamepad), Some(raw)) = (self.ids.get(joystick), self.joysticks.get(&joystick))
        else {
            return;
        };
        let base = raw.num_buttons() as i32 + 4 * i32::from(hat);
        let previous = self.hats.insert((gamepad, hat), state).unwrap_or(0);
        for pressed in [false, true] {
            for direction in 0..4 {
                let bit = 1u8 << direction;
                if (previous & bit != 0) == (state & bit != 0) || (state & bit != 0) != pressed {
                    continue;
                }
                events.push(NativeGamepadEvent::Button {
                    data: build_hat_button_data(gamepad, base + direction, pressed, timestamp),
                    pressed,
                });
            }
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
        let Some(gamepad) = self.ids.get(joystick) else {
            return;
        };
        events.push(NativeGamepadEvent::Button {
            data: crate::build_sdl_raw_gamepad_button_data(gamepad, button, pressed, timestamp),
            pressed,
        });
    }

    // Delivers every joystick and gamepad event SDL generated since the previous update, in SDL's
    // order and with SDL's timestamps: a press and release between two updates arrive as both.
    pub(crate) fn update(&mut self) -> Result<Vec<NativeGamepadEvent>, String> {
        self.events.clear();
        let _ = &self.watch;
        // Polls the devices; any change SDL detects is pushed through the watch.
        self.subsystem.update();
        let captured = std::mem::take(&mut *self.captured.lock().unwrap());
        let mut events = Vec::new();
        for event in captured {
            self.translate_event(event, &mut events)?;
        }
        return Ok(events);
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
