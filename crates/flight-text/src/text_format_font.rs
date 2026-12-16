//! flight-compiler: root-only computeTextFormatFontString

use flight_textformat::TextFormat;

use crate::text_format_font_kerning::TextFormatFontKerning;

/// The keyword a 2D canvas context's `fontKerning` (or the CSS `font-kerning` property) takes for a
/// format: `none` when the format turns kerning off, else `normal`. Layout applies pair kerning
/// unless the format sets `kerning` to false, so a context that measures or draws the format sets
/// this beside its font string; a browser's default would kern a run that layout placed unkerned.
pub fn compute_text_format_font_kerning_string(format: &TextFormat) -> TextFormatFontKerning {
    if format.kerning == Some(false) {
        return TextFormatFontKerning::None;
    }
    return TextFormatFontKerning::Normal;
}

pub fn compute_text_format_font_string(format: &TextFormat) -> String {
    let style = if format.italic.unwrap_or(false) {
        "italic"
    } else {
        "normal"
    };
    let weight = if format.bold.unwrap_or(false) {
        "bold"
    } else {
        "normal"
    };
    let size = format.size.unwrap_or(12.0);
    let family = format.font.as_deref().unwrap_or("sans-serif");
    return format!("{style} {weight} {size}px {family}");
}

/// The CSS length a 2D canvas context's `letterSpacing` takes for a format's tracking, in pixels, and
/// `0px` when the format sets none. A text measure function reports advances that include the format's
/// tracking, so every context that measures or draws the format sets this beside its font string;
/// contexts are reused across formats, so an unset format must still reset it.
pub fn compute_text_format_letter_spacing_string(format: &TextFormat) -> String {
    let spacing = format.letter_spacing.unwrap_or(0.0);
    return format!("{spacing}px");
}
