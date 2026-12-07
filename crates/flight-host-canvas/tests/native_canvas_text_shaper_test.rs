use flight_font_formats::{
    SyntheticFontOptions, create_synthetic_font, empty_synthetic_glyph, square_synthetic_glyph,
};
use flight_host_canvas::*;
use flight_host_text::{
    TextHost, create_text_host, get_text_host_glyph_capabilities, load_font_bytes_with_text_host,
};
use flight_textformat::TextFormat;

// Registers family `square`: `A` is a 700-unit square with a 600-unit advance in a 1000-unit em,
// so at 20px it advances 12 and inks 14 rows above the baseline.
fn load_square_font(host: &TextHost) {
    let font = create_synthetic_font(Some(&SyntheticFontOptions {
        advances: Some(vec![500.0, 600.0]),
        codepoints: Some(vec![(65.0, 1.0)]),
        glyphs: Some(vec![empty_synthetic_glyph(), square_synthetic_glyph(700.0)]),
        units_per_em: Some(1_000.0),
        charstrings: None,
        cid: None,
        flavor: None,
        omit_table: None,
    }));
    assert!(load_font_bytes_with_text_host(host, "square", &font, None).is_some());
}

fn square_format(size: f32, letter_spacing: Option<f32>) -> TextFormat {
    return TextFormat {
        align: None,
        block_indent: None,
        bold: None,
        bullet: None,
        color: None,
        font: Some("square".to_string()),
        indent: None,
        italic: None,
        kerning: None,
        leading: None,
        left_margin: None,
        letter_spacing,
        list_marker: None,
        right_margin: None,
        size: Some(size),
        strikethrough: None,
        tab_stops: None,
        target: None,
        underline: None,
        url: None,
        variations: None,
    };
}

mod clear_native_canvas_text_shaper_cache {
    use super::*;

    #[test]
    fn measures_again_after_a_face_loads() {
        let text_host = create_text_host(None);
        let host = create_native_canvas_host(Some(get_text_host_glyph_capabilities(&text_host)));
        let shaper = create_native_canvas_text_shaper(&host);
        let capability = get_native_canvas_text_shaper_capability(&shaper);
        let format = square_format(20.0, None);
        assert_eq!((capability.measure_text)("AA", &format), 0.0);
        load_square_font(&text_host);
        assert_eq!((capability.measure_text)("AA", &format), 0.0);
        clear_native_canvas_text_shaper_cache(&shaper);
        assert_eq!((capability.measure_text)("AA", &format), 24.0);
    }
}

mod create_native_canvas_text_shaper {
    use super::*;

    #[test]
    fn measures_advances_with_the_format_letter_spacing() {
        let text_host = create_text_host(None);
        load_square_font(&text_host);
        let host = create_native_canvas_host(Some(get_text_host_glyph_capabilities(&text_host)));
        let shaper = create_native_canvas_text_shaper(&host);
        let capability = get_native_canvas_text_shaper_capability(&shaper);
        assert_eq!(
            (capability.measure_text)("AA", &square_format(20.0, None)),
            24.0
        );
        let spaced = square_format(20.0, Some(2.0));
        assert_eq!((capability.measure_text)("AA", &spaced), 28.0);
        let unspaced = square_format(20.0, Some(f32::NAN));
        assert_eq!((capability.measure_text)("AA", &unspaced), 24.0);
        assert_eq!(
            (capability.measure_text)("A", &square_format(10.0, None)),
            6.0
        );
        assert!(capability.shape_run.is_none());
    }

    #[test]
    fn reports_font_metrics_from_the_canvas() {
        let text_host = create_text_host(None);
        load_square_font(&text_host);
        let host = create_native_canvas_host(Some(get_text_host_glyph_capabilities(&text_host)));
        let shaper = create_native_canvas_text_shaper(&host);
        let capability = get_native_canvas_text_shaper_capability(&shaper);
        let get_font_metrics = capability.get_font_metrics.as_ref().unwrap();
        let metrics = get_font_metrics(&square_format(20.0, None)).unwrap();
        assert!(metrics.ascent > 0.0);
        assert_eq!(metrics.units_per_em, 20.0);
        assert_eq!(metrics.line_gap, 0.0);
        assert_eq!(metrics.underline_position, -2.0);
        assert_eq!(metrics.underline_thickness, 1.0);
        // The face maps no `H` or `x`, so they have no ink.
        assert_eq!(metrics.cap_height, 0.0);
        assert_eq!(metrics.x_height, 0.0);
    }

    #[test]
    fn measures_nothing_without_glyphs() {
        let host = create_native_canvas_host(None);
        let shaper = create_native_canvas_text_shaper(&host);
        let capability = get_native_canvas_text_shaper_capability(&shaper);
        assert_eq!(
            (capability.measure_text)("AA", &square_format(20.0, None)),
            0.0
        );
    }
}

mod get_native_canvas_text_shaper_capabilities {
    use super::*;

    #[test]
    fn fills_the_shaper_slot_with_the_lent_capability() {
        let host = create_native_canvas_host(None);
        let shaper = create_native_canvas_text_shaper(&host);
        let capabilities = get_native_canvas_text_shaper_capabilities(&shaper);
        let slot = capabilities.shaper.as_ref().unwrap();
        let capability = get_native_canvas_text_shaper_capability(&shaper);
        assert!(std::sync::Arc::ptr_eq(
            &slot.measure_text,
            &capability.measure_text
        ));
    }
}

mod get_native_canvas_text_shaper_capability {
    use super::*;

    #[test]
    fn shares_the_canvas_host_provider() {
        let host = create_native_canvas_host(None);
        let shaper = create_native_canvas_text_shaper(&host);
        let capability = get_native_canvas_text_shaper_capability(&shaper);
        let canvas = get_native_canvas_host_capability(&host);
        assert!(std::sync::Arc::ptr_eq(
            &capability.provider,
            &canvas.provider
        ));
    }
}
