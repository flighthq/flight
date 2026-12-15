//! flight-compiler: rust-only

//! flight-compiler: rust-only — native carriers for text bounds. TypeScript callers write the
//! bounds spec as an object literal and read `TEXT_BOUNDS_GUTTER` directly, so these have no
//! TypeScript counterpart.

use crate::text_bounds::TEXT_BOUNDS_GUTTER;
use crate::types::{TextAutoSize, TextBoundsSpec};

/// Creates the text bounds record that TypeScript callers author as an object literal.
// flight-lint: allow(conform-extra) D5: native callers need an owned carrier for the source object literal
// flight-ffi: root-state-seam
pub fn create_text_bounds_spec(auto_size: TextAutoSize, height: f32, width: f32) -> TextBoundsSpec {
    return TextBoundsSpec {
        auto_size,
        height,
        width,
        word_wrap: None,
    };
}

/// Returns the gutter used when measuring text bounds.
// flight-lint: allow(conform-extra) exposes the corresponding TypeScript constant as a native value
pub fn text_bounds_gutter() -> f32 {
    return TEXT_BOUNDS_GUTTER;
}
