//! flight-compiler: entity-runtime-state InputKeyRepeatTimer.cycle
//! flight-compiler: entity-runtime-state InputManager.registry
//! flight-compiler: string-union GamepadAxisKind=exact GamepadButtonKind=exact GamepadMapping=exact MouseWheelMode PointerType InputPointerLockExitReason=kebab-case InputPointerLockRequestReason=kebab-case
//! flight-compiler: string-union-value GamepadAxisKind StickLeftX "StickLeftX"
//! flight-compiler: string-union-value GamepadAxisKind StickLeftY "StickLeftY"
//! flight-compiler: string-union-value GamepadAxisKind StickRightX "StickRightX"
//! flight-compiler: string-union-value GamepadAxisKind StickRightY "StickRightY"
//! flight-compiler: string-union-value GamepadButtonKind ButtonEast "ButtonEast"
//! flight-compiler: string-union-value GamepadButtonKind ButtonNorth "ButtonNorth"
//! flight-compiler: string-union-value GamepadButtonKind ButtonSouth "ButtonSouth"
//! flight-compiler: string-union-value GamepadButtonKind ButtonWest "ButtonWest"
//! flight-compiler: string-union-value GamepadButtonKind DpadDown "DpadDown"
//! flight-compiler: string-union-value GamepadButtonKind DpadLeft "DpadLeft"
//! flight-compiler: string-union-value GamepadButtonKind DpadRight "DpadRight"
//! flight-compiler: string-union-value GamepadButtonKind DpadUp "DpadUp"
//! flight-compiler: string-union-value GamepadButtonKind Home "Home"
//! flight-compiler: string-union-value GamepadButtonKind Select "Select"
//! flight-compiler: string-union-value GamepadButtonKind ShoulderLeft "ShoulderLeft"
//! flight-compiler: string-union-value GamepadButtonKind ShoulderRight "ShoulderRight"
//! flight-compiler: string-union-value GamepadButtonKind Start "Start"
//! flight-compiler: string-union-value GamepadButtonKind StickLeft "StickLeft"
//! flight-compiler: string-union-value GamepadButtonKind StickRight "StickRight"
//! flight-compiler: string-union-value GamepadButtonKind Touchpad "Touchpad"
//! flight-compiler: string-union-value GamepadButtonKind TriggerLeft "TriggerLeft"
//! flight-compiler: string-union-value GamepadButtonKind TriggerRight "TriggerRight"
//! flight-compiler: string-union-value GamepadButtonKind Misc1 "Misc1"
//! flight-compiler: string-union-value GamepadButtonKind Misc2 "Misc2"
//! flight-compiler: string-union-value GamepadButtonKind Misc3 "Misc3"
//! flight-compiler: string-union-value GamepadButtonKind Misc4 "Misc4"
//! flight-compiler: string-union-value GamepadButtonKind Misc5 "Misc5"
//! flight-compiler: string-union-value GamepadButtonKind Misc6 "Misc6"
//! flight-compiler: string-union-value GamepadButtonKind RightPaddle1 "RightPaddle1"
//! flight-compiler: string-union-value GamepadButtonKind LeftPaddle1 "LeftPaddle1"
//! flight-compiler: string-union-value GamepadButtonKind RightPaddle2 "RightPaddle2"
//! flight-compiler: string-union-value GamepadButtonKind LeftPaddle2 "LeftPaddle2"
//! flight-compiler: string-union-value GamepadMapping Standard "standard"
//! flight-compiler: string-union-value GamepadMapping Raw "raw"
//! flight-compiler: string-union-value GamepadMapping Unspecified ""
//! flight-compiler: callable-field-parameters HostInputCursorPositionCapability set_position source x y
//! flight-compiler: callable-field-parameters HostInputGamepadRumbleCapability play gamepad options
//! flight-compiler: callable-field-parameters HostInputGamepadRumbleCapability reset gamepad
//! flight-compiler: callable-field-parameters HostInputTextInputCapability set_candidate_rectangle source rectangle

use std::collections::{HashMap, HashSet};
use std::future::Future;
use std::pin::Pin;
use std::sync::Arc;

use flight_entity::EntityRuntimeSlot;
use flight_host::{InputIngressSource, ProviderRef};
use flight_signals::Signal;

use crate::input_binding::InputManagerRuntime;

/// The gamepad axis semantic name (TS `GamepadAxisKind`), a closed string union.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u32)]
pub enum GamepadAxisKind {
    StickLeftX,
    StickLeftY,
    StickRightX,
    StickRightY,
}

