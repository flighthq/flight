use flight_textformat::*;

mod font_variation {
    use super::*;
    #[test]
    fn preserves_custom_axis_spelling_and_the_given_value() {
        let variation = FontVariation {
            axis: "XTRA".to_string(),
            value: -12.5,
        };
        assert_eq!(variation.axis, "XTRA");
        assert_eq!(variation.value, -12.5);
    }
}

mod font_variation_italic {
    use super::*;

    #[test]
    fn returns_the_exact_italic_tag() {
        assert_eq!(font_variation_italic(), FontVariationItalic);
        assert_eq!(font_variation_italic(), "ital");
    }
}

mod font_variation_optical_size {
    use super::*;

    #[test]
    fn returns_the_exact_optical_size_tag() {
        assert_eq!(font_variation_optical_size(), FontVariationOpticalSize);
        assert_eq!(font_variation_optical_size(), "opsz");
    }
}

mod font_variation_slant {
    use super::*;

    #[test]
    fn returns_the_exact_slant_tag() {
        assert_eq!(font_variation_slant(), FontVariationSlant);
        assert_eq!(font_variation_slant(), "slnt");
    }
}

mod font_variation_weight {
    use super::*;

    #[test]
    fn returns_the_exact_weight_tag() {
        assert_eq!(font_variation_weight(), FontVariationWeight);
        assert_eq!(font_variation_weight(), "wght");
    }
}

mod font_variation_width {
    use super::*;

    #[test]
    fn returns_the_exact_width_tag() {
        assert_eq!(font_variation_width(), FontVariationWidth);
        assert_eq!(font_variation_width(), "wdth");
    }
}
