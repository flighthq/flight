//! flight-compiler: default-object SpringConfig
//! flight-compiler: frozen-object SPRING_PRESET_BOUNCY SpringPresetBouncy
//! flight-compiler: frozen-object SPRING_PRESET_GENTLE SpringPresetGentle
//! flight-compiler: frozen-object SPRING_PRESET_STIFF SpringPresetStiff

/// A spring configuration defined by frequency and damping ratio.
///
/// - `damping_ratio`: 0 = undamped, <1 = underdamped (overshoots), 1 = critically damped
///   (fastest no-overshoot), >1 = overdamped
/// - `frequency`: oscillation frequency in Hz (cycles per second)
#[derive(Debug, Clone, Copy, PartialEq, Default)]
#[repr(C)]
pub struct SpringConfig {
    pub damping_ratio: f64,
    pub frequency: f64,
}

/// Builds a `SpringConfig` from the designer-intuitive `frequency` (Hz) and `damping_ratio`
/// (0 undamped, <1 underdamped/overshoots, 1 critical/fastest-no-overshoot, >1 overdamped). This is
/// the primary constructor; use `create_spring_config_from_physical` when starting from raw physics.
pub fn create_spring_config(frequency: f64, damping_ratio: f64) -> SpringConfig {
    let mut out = SpringConfig::default();
    initialize_spring_config(&mut out, frequency, damping_ratio);
    return out;
}

/// Builds a `SpringConfig` from a physical spring: `stiffness` (k), `damping` (c), and `mass` (m).
/// Converts to the mass-independent form via `frequency = sqrt(k / m) / TAU` and
/// `damping_ratio = c / (2 * sqrt(k * m))`, the standard undamped-natural-frequency and
/// damping-ratio identities. Expects positive `stiffness` and `mass`.
pub fn create_spring_config_from_physical(stiffness: f64, damping: f64, mass: f64) -> SpringConfig {
    let frequency = (stiffness / mass).sqrt() / std::f64::consts::TAU;
    let damping_ratio = damping / (2.0 * (stiffness * mass).sqrt());
    return create_spring_config(frequency, damping_ratio);
}

/// The construction initializer of `create_spring_config`: writes `frequency` (Hz) and
/// `damping_ratio` into a pre-allocated `SpringConfig`.
// flight-lint: allow(conform-extra) D23 adds the public configuration initializer
pub fn initialize_spring_config(out: &mut SpringConfig, frequency: f64, damping_ratio: f64) {
    out.damping_ratio = damping_ratio;
    out.frequency = frequency;
}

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

#[cfg(feature = "object-api")]
impl SpringConfig {
    pub fn new(frequency: f64, damping_ratio: f64) -> Self {
        return create_spring_config(frequency, damping_ratio);
    }

    pub fn from_physical(stiffness: f64, damping: f64, mass: f64) -> Self {
        return create_spring_config_from_physical(stiffness, damping, mass);
    }
}

/// Frozen plain-data preset: quick and underdamped for visible overshoot.
pub const SPRING_PRESET_BOUNCY: SpringConfig = SpringConfig {
    damping_ratio: 0.35,
    frequency: 2.0,
};

/// A slower, well-damped profile for soft UI movement with only a restrained overshoot.
pub const SPRING_PRESET_GENTLE: SpringConfig = SpringConfig {
    damping_ratio: 0.8,
    frequency: 1.5,
};

/// A high-frequency critical profile for a fast response without overshoot.
pub const SPRING_PRESET_STIFF: SpringConfig = SpringConfig {
    damping_ratio: 1.0,
    frequency: 4.0,
};
