//! flight-compiler: rust-only

use flight_textlayout::contract::*;

mod create_text_bounds_spec {
    use super::*;

    #[test]
    fn preserves_required_fields_and_leaves_word_wrap_absent() {
        let spec = create_text_bounds_spec(TextAutoSize::Right, 80.0, 120.0);
        assert_eq!(spec.auto_size, TextAutoSize::Right);
        assert_eq!(spec.height, 80.0);
        assert_eq!(spec.width, 120.0);
        assert_eq!(spec.word_wrap, None);
    }
}

mod text_bounds_gutter {
    use super::*;

    #[test]
    fn equals_text_layout_gutter() {
        assert_eq!(TEXT_BOUNDS_GUTTER, TEXT_LAYOUT_GUTTER);
        assert_eq!(flight_textlayout::text_bounds_gutter(), TEXT_BOUNDS_GUTTER);
    }
}