/// The gamepad button semantic name (TS `GamepadButtonKind`), a closed string union.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u32)]
pub enum GamepadButtonKind {
    ButtonEast,
    ButtonNorth,
    ButtonSouth,
    ButtonWest,
    DpadDown,
    DpadLeft,
    DpadRight,
    DpadUp,
    Home,
    Select,
    ShoulderLeft,
    ShoulderRight,
    Start,
    StickLeft,
    StickRight,
    Touchpad,
    TriggerLeft,
    TriggerRight,
    Misc1,
    Misc2,
    Misc3,
    Misc4,
    Misc5,
    Misc6,
    RightPaddle1,
    LeftPaddle1,
    RightPaddle2,
    LeftPaddle2,
}

/// The gamepad layout convention (TS `GamepadMapping`). `Unspecified` is the source's empty
/// string.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(u32)]
pub enum GamepadMapping {
    Standard,
    Raw,
    #[default]
    Unspecified,
}

/// How a wheel delta is expressed (TS `MouseWheelMode`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(u32)]
pub enum MouseWheelMode {
    Lines,
    Pages,
    Pixels,
    #[default]
    Unknown,
}

/// The pointer device family (TS `PointerType`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(u32)]
pub enum PointerType {
    Mouse,
    Pen,
    Touch,
    #[default]
    Unknown,
}

/// One normalized gamepad axis event (TS `InputGamepadAxisData`).
#[derive(Clone, Copy, Debug, PartialEq, Default)]
// flight-lint: allow(f64) D1: event timestamps are millisecond values whose fractional precision f32 loses after a few hours of uptime
#[repr(C)]
pub struct InputGamepadAxisData {
    pub axis: i32,
    pub gamepad: i32,
    pub time_stamp: f64,
    pub value: f32,
}

/// One normalized gamepad button event (TS `InputGamepadButtonData`).
#[derive(Clone, Copy, Debug, PartialEq, Default)]
// flight-lint: allow(f64) D1: event timestamps are millisecond values whose fractional precision f32 loses after a few hours of uptime
#[repr(C)]
pub struct InputGamepadButtonData {
    pub button: i32,
    pub gamepad: i32,
    pub time_stamp: f64,
    pub value: f32,
}

/// One gamepad connect/disconnect event (TS `InputGamepadConnectData`).
#[derive(Clone, Debug, PartialEq, Eq, Default)]
#[repr(C)]
pub struct InputGamepadConnectData {
    pub gamepad: i32,
    pub id: String,
    pub mapping: GamepadMapping,
    /// The unit's persistent native identity, stable across reconnects, when the host can read one
    /// (SDL: the joystick GUID joined with the unit's serial number). Distinct from the display name
    /// `id` and from the session slot `gamepad`. `None` when the host cannot identify the unit itself:
    /// a model identifier alone would give two identical controllers one value, so none is reported.
    pub native_device_id: Option<String>,
    /// Native connection identity, independent of the reusable gamepad slot.
    pub instance_id: Option<u32>,
    /// Model identity shared by identical controllers, even without a serial.
    pub model_id: Option<String>,
    /// Physical controls before mapping or hat expansion.
    pub axis_count: Option<u32>,
    pub button_count: Option<u32>,
    pub hat_count: Option<u32>,
    pub product_id: Option<u16>,
    pub vendor_id: Option<u16>,
}

/// One normalized keyboard event (TS `InputKeyboardData`).
#[derive(Clone, Debug, PartialEq, Default)]
// flight-lint: allow(f64) D1: event timestamps are millisecond values whose fractional precision f32 loses after a few hours of uptime
#[repr(C)]
pub struct InputKeyboardData {
    pub alt_key: bool,
    pub caps_lock: bool,
    pub code: String,
    pub ctrl_key: bool,
    pub key: String,
    pub key_code: i32,
    pub location: i32,
    pub meta_key: bool,
    pub modifier: i32,
    pub num_lock: bool,
    pub repeat: bool,
    pub shift_key: bool,
    pub time_stamp: f64,
}

/// One normalized pointer/wheel event (TS `InputPointerData`). `device_id` names the input device
/// that produced the contact as a small host-assigned integer, stable while the device stays
/// connected, or `-1` when the host does not report one. `width`, `height` and `pressure` carry the
/// contact geometry and force where the host reports them.
#[derive(Clone, Debug, PartialEq)]
// flight-lint: allow(f64) D1: event timestamps are millisecond values whose fractional precision f32 loses after a few hours of uptime; pointer x/y, wheel deltas and contact width/height are JS Number spatial (CSS pixel) values (Task Q)
#[repr(C)]
pub struct InputPointerData {
    pub alt_key: bool,
    pub button: i32,
    pub buttons: u32,
    pub ctrl_key: bool,
    pub delta_x: f64,
    pub delta_y: f64,
    pub device_id: i32,
    pub height: f64,
    pub is_primary: bool,
    pub meta_key: bool,
    pub pointer_id: i32,
    pub pointer_type: PointerType,
    pub pressure: f32,
    pub shift_key: bool,
    pub tilt_x: f32,
    pub tilt_y: f32,
    pub time_stamp: f64,
    pub twist: f32,
    pub wheel_mode: MouseWheelMode,
    pub width: f64,
    pub x: f64,
    pub y: f64,
}

