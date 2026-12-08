use std::sync::Arc;

use flight_host_canvas::{create_native_canvas_host, get_native_canvas_host_capability};
use flight_host_text::TextHost;
use flight_scene2d_canvas::create_canvas_texture_resolvers;

use crate::support::TestCanvas;

/// A native canvas with a generated square glyph and the text host that owns the font.
pub fn create_test_text_canvas(width: f64, height: f64) -> (TestCanvas, TextHost) {
    use flight_font_formats::{
        SyntheticFontOptions, create_synthetic_font, empty_synthetic_glyph, square_synthetic_glyph,
    };
    use flight_host_text::{
        create_text_host, get_text_host_glyph_capabilities, load_font_bytes_with_text_host,
    };

    let text_host = create_text_host(None);
    let font = create_synthetic_font(Some(&SyntheticFontOptions {
        advances: Some(vec![500.0, 600.0, 250.0]),
        codepoints: Some(vec![(32.0, 2.0), (65.0, 1.0)]),
        glyphs: Some(vec![
            empty_synthetic_glyph(),
            square_synthetic_glyph(700.0),
            empty_synthetic_glyph(),
        ]),
        units_per_em: Some(1_000.0),
        ..Default::default()
    }));
    assert!(load_font_bytes_with_text_host(&text_host, "square", &font, None).is_some());
    let host = create_native_canvas_host(Some(get_text_host_glyph_capabilities(&text_host)));
    let capability = get_native_canvas_host_capability(&host).clone();
    let surface = (capability.create_surface)(width, height).unwrap();
    let resolvers = create_canvas_texture_resolvers(capability);
    return (
        TestCanvas {
            host,
            resolvers,
            surface,
        },
        text_host,
    );
}
