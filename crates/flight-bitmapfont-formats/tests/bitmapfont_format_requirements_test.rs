//! flight-compiler: rust-only
//! The Rust accessor exposes a requirement namespace constant.

use flight_bitmapfont_formats::bitmap_font_requirement_key_namespace;

mod bitmap_font_requirement_key_namespace {
    use super::*;

    #[test]
    fn returns_the_bitmap_font_requirement_key_namespace() {
        assert_eq!(bitmap_font_requirement_key_namespace(), "bitmapfont");
    }
}
