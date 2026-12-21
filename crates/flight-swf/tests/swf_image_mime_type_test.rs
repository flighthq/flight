//! flight-compiler: rust-only
//! Checks the Rust accessors for lossless image MIME constants.

use flight_swf::*;

mod swf_lossless_alpha_mime_type {
    use super::*;

    #[test]
    fn returns_the_lossless_alpha_mime_type_constant() {
        assert_eq!(swf_lossless_alpha_mime_type(), SWF_LOSSLESS_ALPHA_MIME_TYPE);
        assert_eq!(swf_lossless_alpha_mime_type(), "image/x-swf-lossless-alpha");
    }
}

mod swf_lossless_mime_type {
    use super::*;

    #[test]
    fn returns_the_lossless_mime_type_constant() {
        assert_eq!(swf_lossless_mime_type(), SWF_LOSSLESS_MIME_TYPE);
        assert_eq!(swf_lossless_mime_type(), "image/x-swf-lossless");
    }
}
