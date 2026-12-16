//! flight-compiler: rust-only

//! flight-compiler: rust-only — the Rust carrier for `compute_text_format_font_kerning_string`.
//! TypeScript reads the keyword as the literal union `'none' | 'normal'` its contract signature
//! states, so the enum has no TypeScript counterpart.

/// The `fontKerning` keywords a format can ask a 2D canvas context (or CSS `font-kerning`) for.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(u32)]
pub enum TextFormatFontKerning {
    None,
    Normal,
}
