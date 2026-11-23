//! flight-compiler: target-native

/// The requirement-key namespace for this format family.
pub const BITMAP_FONT_REQUIREMENT_KEY_NAMESPACE: &str = "bitmapfont";

/// Returns the requirement-key namespace for bitmap font formats.
// flight-lint: allow(conform-extra) exposes the corresponding TypeScript constant as a native value
pub fn bitmap_font_requirement_key_namespace() -> &'static str {
    return BITMAP_FONT_REQUIREMENT_KEY_NAMESPACE;
}
