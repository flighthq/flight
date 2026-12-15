//! flight-compiler: target-native

use std::sync::{Arc, RwLock};

use flight_textformat::{TextFormat, create_text_format_range};

use crate::common::empty_text_format;

use flight_text::contract::*;

const FULL: CanvasTextFormatSupport = CanvasTextFormatSupport {
    font_kerning: true,
    letter_spacing: true,
};

const NEITHER: CanvasTextFormatSupport = CanvasTextFormatSupport {
    font_kerning: false,
    letter_spacing: false,
};

fn format(letter_spacing: Option<f32>, kerning: Option<bool>) -> flight_entity::Ref<TextFormat> {
    let mut format = empty_text_format();
    format.letter_spacing = letter_spacing;
    format.kerning = kerning;
    format.size = Some(16.0);
    return Arc::new(RwLock::new(format));
}

mod compute_canvas_text_letter_spacing_fallback {
    use super::*;

    #[test]
    fn adds_the_spacing_after_every_code_point_only_when_the_context_cannot() {
        let spaced = format(Some(3.0), None);
        let spaced = spaced.read().unwrap();
        assert_eq!(
            compute_canvas_text_letter_spacing_fallback("ab\u{1F600}", &spaced, &NEITHER),
            9.0
        );
        assert_eq!(
            compute_canvas_text_letter_spacing_fallback("ab\u{1F600}", &spaced, &FULL),
            0.0
        );
    }
}

mod resolve_canvas_text_format {
    use super::*;

    #[test]
    fn keeps_the_format_a_context_applies_as_written() {
        let spaced = format(Some(3.0), Some(false));
        assert!(Arc::ptr_eq(
            &resolve_canvas_text_format(&spaced, &FULL),
            &spaced
        ));
        let plain = format(None, None);
        assert!(Arc::ptr_eq(
            &resolve_canvas_text_format(&plain, &NEITHER),
            &plain
        ));
    }

    // Without letterSpacing the context draws unspaced, so layout must measure unspaced; without
    // fontKerning it kerns regardless, so layout must measure kerned pairs.
    #[test]
    fn drops_spacing_and_keeps_kerning_a_context_cannot_honour() {
        let source = format(Some(3.0), Some(false));
        let resolved = resolve_canvas_text_format(&source, &NEITHER);
        let resolved = resolved.read().unwrap();
        assert_eq!((resolved.letter_spacing, resolved.kerning), (None, None));
        assert_eq!(resolved.size, Some(16.0));
        let source = source.read().unwrap();
        assert_eq!(
            (source.letter_spacing, source.kerning),
            (Some(3.0), Some(false))
        );
    }
}

mod resolve_canvas_text_format_ranges {
    use super::*;

    #[test]
    fn resolves_only_the_ranges_whose_format_changes() {
        let plain = format(None, None);
        let spaced = format(Some(2.0), None);
        let ranges = vec![
            create_text_format_range(plain.clone(), 0, 3),
            create_text_format_range(spaced.clone(), 3, 6),
        ];
        let support = CanvasTextFormatSupport {
            font_kerning: true,
            letter_spacing: false,
        };
        let resolved = resolve_canvas_text_format_ranges(&ranges, &support);
        assert!(Arc::ptr_eq(&resolved[0].format, &plain));
        assert!(!Arc::ptr_eq(&resolved[1].format, &spaced));
        assert_eq!(resolved[1].format.read().unwrap().letter_spacing, None);
        assert_eq!((resolved[1].start, resolved[1].end), (3, 6));
    }
}
