//! flight-compiler: target-native

use std::sync::Arc;

use flight_host::Canvas2DContext;
use flight_surface::CanvasSurface;
use flight_text::contract::{
    compute_text_format_font_string, compute_text_format_letter_spacing_string,
};
use flight_textlayout::contract::TextMeasureFunction;

/// Uses a caller-owned canvas surface to measure text outside a render pass.
pub fn create_canvas_text_measure(surface: &CanvasSurface) -> TextMeasureFunction {
    return canvas_text_measure(surface.context.handle.clone());
}

pub(crate) fn canvas_text_measure(context: Arc<dyn Canvas2DContext>) -> TextMeasureFunction {
    return Arc::new(move |text, format| {
        context.set_font(&compute_text_format_font_string(format));
        context.set_letter_spacing(&compute_text_format_letter_spacing_string(format));
        return context.measure_text(text).width;
    });
}
