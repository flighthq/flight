//! flight-compiler: target-native

/// Returns the mask for an exact `KeyModifier` key, or `None` for an unknown key.
// flight-lint: allow(conform-extra) exposes the TypeScript KeyModifier value namespace to native callers
pub fn key_modifier(label: &str) -> Option<u32> {
    const LEFT_SHIFT: u32 = 0x0001;
    const RIGHT_SHIFT: u32 = 0x0002;
    const LEFT_CTRL: u32 = 0x0040;
    const RIGHT_CTRL: u32 = 0x0080;
    const LEFT_ALT: u32 = 0x0100;
    const RIGHT_ALT: u32 = 0x0200;
    const LEFT_META: u32 = 0x0400;
    const RIGHT_META: u32 = 0x0800;

    let mask = match label {
        "ALT" => LEFT_ALT | RIGHT_ALT,
        "CAPS_LOCK" => 0x2000,
        "CTRL" => LEFT_CTRL | RIGHT_CTRL,
        "LEFT_ALT" => LEFT_ALT,
        "LEFT_CTRL" => LEFT_CTRL,
        "LEFT_META" => LEFT_META,
        "LEFT_SHIFT" => LEFT_SHIFT,
        "META" => LEFT_META | RIGHT_META,
        "MODE" => 0x4000,
        "NONE" => 0,
        "NUM_LOCK" => 0x1000,
        "RIGHT_ALT" => RIGHT_ALT,
        "RIGHT_CTRL" => RIGHT_CTRL,
        "RIGHT_META" => RIGHT_META,
        "RIGHT_SHIFT" => RIGHT_SHIFT,
        "SHIFT" => LEFT_SHIFT | RIGHT_SHIFT,
        _ => return None,
    };
    return Some(mask);
}