/// A logical-coordinate area that the native text-input candidate window should avoid.
#[derive(Clone, Copy, Debug, PartialEq, Default)]
#[repr(C)]
pub struct InputTextCandidateRectangle {
    pub height: f32,
    pub width: f32,
    pub x: f32,
    pub y: f32,
}

/// One normalized text event (TS `InputTextData`). Composition selection indices are UTF-16 code
/// unit offsets, or `-1`/`-1` when the host does not report them.
#[derive(Clone, Debug, PartialEq, Eq)]
#[repr(C)]
pub struct InputTextData {
    pub is_composing: bool,
    pub selection_begin_index: i32,
    pub selection_end_index: i32,
    pub text: String,
}

/// Per-attachment ingress options (TS `AttachInputOptions`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct AttachInputOptions {
    pub prevent_default: Option<bool>,
}

/// Key-repeat timing options (TS `InputKeyRepeatOptions`), in milliseconds.
// flight-lint: allow(f64) D1: repeat delays and intervals are millisecond durations; f32 loses fractional precision for long delays
#[derive(Clone, Copy, Debug, PartialEq, Default)]
#[repr(C)]
pub struct InputKeyRepeatOptions {
    pub delay: f64,
    pub interval: f64,
}

/// The caller-owned output of a radial stick dead zone (TS out object `{ x, y }`).
#[derive(Clone, Copy, Debug, PartialEq, Default)]
#[repr(C)]
pub struct GamepadStickOutput {
    pub x: f32,
    pub y: f32,
}

/// One dual-motor gamepad rumble request. Duration is milliseconds; magnitudes are clamped by the
/// host to `[0, 1]`.
#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub struct GamepadRumbleOptions {
    pub duration_ms: f32,
    pub strong_magnitude: f32,
    pub weak_magnitude: f32,
}

/// The reason arm of a pointer-lock exit outcome (TS `InputPointerLockExitOutcome['reason']`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u32)]
pub enum InputPointerLockExitReason {
    Ok,
    ApiUnavailable,
    OperationFailed,
}

/// The pointer-lock exit outcome (TS `InputPointerLockExitOutcome`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct InputPointerLockExitOutcome {
    pub reason: InputPointerLockExitReason,
}

/// The reason arm of a pointer-lock request outcome (TS `InputPointerLockRequestOutcome['reason']`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u32)]
pub enum InputPointerLockRequestReason {
    Ok,
    ApiUnavailable,
    Denied,
    OperationFailed,
    TargetNotFound,
}

/// The pointer-lock request outcome (TS `InputPointerLockRequestOutcome`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct InputPointerLockRequestOutcome {
    pub reason: InputPointerLockRequestReason,
}

/// One subscription release callback (TS `() => void`).
pub type InputIngressRelease = Arc<dyn Fn() + Send + Sync>;

/// One disposer returned by connecting a state to a manager (TS `() => void`).
pub type InputDisposer = Arc<dyn Fn() + Send + Sync>;

/// One key-repeat tick callback.
pub type InputRepeatCallback = Arc<dyn Fn() + Send + Sync>;

/// Boxed Send future for a pointer-lock exit command (D15).
pub type InputPointerLockExitFuture =
    Pin<Box<dyn Future<Output = InputPointerLockExitOutcome> + Send>>;

/// Boxed Send future for a pointer-lock request command (D15).
pub type InputPointerLockRequestFuture =
    Pin<Box<dyn Future<Output = InputPointerLockRequestOutcome> + Send>>;

