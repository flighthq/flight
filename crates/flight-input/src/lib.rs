//! flight-compiler: target-native

mod key_code_lookup;

mod host_explain;
mod input_binding;
mod input_gamepad;
mod input_signals;
mod input_state;
mod input_target;
mod input_timer;
mod key_code;
mod key_modifier;
mod sugar;
mod types;

pub mod contract;

pub use contract::key_code;

// Public lane: the functions exported by pinned TS `index.ts`, plus the locally owned types their
// signatures use. Initializers and `create_input_signals` stay contract-only; entity factories and
// the explicit-clock repeat functions are Rust seams.
pub use contract::advance_input_key_repeat_timer;
pub use contract::apply_gamepad_axis_dead_zone;
pub use contract::apply_gamepad_stick_dead_zone;
pub use contract::attach_gamepad_input;
pub use contract::attach_keyboard_input;
pub use contract::attach_pointer_input;
pub use contract::attach_relative_pointer_input;
pub use contract::attach_text_input;
pub use contract::attach_wheel_input;
pub use contract::connect_input_state_to_input_manager;
pub use contract::create_input_key_repeat_timer;
pub use contract::create_input_manager;
pub use contract::create_input_state;
pub use contract::create_input_target_handle;
pub use contract::detach_gamepad_input;
pub use contract::detach_keyboard_input;
pub use contract::detach_pointer_input;
pub use contract::detach_relative_pointer_input;
pub use contract::detach_text_input;
pub use contract::detach_wheel_input;
pub use contract::end_input_state_frame;
pub use contract::gamepad_mapping;
pub use contract::get_gamepad_axis_name;
pub use contract::get_gamepad_button_name;
pub use contract::get_input_gamepad_axis;
pub use contract::is_input_gamepad_button_down;
pub use contract::is_input_key_down;
pub use contract::is_input_pointer_button_down;
pub use contract::key_modifier;
pub use contract::set_input_text_candidate_rectangle;
pub use contract::start_input_key_repeat_timer;
pub use contract::stop_input_key_repeat_timer;
pub use contract::was_input_gamepad_button_pressed;
pub use contract::was_input_gamepad_button_released;
pub use contract::was_input_key_pressed;
pub use contract::was_input_key_released;

pub use crate::key_code::*;
pub use contract::gamepad_button_kind;

pub use contract::AttachInputOptions;
pub use contract::GamepadAxisKind;
pub use contract::GamepadButtonKind;
pub use contract::GamepadMapping;
pub use contract::GamepadRumbleOptions;
pub use contract::GamepadStickOutput;
pub use contract::HostInputCapabilities;
pub use contract::HostInputDropFileCapability;
pub use contract::HostInputFocusCapability;
pub use contract::HostInputGamepadRumbleCapability;
pub use contract::HostInputIngressCapability;
pub use contract::HostInputPointerLockCapability;
pub use contract::HostInputTargetCapability;
pub use contract::HostInputTextInputCapability;
pub use contract::InputDisposer;
pub use contract::InputGamepadAxisData;
pub use contract::InputGamepadButtonData;
pub use contract::InputGamepadConnectData;
pub use contract::InputIngressAttach;
pub use contract::InputIngressRelease;
pub use contract::InputIngressSink;
pub use contract::InputKeyRepeatOptions;
pub use contract::InputKeyRepeatTimer;
pub use contract::InputKeyboardData;
pub use contract::InputManager;
pub use contract::InputPointerData;
pub use contract::InputPointerLockExitFuture;
pub use contract::InputPointerLockExitOutcome;
pub use contract::InputPointerLockExitReason;
pub use contract::InputPointerLockRequestFuture;
pub use contract::InputPointerLockRequestOutcome;
pub use contract::InputPointerLockRequestReason;
pub use contract::InputRepeatCallback;
pub use contract::InputSignals;
pub use contract::InputState;
pub use contract::InputTargetHandle;
pub use contract::InputTextCandidateRectangle;
pub use contract::InputTextData;
pub use contract::MouseWheelMode;
pub use contract::PointerType;
pub use contract::gamepad_axis_kind;
pub use sugar::*;
