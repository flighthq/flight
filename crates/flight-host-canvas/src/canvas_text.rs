//! Canvas text spacing and run layout: the CSS lengths `letterSpacing` and `wordSpacing` take, and
//! where each glyph of an unshaped run sits once they apply.

// flight-lint: allow-file(f64) D1: spacing lengths are parsed from the CSS string as JS-number doubles and narrowed once into the rasterizer's f32 lanes

/// A CSS `<length>` for `letterSpacing` or `wordSpacing`: device pixels, or ems of the font size.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum CanvasTextSpacing {
    Em(f32),
    Pixels(f32),
}

/// Lays out a run: writes each glyph's pen offset from the run start into `out` and returns the
/// run's advance width. Every glyph advances by its own advance plus `letter_spacing`, and a space
/// or no-break space also by `word_spacing`, so the width includes the spacing after the last
/// glyph, as the DOM measures it.
pub(crate) fn layout_canvas_text_run(
    out: &mut Vec<f32>,
    run: &[(char, f32)],
    letter_spacing: f32,
    word_spacing: f32,
) -> f32 {
    out.clear();
    let mut pen = 0.0;
    for (character, advance) in run {
        out.push(pen);
        pen += advance + letter_spacing;
        if matches!(character, ' ' | '\u{a0}') {
            pen += word_spacing;
        }
    }
    return pen;
}

// A finite CSS number with nothing around it.
fn parse_canvas_text_number(number: &str) -> Option<f64> {
    if number.trim() != number || number.is_empty() {
        return None;
    }
    let value: f64 = number.parse().ok()?;
    return value.is_finite().then_some(value);
}

/// Parses a CSS `<length>`: a number with an absolute unit (`px`, `pt`, `pc`, `in`, `cm`, `mm`,
/// `q`), `em`, or a bare zero. Negative lengths are allowed; anything else is `None`, which leaves
/// the previous spacing in place, as the DOM does.
pub(crate) fn parse_canvas_text_spacing(value: &str) -> Option<CanvasTextSpacing> {
    let value = value.trim().to_ascii_lowercase();
    let units: [(&str, f64); 7] = [
        ("px", 1.0),
        ("pt", 4.0 / 3.0),
        ("pc", 16.0),
        ("in", 96.0),
        ("cm", 96.0 / 2.54),
        ("mm", 96.0 / 25.4),
        ("q", 96.0 / 101.6),
    ];
    if let Some(number) = value.strip_suffix("em") {
        let ems = parse_canvas_text_number(number)?;
        return Some(CanvasTextSpacing::Em(ems as f32));
    }
    for (unit, pixels) in units {
        if let Some(number) = value.strip_suffix(unit) {
            let length = parse_canvas_text_number(number)? * pixels;
            return Some(CanvasTextSpacing::Pixels(length as f32));
        }
    }
    let number = parse_canvas_text_number(&value)?;
    return (number == 0.0).then_some(CanvasTextSpacing::Pixels(0.0));
}

/// The spacing in device pixels at `font_size`.
pub(crate) fn resolve_canvas_text_spacing(spacing: CanvasTextSpacing, font_size: f32) -> f32 {
    return match spacing {
        CanvasTextSpacing::Em(ems) => ems * font_size,
        CanvasTextSpacing::Pixels(pixels) => pixels,
    };
}
