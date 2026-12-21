//! flight-compiler: rust-only
//! Only Rust exposes numeric text segmenter discriminants.

use flight_textsegment::text_segmenter_kind;

mod text_segmenter_kind {
    use super::*;

    #[test]
    fn returns_the_native_discriminants_for_exact_namespace_keys() {
        assert_eq!(text_segmenter_kind("Custom"), Some(0));
        assert_eq!(text_segmenter_kind("WebIntl"), Some(1));
        assert_eq!(text_segmenter_kind("custom"), None);
        assert_eq!(text_segmenter_kind("web-intl"), None);
        assert_eq!(text_segmenter_kind(""), None);
    }
}