/// Synchronous borrowed normalized-event delivery owned by one manager attachment (TS
/// `InputIngressSink`). Every field is a stored callback (D9d).
#[derive(Clone)]
pub struct InputIngressSink {
    pub gamepad_axis_move: Arc<dyn Fn(&InputGamepadAxisData) + Send + Sync>,
    pub gamepad_button_down: Arc<dyn Fn(&InputGamepadButtonData) + Send + Sync>,
    pub gamepad_button_up: Arc<dyn Fn(&InputGamepadButtonData) + Send + Sync>,
    pub gamepad_connect: Arc<dyn Fn(&InputGamepadConnectData) + Send + Sync>,
    pub gamepad_disconnect: Arc<dyn Fn(&InputGamepadConnectData) + Send + Sync>,
    pub is_enabled: Arc<dyn Fn() -> bool + Send + Sync>,
    pub key_down: Arc<dyn Fn(&InputKeyboardData) + Send + Sync>,
    pub key_up: Arc<dyn Fn(&InputKeyboardData) + Send + Sync>,
    pub pointer_cancel: Arc<dyn Fn(&InputPointerData) + Send + Sync>,
    pub pointer_down: Arc<dyn Fn(&InputPointerData) + Send + Sync>,
    /// The pointer entered the target's surface. A host reports it once per entry, for a hovering
    /// pointer, with the first position it has inside; it pairs with `pointer_leave`.
    pub pointer_enter: Arc<dyn Fn(&InputPointerData) + Send + Sync>,
    /// The pointer left the target's surface. A host reports it once per exit, for a hovering
    /// pointer, with the last position it had inside; pressed buttons stay pressed.
    pub pointer_leave: Arc<dyn Fn(&InputPointerData) + Send + Sync>,
    pub pointer_move: Arc<dyn Fn(&InputPointerData) + Send + Sync>,
    pub pointer_move_relative: Arc<dyn Fn(&InputPointerData) + Send + Sync>,
    pub pointer_up: Arc<dyn Fn(&InputPointerData) + Send + Sync>,
    pub text_edit: Arc<dyn Fn(&InputTextData) + Send + Sync>,
    pub text_input: Arc<dyn Fn(&InputTextData) + Send + Sync>,
    pub wheel: Arc<dyn Fn(&InputPointerData) + Send + Sync>,
}

/// One attachment method of the input ingress provider (TS `HostInputIngressCapability` member).
pub type InputIngressAttach = Arc<
    dyn Fn(
            &InputIngressSource,
            InputIngressSink,
            Option<&AttachInputOptions>,
        ) -> InputIngressRelease
        + Send
        + Sync,
>;

/// The process-wide input ingress provider (TS `HostInputIngressCapability`).
#[derive(Clone)]
pub struct HostInputIngressCapability {
    pub provider: ProviderRef,
    pub attach_gamepad: InputIngressAttach,
    pub attach_keyboard: InputIngressAttach,
    pub attach_pointer: InputIngressAttach,
    pub attach_relative_pointer: InputIngressAttach,
    pub attach_text: InputIngressAttach,
    pub attach_wheel: InputIngressAttach,
}

/// Optional dual-motor gamepad rumble commands. `play` and `reset` return whether the request was
/// accepted by the host; a disconnected gamepad or unavailable actuator returns `false`.
#[derive(Clone)]
pub struct HostInputGamepadRumbleCapability {
    pub provider: ProviderRef,
    pub play: Arc<dyn Fn(i32, &GamepadRumbleOptions) -> bool + Send + Sync>,
    pub reset: Arc<dyn Fn(i32) -> bool + Send + Sync>,
}

/// One-time host preparation of an input target (TS `HostInputTargetCapability`).
#[derive(Clone)]
pub struct HostInputTargetCapability {
    pub provider: ProviderRef,
    pub prepare: Arc<dyn Fn(&InputTargetHandle) + Send + Sync>,
}

/// Moves the system cursor inside the window an input source belongs to (TS
/// `HostInputCursorPositionCapability`). `x` and `y` are logical pixels relative to the top-left of
/// the window's content area. `set_position` returns `false` when the host cannot move the cursor
/// now (a platform or compositor that forbids it), for a source this host does not own, and for
/// non-finite coordinates. A host that can never move the cursor omits the slot.
// flight-lint: allow(f64) D1: cursor x/y share the pointer coordinate lane, whose InputPointerData x/y are JS Number spatial values (Task Q)
#[derive(Clone)]
pub struct HostInputCursorPositionCapability {
    pub provider: ProviderRef,
    pub set_position: Arc<dyn Fn(&InputIngressSource, f64, f64) -> bool + Send + Sync>,
}

/// Native text-input configuration independently of normalized text event ingress.
#[derive(Clone)]
pub struct HostInputTextInputCapability {
    pub provider: ProviderRef,
    pub set_candidate_rectangle:
        Arc<dyn Fn(&InputIngressSource, &InputTextCandidateRectangle) -> bool + Send + Sync>,
}

/// Host file-drop events (TS `HostInputDropFileCapability`).
#[derive(Clone)]
pub struct HostInputDropFileCapability {
    pub provider: ProviderRef,
    pub subscribe: Arc<
        dyn Fn(&InputTargetHandle, Arc<dyn Fn(&str) + Send + Sync>) -> InputIngressRelease
            + Send
            + Sync,
    >,
}

/// Host target focus/blur events (TS `HostInputFocusCapability`).
#[derive(Clone)]
pub struct HostInputFocusCapability {
    pub provider: ProviderRef,
    pub subscribe: Arc<
        dyn Fn(
                &InputTargetHandle,
                Arc<dyn Fn() + Send + Sync>,
                Arc<dyn Fn() + Send + Sync>,
            ) -> InputIngressRelease
            + Send
            + Sync,
    >,
}

