//! flight-compiler: readonly-fields FontVariation

/// One readonly OpenType tag/value record. Custom tags remain strings, as in the source.
#[derive(Clone, Debug, PartialEq)]
pub struct FontVariation {
    pub axis: String,
    pub value: f32,
}

/// Returns the registered OpenType italic axis tag.
// flight-lint: allow(conform-extra) exposes the corresponding TypeScript constant as a native value
pub fn font_variation_italic() -> &'static str {
    return FontVariationItalic;
}

/// Returns the registered OpenType optical size axis tag.
// flight-lint: allow(conform-extra) exposes the corresponding TypeScript constant as a native value
pub fn font_variation_optical_size() -> &'static str {
    return FontVariationOpticalSize;
}

/// Returns the registered OpenType slant axis tag.
// flight-lint: allow(conform-extra) exposes the corresponding TypeScript constant as a native value
pub fn font_variation_slant() -> &'static str {
    return FontVariationSlant;
}

/// Returns the registered OpenType weight axis tag.
// flight-lint: allow(conform-extra) exposes the corresponding TypeScript constant as a native value
pub fn font_variation_weight() -> &'static str {
    return FontVariationWeight;
}

/// Returns the registered OpenType width axis tag.
// flight-lint: allow(conform-extra) exposes the corresponding TypeScript constant as a native value
pub fn font_variation_width() -> &'static str {
    return FontVariationWidth;
}

#[allow(non_upper_case_globals)]
pub const FontVariationItalic: &str = "ital";
#[allow(non_upper_case_globals)]
pub const FontVariationOpticalSize: &str = "opsz";
#[allow(non_upper_case_globals)]
pub const FontVariationSlant: &str = "slnt";
#[allow(non_upper_case_globals)]
pub const FontVariationWeight: &str = "wght";
#[allow(non_upper_case_globals)]
pub const FontVariationWidth: &str = "wdth";
