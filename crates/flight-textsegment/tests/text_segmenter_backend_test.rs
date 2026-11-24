//! flight-compiler: target-native

use flight_textsegment::*;

const FAMILY: &str = "\u{1F468}\u{200D}\u{1F469}\u{200D}\u{1F467}";

fn custom_backend_segment(
    text: &str,
    _granularity: TextSegmentGranularity,
    _locale: Option<&str>,
) -> Vec<TextSegment> {
    vec![TextSegment {
        start: 0,
        end: text.encode_utf16().count(),
        text: text.to_string(),
        is_word_like: None,
    }]
}

fn delegating_backend_segment(
    text: &str,
    granularity: TextSegmentGranularity,
    locale: Option<&str>,
) -> Vec<TextSegment> {
    return (WEB_TEXT_SEGMENTER_BACKEND.segment)(text, granularity, locale);
}

fn create_recording_backend() -> HostTextSegmenterCapability {
    HostTextSegmenterCapability {
        segment: custom_backend_segment,
    }
}

// See agents/rust/api-drift.md (Principal d1eaec43): the TS Intl.Segmenter-removed case stays in TS; the compiled native provider remains available.
mod explain_text_segmenter_backend {
    use super::*;

    #[test]
    fn reports_the_bundled_intl_capability_as_available() {
        assert_eq!(
            explain_text_segmenter_backend(&WEB_TEXT_SEGMENTER_BACKEND),
            TextSegmenterExplanation {
                available: true,
                backend: TextSegmenterKind::WebIntl,
                intl_segmenter_available: true,
            }
        );
    }

    #[test]
    fn classifies_a_copied_bundled_capability_by_its_segment_function() {
        let copied = *WEB_TEXT_SEGMENTER_BACKEND;
        let wrapped = HostTextSegmenterCapability {
            segment: WEB_TEXT_SEGMENTER_BACKEND.segment,
        };
        let expected = TextSegmenterExplanation {
            available: true,
            backend: TextSegmenterKind::WebIntl,
            intl_segmenter_available: true,
        };
        assert_eq!(explain_text_segmenter_backend(&copied), expected);
        assert_eq!(explain_text_segmenter_backend(&wrapped), expected);
    }

    #[test]
    fn identifies_a_capability_with_a_distinct_segment_function_as_custom_even_when_it_delegates_to_the_bundled_one()
     {
        let delegating = HostTextSegmenterCapability {
            segment: delegating_backend_segment,
        };
        assert_eq!(
            explain_text_segmenter_backend(&delegating),
            TextSegmenterExplanation {
                available: true,
                backend: TextSegmenterKind::Custom,
                intl_segmenter_available: true,
            }
        );
    }

    #[test]
    fn identifies_a_custom_capability_independently_of_intl_availability() {
        assert_eq!(
            explain_text_segmenter_backend(&create_recording_backend()),
            TextSegmenterExplanation {
                available: true,
                backend: TextSegmenterKind::Custom,
                intl_segmenter_available: true,
            }
        );
    }
}

mod text_segment_granularity {
    use super::*;

    #[test]
    fn returns_the_native_discriminants_for_exact_namespace_keys() {
        assert_eq!(text_segment_granularity("Grapheme"), Some(0));
        assert_eq!(text_segment_granularity("Word"), Some(1));
        assert_eq!(text_segment_granularity("Sentence"), Some(2));
        assert_eq!(text_segment_granularity("grapheme"), None);
        assert_eq!(text_segment_granularity("WORD"), None);
        assert_eq!(text_segment_granularity(""), None);
    }
}

mod web_text_segmenter_backend {
    use super::*;

    #[test]
    fn provides_the_stable_bundled_intl_fallback() {
        let backend = *WEB_TEXT_SEGMENTER_BACKEND;
        let text = format!("a{}b", FAMILY);
        let texts: Vec<String> = (backend.segment)(&text, TextSegmentGranularity::Grapheme, None)
            .iter()
            .map(|s| s.text.clone())
            .collect();
        assert_eq!(texts, vec!["a", FAMILY, "b"]);
    }

    #[test]
    fn segments_a_zwj_family_emoji_as_a_single_grapheme() {
        let backend = *WEB_TEXT_SEGMENTER_BACKEND;
        let text = format!("a{}b", FAMILY);
        let segments = (backend.segment)(&text, TextSegmentGranularity::Grapheme, None);
        let texts: Vec<&str> = segments.iter().map(|s| s.text.as_str()).collect();
        assert_eq!(texts, vec!["a", FAMILY, "b"]);
        assert_eq!(segments[0].start, 0);
        assert_eq!(segments[0].end, 1);
        assert_eq!(segments[1].start, 1);
        assert_eq!(segments[1].end, 9);
        assert_eq!(segments[2].start, 9);
        assert_eq!(segments[2].end, 10);
    }

    #[test]
    fn reports_is_word_like_for_word_granularity_and_omits_it_otherwise() {
        let backend = *WEB_TEXT_SEGMENTER_BACKEND;
        let words = (backend.segment)("Hi there", TextSegmentGranularity::Word, None);
        assert!(words.iter().all(|s| s.is_word_like.is_some()));
        let graphemes = (backend.segment)("Hi", TextSegmentGranularity::Grapheme, None);
        assert!(graphemes.iter().all(|s| s.is_word_like.is_none()));
    }

    #[test]
    fn produces_gap_free_start_end_offsets_covering_the_whole_string() {
        let backend = *WEB_TEXT_SEGMENTER_BACKEND;
        let segments = (backend.segment)("abc", TextSegmentGranularity::Grapheme, None);
        assert_eq!(
            segments,
            vec![
                TextSegment {
                    start: 0,
                    end: 1,
                    text: "a".to_string(),
                    is_word_like: None,
                },
                TextSegment {
                    start: 1,
                    end: 2,
                    text: "b".to_string(),
                    is_word_like: None,
                },
                TextSegment {
                    start: 2,
                    end: 3,
                    text: "c".to_string(),
                    is_word_like: None,
                },
            ]
        );
    }
}
