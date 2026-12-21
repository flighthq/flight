//! flight-compiler: rust-only
//! Native keys map to numeric discriminants. TypeScript uses string-valued gamepad enums.

use crate::types::{GamepadMapping, parse_gamepad_axis_kind, parse_gamepad_button_kind};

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
