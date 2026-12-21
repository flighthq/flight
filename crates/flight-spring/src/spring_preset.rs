//! flight-compiler: rust-only — JS exposes frozen values directly.

use super::spring_config::*;

/// Returns a copy of the bouncy spring preset.
// flight-lint: allow(conform-extra) exposes the frozen preset as a native value
pub fn spring_preset_bouncy() -> SpringConfig {
    return SPRING_PRESET_BOUNCY;
}

/// Returns a copy of the gentle spring preset.
// flight-lint: allow(conform-extra) exposes the frozen preset as a native value
pub fn spring_preset_gentle() -> SpringConfig {
    return SPRING_PRESET_GENTLE;
}

/// Returns a copy of the stiff spring preset.
// flight-lint: allow(conform-extra) exposes the frozen preset as a native value
pub fn spring_preset_stiff() -> SpringConfig {
    return SPRING_PRESET_STIFF;
}
