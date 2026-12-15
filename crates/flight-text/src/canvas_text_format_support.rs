//! flight-compiler: target-native
//! flight-compiler: contract computeCanvasTextLetterSpacingFallback explainCanvasTextFormatSupport resolveCanvasTextFormat resolveCanvasTextFormatRanges
//! flight-compiler: root-only explainCanvasTextFormatSupport

// flight-lint: conform-skip(explainCanvasTextFormatSupport) reads a browser 2D context's own properties; the native Rust canvas applies letter spacing and never kerns, so what it measures is what it draws

use std::sync::{Arc, RwLock};

use flight_entity::Ref;
use flight_textformat::{TextFormat, TextFormatRange, create_text_format_range};

use crate::types::CanvasTextFormatSupport;

/// The width a context that cannot apply letter spacing leaves out of `text`'s measurement (TS
/// `computeCanvasTextLetterSpacingFallback`): the format's spacing after every code point, as canvas
/// and CSS letter spacing both place it, or 0 when the context applies spacing itself. A renderer that
/// measures on such a context but draws with spacing (CSS `letter-spacing`) adds this to each
/// measurement so layout matches what it draws.
// flight-lint: allow(f32) measurement widths are the f32 textlayout lane
pub fn compute_canvas_text_letter_spacing_fallback(
    text: &str,
    format: &TextFormat,
    support: &CanvasTextFormatSupport,
) -> f32 {
    if support.letter_spacing {
        return 0.0;
    }
    return format.letter_spacing.unwrap_or(0.0) * text.chars().count() as f32;
}

/// The format a 2D context actually draws (TS `resolveCanvasTextFormat`): letter spacing dropped when
/// the context cannot apply it, and kerning left on when the context cannot turn it off. Layout
/// measured with this format places every run where the context draws it, and each run is still drawn
/// whole and shaped. Returns `format` itself when the context applies the format as written.
pub fn resolve_canvas_text_format(
    format: &Ref<TextFormat>,
    support: &CanvasTextFormatSupport,
) -> Ref<TextFormat> {
    let (drop_spacing, keep_kerning) = {
        let format = format.read().unwrap();
        (
            !support.letter_spacing && format.letter_spacing.unwrap_or(0.0) != 0.0,
            !support.font_kerning && format.kerning == Some(false),
        )
    };
    if !drop_spacing && !keep_kerning {
        return format.clone();
    }
    let mut resolved = format.read().unwrap().clone();
    if drop_spacing {
        resolved.letter_spacing = None;
    }
    if keep_kerning {
        resolved.kerning = None;
    }
    return Arc::new(RwLock::new(resolved));
}

/// `ranges` with each format resolved for `support` (TS `resolveCanvasTextFormatRanges`). Ranges whose
/// format the context applies as written keep their format.
pub fn resolve_canvas_text_format_ranges(
    ranges: &[TextFormatRange],
    support: &CanvasTextFormatSupport,
) -> Vec<TextFormatRange> {
    return ranges
        .iter()
        .map(|range| {
            let format = resolve_canvas_text_format(&range.format, support);
            if Arc::ptr_eq(&format, &range.format) {
                return range.clone();
            }
            return create_text_format_range(format, range.start, range.end);
        })
        .collect();
}
