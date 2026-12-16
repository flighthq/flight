use crate::common::*;
use flight_text::contract::*;

mod compute_text_format_font_kerning_string {
    use super::*;

    #[test]
    fn kerns_unless_the_format_turns_kerning_off() {
        let mut format = empty_text_format();
        let unset = compute_text_format_font_kerning_string(&format);
        format.kerning = Some(true);
        assert_eq!(compute_text_format_font_kerning_string(&format), unset);
        format.kerning = Some(false);
        assert_ne!(compute_text_format_font_kerning_string(&format), unset);
    }

    /// flight-compiler: rust-only — TypeScript reads the keyword as the literal union its contract
    /// signature states, so the Rust enum it names has no TypeScript counterpart.
    #[test]
    fn names_normal_unless_the_format_turns_kerning_off() {
        let mut format = empty_text_format();
        assert_eq!(
            compute_text_format_font_kerning_string(&format),
            TextFormatFontKerning::Normal
        );
        format.kerning = Some(true);
        assert_eq!(
            compute_text_format_font_kerning_string(&format),
            TextFormatFontKerning::Normal
        );
        format.kerning = Some(false);
        assert_eq!(
            compute_text_format_font_kerning_string(&format),
            TextFormatFontKerning::None
        );
    }
}

mod compute_text_format_font_string {
    use super::*;

    #[test]
    fn returns_a_css_font_string_from_format_properties() {
        let mut format = empty_text_format();
        format.size = Some(16.0);
        format.font = Some("Arial".to_string());
        format.bold = Some(false);
        format.italic = Some(false);
        assert_eq!(
            compute_text_format_font_string(&format),
            "normal normal 16px Arial"
        );
    }

    #[test]
    fn includes_bold_and_italic_when_set() {
        let mut format = empty_text_format();
        format.size = Some(12.0);
        format.font = Some("sans-serif".to_string());
        format.bold = Some(true);
        format.italic = Some(true);
        assert_eq!(
            compute_text_format_font_string(&format),
            "italic bold 12px sans-serif"
        );
    }

    #[test]
    fn uses_defaults_when_size_and_font_are_omitted() {
        assert_eq!(
            compute_text_format_font_string(&empty_text_format()),
            "normal normal 12px sans-serif"
        );
    }

    #[test]
    fn uses_italic_style_when_italic_is_true() {
        let mut format = empty_text_format();
        format.italic = Some(true);
        assert!(compute_text_format_font_string(&format).starts_with("italic "));
    }

    #[test]
    fn uses_bold_weight_when_bold_is_true() {
        let mut format = empty_text_format();
        format.bold = Some(true);
        assert!(compute_text_format_font_string(&format).contains(" bold "));
    }
}

mod compute_text_format_letter_spacing_string {
    use super::*;

    #[test]
    fn returns_the_tracking_as_a_css_pixel_length() {
        let mut format = empty_text_format();
        format.letter_spacing = Some(2.5);
        assert_eq!(compute_text_format_letter_spacing_string(&format), "2.5px");
    }

    #[test]
    fn resets_to_zero_when_the_format_sets_no_tracking() {
        assert_eq!(
            compute_text_format_letter_spacing_string(&empty_text_format()),
            "0px"
        );
    }
}