/// Pointer-lock commands (TS `HostInputPointerLockCapability`).
#[derive(Clone)]
pub struct HostInputPointerLockCapability {
    pub provider: ProviderRef,
    pub exit: Arc<dyn Fn() -> InputPointerLockExitFuture + Send + Sync>,
    pub request: Arc<dyn Fn(&InputTargetHandle) -> InputPointerLockRequestFuture + Send + Sync>,
}

/// The input capability group (TS `HostInputCapabilities`). An omitted slot is capability absence.
#[derive(Clone, Default)]
pub struct HostInputCapabilities {
    pub cursor_position: Option<HostInputCursorPositionCapability>,
    pub drop_file: Option<HostInputDropFileCapability>,
    pub focus: Option<HostInputFocusCapability>,
    pub gamepad_rumble: Option<HostInputGamepadRumbleCapability>,
    pub ingress: Option<HostInputIngressCapability>,
    pub pointer_lock: Option<HostInputPointerLockCapability>,
    pub target: Option<HostInputTargetCapability>,
    pub text_input: Option<HostInputTextInputCapability>,
}

/// Provider-bound input target identity (TS `InputTargetHandle`, an Entity). The TS `__brand`
/// literal is carried by the Rust nominal type instead of a field.
#[derive(Default)]
pub struct InputTargetHandle {
    runtime: EntityRuntimeSlot,
}

/// The manager event group (TS `InputSignals`, an Entity).
#[derive(Default)]
pub struct InputSignals {
    runtime: EntityRuntimeSlot,
    pub on_gamepad_axis_move: Signal<InputGamepadAxisData>,
    pub on_gamepad_button_down: Signal<InputGamepadButtonData>,
    pub on_gamepad_button_up: Signal<InputGamepadButtonData>,
    pub on_gamepad_connect: Signal<InputGamepadConnectData>,
    pub on_gamepad_disconnect: Signal<InputGamepadConnectData>,
    pub on_key_down: Signal<InputKeyboardData>,
    pub on_key_up: Signal<InputKeyboardData>,
    pub on_pointer_cancel: Signal<InputPointerData>,
    pub on_pointer_down: Signal<InputPointerData>,
    pub on_pointer_enter: Signal<InputPointerData>,
    pub on_pointer_leave: Signal<InputPointerData>,
    pub on_pointer_move: Signal<InputPointerData>,
    pub on_pointer_move_relative: Signal<InputPointerData>,
    pub on_pointer_up: Signal<InputPointerData>,
    pub on_text_edit: Signal<InputTextData>,
    pub on_text_input: Signal<InputTextData>,
    pub on_wheel: Signal<InputPointerData>,
}

/// The input manager (TS `InputManager`, an Entity extending its signals). `enabled` gates every
/// emission delivered through an attached ingress sink.
#[derive(Default)]
#[repr(C)]
pub struct InputManager {
    runtime: EntityRuntimeSlot,
    pub(crate) registry: InputManagerRuntime,
    pub enabled: bool,
    pub on_gamepad_axis_move: Signal<InputGamepadAxisData>,
    pub on_gamepad_button_down: Signal<InputGamepadButtonData>,
    pub on_gamepad_button_up: Signal<InputGamepadButtonData>,
    pub on_gamepad_connect: Signal<InputGamepadConnectData>,
    pub on_gamepad_disconnect: Signal<InputGamepadConnectData>,
    pub on_key_down: Signal<InputKeyboardData>,
    pub on_key_up: Signal<InputKeyboardData>,
    pub on_pointer_cancel: Signal<InputPointerData>,
    pub on_pointer_down: Signal<InputPointerData>,
    pub on_pointer_enter: Signal<InputPointerData>,
    pub on_pointer_leave: Signal<InputPointerData>,
    pub on_pointer_move: Signal<InputPointerData>,
    pub on_pointer_move_relative: Signal<InputPointerData>,
    pub on_pointer_up: Signal<InputPointerData>,
    pub on_text_edit: Signal<InputTextData>,
    pub on_text_input: Signal<InputTextData>,
    pub on_wheel: Signal<InputPointerData>,
}

/// The held-state snapshot and per-frame edge sets (TS `InputState`, an Entity). Maps are
/// lookup-only (D3); the sets are membership-only. Gamepad keys are encoded as
/// `gamepad * MAX_GAMEPAD_BUTTONS + button` (buttons) and `gamepad * MAX_GAMEPAD_AXES + axis`.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct InputState {
    runtime: EntityRuntimeSlot,
    pub axis_values: HashMap<i32, f32>,
    pub gamepad_buttons_down: HashSet<i32>,
    pub just_pressed_gamepad_buttons: HashSet<i32>,
    pub just_pressed_keys: HashSet<i32>,
    pub just_released_gamepad_buttons: HashSet<i32>,
    pub just_released_keys: HashSet<i32>,
    pub keys_down: HashSet<i32>,
    pub pointer_buttons_down: HashMap<i32, u32>,
}

