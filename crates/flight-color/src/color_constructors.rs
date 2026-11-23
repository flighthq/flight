//! flight-compiler: rust-only

use crate::{
    HslColor, HsvColor, LinearColor, allocate_hsl_color, allocate_hsv_color, allocate_linear_color,
};

/// Creates a caller-owned HSL color with the standard channel defaults.
// flight-lint: allow(conform-extra) native counterpart of the TypeScript HslColor constructor
pub fn hsl_color() -> HslColor {
    return allocate_hsl_color();
}

/// Creates a caller-owned HSV color with the standard channel defaults.
// flight-lint: allow(conform-extra) native counterpart of the TypeScript HsvColor constructor
pub fn hsv_color() -> HsvColor {
    return allocate_hsv_color();
}

/// Creates a caller-owned linear color with the standard channel defaults.
// flight-lint: allow(conform-extra) native counterpart of the TypeScript LinearColor constructor
pub fn linear_color() -> LinearColor {
    return allocate_linear_color();
}
