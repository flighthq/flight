//! The CSS `font` shorthand as a canvas `font` accepts it, reduced to the glyph rasterize options
//! a host glyph capability takes: `[style] [variant] [weight] <size>px[/<line-height>] <family>`.
//! What Flight's `computeTextFormatFontString` writes (`italic bold 12px Family`) always parses.
//! Anything else is not a font, and the DOM then keeps the previous one.

use flight_font::{
    GlyphRasterizeFontWeight, GlyphRasterizeFontWeightNumber, GlyphRasterizeFontWeightString,
    GlyphRasterizeOptions,
};

/// The DOM's initial canvas font, `10px sans-serif`.
pub(crate) fn create_default_canvas_font() -> GlyphRasterizeOptions {
    return GlyphRasterizeOptions {
        antialiasing: None,
        hinting: None,
        subpixel_offset_x: None,
        font_family: "sans-serif".to_string(),
        font_size: 10.0,
        font_style: None,
        font_weight: None,
    };
}

pub(crate) fn parse_canvas_font(font: &str) -> Option<GlyphRasterizeOptions> {
    let font = font.trim();
    let mut font_style = None;
    let mut font_weight = None;
    let mut rest = font;
    loop {
        let (token, after) = rest.split_once(char::is_whitespace)?;
        if let Some(size) = parse_canvas_font_size(token) {
            let family = parse_canvas_font_family(after)?;
            return Some(GlyphRasterizeOptions {
                antialiasing: None,
                hinting: None,
                subpixel_offset_x: None,
                font_family: family,
                font_size: size,
                font_style,
                font_weight,
            });
        }
        let lower = token.to_ascii_lowercase();
        match lower.as_str() {
            "normal" | "small-caps" => {}
            "italic" | "oblique" => font_style = Some(lower),
            "bold" | "bolder" | "lighter" => {
                font_weight = Some(GlyphRasterizeFontWeight::String(
                    GlyphRasterizeFontWeightString { value: lower },
                ));
            }
            _ => {
                let value: f32 = lower.parse().ok()?;
                if !(value.is_finite() && (1.0..=1000.0).contains(&value)) {
                    return None;
                }
                font_weight = Some(GlyphRasterizeFontWeight::Number(
                    GlyphRasterizeFontWeightNumber { value },
                ));
            }
        }
        rest = after.trim_start();
    }
}

// The first family of a comma list, unquoted; an empty family is not a font.
fn parse_canvas_font_family(families: &str) -> Option<String> {
    let first = families.split(',').next()?.trim();
    let unquoted = first
        .strip_prefix('"')
        .and_then(|value| value.strip_suffix('"'))
        .or_else(|| {
            first
                .strip_prefix('\'')
                .and_then(|value| value.strip_suffix('\''))
        })
        .unwrap_or(first)
        .trim();
    return (!unquoted.is_empty()).then(|| unquoted.to_string());
}

// A `<number>px` size, with an optional `/line-height` the canvas ignores.
fn parse_canvas_font_size(token: &str) -> Option<f32> {
    let size = token.split('/').next()?;
    let value: f32 = size.strip_suffix("px")?.parse().ok()?;
    return (value.is_finite() && value > 0.0).then_some(value);
}