/// A reusable key-repeat timer (TS `InputKeyRepeatTimer`, an Entity). Timing is driven by the
/// caller's explicit clock through `advance_input_key_repeat_timer`; no real timer is used.
#[derive(Default)]
// flight-lint: allow(f64) D1: repeat delays, intervals and injected clock values are millisecond durations
pub struct InputKeyRepeatTimer {
    runtime: EntityRuntimeSlot,
    pub(crate) cycle: InputKeyRepeatTimerState,
}

/// The timer's crate-private cycle state, kept in the entity's runtime slot in TypeScript.
#[derive(Default)]
// flight-lint: allow(f64) D1: repeat delays, intervals and injected clock values are millisecond durations
pub(crate) struct InputKeyRepeatTimerState {
    pub(crate) callback: Option<InputRepeatCallback>,
    pub(crate) delay_ms: f64,
    pub(crate) interval_ms: f64,
    pub(crate) next_fire_ms: f64,
    pub(crate) repeating: bool,
    pub(crate) started: bool,
}

/// Returns the native discriminant for an exact `GamepadAxisKind` key, or `None` for an unknown key.
// flight-lint: allow(conform-extra) exposes the TypeScript GamepadAxisKind value namespace to native callers
pub fn gamepad_axis_kind(label: &str) -> Option<u32> {
    return parse_gamepad_axis_kind(label).map(|value| return value as u32);
}

/// Returns the native discriminant for an exact `GamepadButtonKind` key, or `None` for an unknown key.
// flight-lint: allow(conform-extra) exposes the TypeScript GamepadButtonKind value namespace to native callers
pub fn gamepad_button_kind(label: &str) -> Option<u32> {
    return parse_gamepad_button_kind(label).map(|value| return value as u32);
}

/// Returns the native discriminant for an exact `GamepadMapping` key, or `None` for an unknown key.
// flight-lint: allow(conform-extra) exposes the TypeScript GamepadMapping value namespace to native callers
pub fn gamepad_mapping(label: &str) -> Option<u32> {
    let mapping = match label {
        "Standard" => GamepadMapping::Standard,
        "Raw" => GamepadMapping::Raw,
        "Unspecified" => GamepadMapping::Unspecified,
        _ => return None,
    };
    return Some(mapping as u32);
}

// flight-lint: allow(conform-extra) D9e: Rust string-table helper for the TS GamepadAxisKind const/union; TS exports no get_/parse_ free functions
pub fn get_gamepad_axis_kind_string(value: GamepadAxisKind) -> &'static str {
    return match value {
        GamepadAxisKind::StickLeftX => "StickLeftX",
        GamepadAxisKind::StickLeftY => "StickLeftY",
        GamepadAxisKind::StickRightX => "StickRightX",
        GamepadAxisKind::StickRightY => "StickRightY",
    };
}

// flight-lint: allow(conform-extra) D9e: Rust string-table helper for the TS GamepadButtonKind const/union; TS exports no get_/parse_ free functions
pub fn get_gamepad_button_kind_string(value: GamepadButtonKind) -> &'static str {
    return match value {
        GamepadButtonKind::ButtonEast => "ButtonEast",
        GamepadButtonKind::ButtonNorth => "ButtonNorth",
        GamepadButtonKind::ButtonSouth => "ButtonSouth",
        GamepadButtonKind::ButtonWest => "ButtonWest",
        GamepadButtonKind::DpadDown => "DpadDown",
        GamepadButtonKind::DpadLeft => "DpadLeft",
        GamepadButtonKind::DpadRight => "DpadRight",
        GamepadButtonKind::DpadUp => "DpadUp",
        GamepadButtonKind::Home => "Home",
        GamepadButtonKind::Select => "Select",
        GamepadButtonKind::ShoulderLeft => "ShoulderLeft",
        GamepadButtonKind::ShoulderRight => "ShoulderRight",
        GamepadButtonKind::Start => "Start",
        GamepadButtonKind::StickLeft => "StickLeft",
        GamepadButtonKind::StickRight => "StickRight",
        GamepadButtonKind::Touchpad => "Touchpad",
        GamepadButtonKind::TriggerLeft => "TriggerLeft",
        GamepadButtonKind::TriggerRight => "TriggerRight",
        GamepadButtonKind::Misc1 => "Misc1",
        GamepadButtonKind::Misc2 => "Misc2",
        GamepadButtonKind::Misc3 => "Misc3",
        GamepadButtonKind::Misc4 => "Misc4",
        GamepadButtonKind::Misc5 => "Misc5",
        GamepadButtonKind::Misc6 => "Misc6",
        GamepadButtonKind::RightPaddle1 => "RightPaddle1",
        GamepadButtonKind::LeftPaddle1 => "LeftPaddle1",
        GamepadButtonKind::RightPaddle2 => "RightPaddle2",
        GamepadButtonKind::LeftPaddle2 => "LeftPaddle2",
    };
}

