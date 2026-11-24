//! flight-compiler: target-native

/// Returns the lossless-with-alpha SWF image MIME type, `SWF_LOSSLESS_ALPHA_MIME_TYPE`.
// flight-lint: allow(conform-extra) exposes the corresponding TypeScript constant as a native value
pub fn swf_lossless_alpha_mime_type() -> &'static str {
    return SWF_LOSSLESS_ALPHA_MIME_TYPE;
}

/// Returns the lossless SWF image MIME type, `SWF_LOSSLESS_MIME_TYPE`.
// flight-lint: allow(conform-extra) exposes the corresponding TypeScript constant as a native value
pub fn swf_lossless_mime_type() -> &'static str {
    return SWF_LOSSLESS_MIME_TYPE;
}

pub const SWF_LOSSLESS_ALPHA_MIME_TYPE: &str = "image/x-swf-lossless-alpha";
pub const SWF_LOSSLESS_MIME_TYPE: &str = "image/x-swf-lossless";
