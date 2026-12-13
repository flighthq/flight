//! flight-compiler: rust-only

use super::*;

mod create_text_layout_context {
    use super::*;

    #[test]
    fn creates_an_empty_caller_owned_context() {
        let context = create_text_layout_context(None);
        let context = context.read().unwrap();
        assert!(context.guard.is_none());
        assert!(context.host_text_shaper.is_none());
    }
}

mod get_text_layout_context_font_metrics {
    use super::*;
    use flight_textshaper::TextFontMetricsFunction;
    use std::sync::Arc;

    fn shaper_with_font_metrics(
        get_font_metrics: Option<TextFontMetricsFunction>,
    ) -> flight_textshaper::HostTextShaperCapability {
        return flight_textshaper::HostTextShaperCapability {
            provider: Arc::new(()),
            get_code_point_for_glyph: None,
            get_font_metrics,
            get_glyph_extents: None,
            get_glyph_index_for_code_point: None,
            get_glyph_name: None,
            measure_text: Arc::new(|text, _format| text.len() as f32 * 10.0),
            shape_run: None,
        };
    }

    #[test]
    fn reads_the_font_metrics_of_the_context_host_text_shaper() {
        let read: TextFontMetricsFunction = Arc::new(|_format| {
            return Some(flight_textshaper::FontMetrics {
                ascent: 800.0,
                cap_height: 700.0,
                descent: 200.0,
                line_gap: 0.0,
                underline_position: -100.0,
                underline_thickness: 50.0,
                units_per_em: 1000.0,
                x_height: 500.0,
            });
        });
        let context = create_text_layout_context(Some(shaper_with_font_metrics(Some(read))));
        let metrics = get_text_layout_context_font_metrics(&context.read().unwrap())
            .expect("font metrics reader");
        let font_metrics = metrics(&empty_text_format()).expect("font metrics");
        assert_eq!(font_metrics.ascent, 800.0);
        assert_eq!(font_metrics.units_per_em, 1000.0);
    }

    #[test]
    fn has_none_without_a_shaper_or_when_the_shaper_cannot_read_metrics() {
        let bare = create_text_layout_context(None);
        assert!(get_text_layout_context_font_metrics(&bare.read().unwrap()).is_none());
        let unread = create_text_layout_context(Some(shaper_with_font_metrics(None)));
        assert!(get_text_layout_context_font_metrics(&unread.read().unwrap()).is_none());
    }
}