// flight-lint: allow(conform-extra) D9e: Rust string-table helper for the TS GamepadMapping union; TS exports no get_/parse_ free functions
pub fn get_gamepad_mapping_string(value: GamepadMapping) -> &'static str {
    return match value {
        GamepadMapping::Standard => "standard",
        GamepadMapping::Raw => "raw",
        GamepadMapping::Unspecified => "",
    };
}

// flight-lint: allow(conform-extra) D9e: Rust string-table helper for the TS InputPointerLockExitOutcome reason union; TS exports no get_/parse_ free functions
pub fn get_input_pointer_lock_exit_reason_string(
    value: InputPointerLockExitReason,
) -> &'static str {
    return match value {
        InputPointerLockExitReason::Ok => "ok",
        InputPointerLockExitReason::ApiUnavailable => "api-unavailable",
        InputPointerLockExitReason::OperationFailed => "operation-failed",
    };
}

// flight-lint: allow(conform-extra) D9e: Rust string-table helper for the TS InputPointerLockRequestOutcome reason union; TS exports no get_/parse_ free functions
pub fn get_input_pointer_lock_request_reason_string(
    value: InputPointerLockRequestReason,
) -> &'static str {
    return match value {
        InputPointerLockRequestReason::Ok => "ok",
        InputPointerLockRequestReason::ApiUnavailable => "api-unavailable",
        InputPointerLockRequestReason::Denied => "denied",
        InputPointerLockRequestReason::OperationFailed => "operation-failed",
        InputPointerLockRequestReason::TargetNotFound => "target-not-found",
    };
}

// flight-lint: allow(conform-extra) D9e: Rust string-table helper for the TS MouseWheelMode union; TS exports no get_/parse_ free functions
pub fn get_mouse_wheel_mode_string(value: MouseWheelMode) -> &'static str {
    return match value {
        MouseWheelMode::Lines => "lines",
        MouseWheelMode::Pages => "pages",
        MouseWheelMode::Pixels => "pixels",
        MouseWheelMode::Unknown => "unknown",
    };
}

// flight-lint: allow(conform-extra) D9e: Rust string-table helper for the TS PointerType union; TS exports no get_/parse_ free functions
pub fn get_pointer_type_string(value: PointerType) -> &'static str {
    return match value {
        PointerType::Mouse => "mouse",
        PointerType::Pen => "pen",
        PointerType::Touch => "touch",
        PointerType::Unknown => "unknown",
    };
}

// flight-lint: allow(conform-extra) D9e: Rust string-table helper for the TS GamepadAxisKind const/union; TS exports no get_/parse_ free functions
pub fn parse_gamepad_axis_kind(value: &str) -> Option<GamepadAxisKind> {
    return match value {
        "StickLeftX" => Some(GamepadAxisKind::StickLeftX),
        "StickLeftY" => Some(GamepadAxisKind::StickLeftY),
        "StickRightX" => Some(GamepadAxisKind::StickRightX),
        "StickRightY" => Some(GamepadAxisKind::StickRightY),
        _ => None,
    };
}

// flight-lint: allow(conform-extra) D9e: Rust string-table helper for the TS GamepadButtonKind const/union; TS exports no get_/parse_ free functions
pub fn parse_gamepad_button_kind(value: &str) -> Option<GamepadButtonKind> {
    return match value {
        "ButtonEast" => Some(GamepadButtonKind::ButtonEast),
        "ButtonNorth" => Some(GamepadButtonKind::ButtonNorth),
        "ButtonSouth" => Some(GamepadButtonKind::ButtonSouth),
        "ButtonWest" => Some(GamepadButtonKind::ButtonWest),
        "DpadDown" => Some(GamepadButtonKind::DpadDown),
        "DpadLeft" => Some(GamepadButtonKind::DpadLeft),
        "DpadRight" => Some(GamepadButtonKind::DpadRight),
        "DpadUp" => Some(GamepadButtonKind::DpadUp),
        "Home" => Some(GamepadButtonKind::Home),
        "Select" => Some(GamepadButtonKind::Select),
        "ShoulderLeft" => Some(GamepadButtonKind::ShoulderLeft),
        "ShoulderRight" => Some(GamepadButtonKind::ShoulderRight),
        "Start" => Some(GamepadButtonKind::Start),
        "StickLeft" => Some(GamepadButtonKind::StickLeft),
        "StickRight" => Some(GamepadButtonKind::StickRight),
        "Touchpad" => Some(GamepadButtonKind::Touchpad),
        "TriggerLeft" => Some(GamepadButtonKind::TriggerLeft),
        "TriggerRight" => Some(GamepadButtonKind::TriggerRight),
        "Misc1" => Some(GamepadButtonKind::Misc1),
        "Misc2" => Some(GamepadButtonKind::Misc2),
        "Misc3" => Some(GamepadButtonKind::Misc3),
        "Misc4" => Some(GamepadButtonKind::Misc4),
        "Misc5" => Some(GamepadButtonKind::Misc5),
        "Misc6" => Some(GamepadButtonKind::Misc6),
        "RightPaddle1" => Some(GamepadButtonKind::RightPaddle1),
        "LeftPaddle1" => Some(GamepadButtonKind::LeftPaddle1),
        "RightPaddle2" => Some(GamepadButtonKind::RightPaddle2),
        "LeftPaddle2" => Some(GamepadButtonKind::LeftPaddle2),
        _ => None,
    };
}

// flight-lint: allow(conform-extra) D9e: Rust string-table helper for the TS GamepadMapping union; TS exports no get_/parse_ free functions
pub fn parse_gamepad_mapping(value: &str) -> Option<GamepadMapping> {
    return match value {
        "standard" => Some(GamepadMapping::Standard),
        "raw" => Some(GamepadMapping::Raw),
        "" => Some(GamepadMapping::Unspecified),
        _ => None,
    };
}

// flight-lint: allow(conform-extra) D9e: Rust string-table helper for the TS InputPointerLockExitOutcome reason union; TS exports no get_/parse_ free functions
pub fn parse_input_pointer_lock_exit_reason(value: &str) -> Option<InputPointerLockExitReason> {
    return match value {
        "ok" => Some(InputPointerLockExitReason::Ok),
        "api-unavailable" => Some(InputPointerLockExitReason::ApiUnavailable),
        "operation-failed" => Some(InputPointerLockExitReason::OperationFailed),
        _ => None,
    };
}

// flight-lint: allow(conform-extra) D9e: Rust string-table helper for the TS InputPointerLockRequestOutcome reason union; TS exports no get_/parse_ free functions
pub fn parse_input_pointer_lock_request_reason(
    value: &str,
) -> Option<InputPointerLockRequestReason> {
    return match value {
        "ok" => Some(InputPointerLockRequestReason::Ok),
        "api-unavailable" => Some(InputPointerLockRequestReason::ApiUnavailable),
        "denied" => Some(InputPointerLockRequestReason::Denied),
        "operation-failed" => Some(InputPointerLockRequestReason::OperationFailed),
        "target-not-found" => Some(InputPointerLockRequestReason::TargetNotFound),
        _ => None,
    };
}

// flight-lint: allow(conform-extra) D9e: Rust string-table helper for the TS MouseWheelMode union; TS exports no get_/parse_ free functions
pub fn parse_mouse_wheel_mode(value: &str) -> Option<MouseWheelMode> {
    return match value {
        "lines" => Some(MouseWheelMode::Lines),
        "pages" => Some(MouseWheelMode::Pages),
        "pixels" => Some(MouseWheelMode::Pixels),
        "unknown" => Some(MouseWheelMode::Unknown),
        _ => None,
    };
}

// flight-lint: allow(conform-extra) D9e: Rust string-table helper for the TS PointerType union; TS exports no get_/parse_ free functions
pub fn parse_pointer_type(value: &str) -> Option<PointerType> {
    return match value {
        "mouse" => Some(PointerType::Mouse),
        "pen" => Some(PointerType::Pen),
        "touch" => Some(PointerType::Touch),
        "unknown" => Some(PointerType::Unknown),
        _ => None,
    };
}

flight_entity::impl_entity!(InputTargetHandle);
flight_entity::impl_entity!(InputSignals);
flight_entity::impl_entity!(InputManager);
flight_entity::impl_entity!(InputState);
flight_entity::impl_entity!(InputKeyRepeatTimer);

impl Default for InputPointerData {
    fn default() -> Self {
        return InputPointerData {
            alt_key: false,
            button: 0,
            buttons: 0,
            ctrl_key: false,
            delta_x: 0.0,
            delta_y: 0.0,
            device_id: -1,
            height: 0.0,
            is_primary: false,
            meta_key: false,
            pointer_id: 0,
            pointer_type: PointerType::default(),
            pressure: 0.0,
            shift_key: false,
            tilt_x: 0.0,
            tilt_y: 0.0,
            time_stamp: 0.0,
            twist: 0.0,
            wheel_mode: MouseWheelMode::default(),
            width: 0.0,
            x: 0.0,
            y: 0.0,
        };
    }
}

impl Default for InputTextData {
    fn default() -> Self {
        return InputTextData {
            is_composing: false,
            selection_begin_index: -1,
            selection_end_index: -1,
            text: String::new(),
        };
    }
}
