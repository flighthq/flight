//! flight-compiler: target-native

mod bitmap_font;
mod bitmap_font_from_glyph_atlas;
mod bitmap_font_glyph_source;
mod bitmap_font_strings;
mod enable_bitmap_font_guards;
mod explain_bitmap_font_glyph;
mod sugar;
mod summarize_bitmap_font;
mod types;

pub mod contract;

pub use contract::BitmapFont;
pub use contract::BitmapFontClock;
pub use contract::BitmapFontData;
pub use contract::BitmapFontEncoding;
pub use contract::BitmapFontGlyphData;
pub use contract::BitmapFontGlyphExplanation;
pub use contract::BitmapFontGlyphExplanationReason;
pub use contract::BitmapFontGlyphSourceMethods;
pub use contract::BitmapFontGuard;
pub use contract::BitmapFontGuardLogKey;
pub use contract::BitmapFontGuardReason;
pub use contract::BitmapFontGuardState;
pub use contract::BitmapFontGuardStateMethods;
pub use contract::BitmapFontGuardStateRef;
pub use contract::BitmapFontKerningData;
pub use contract::BitmapFontKerningPair;
pub use contract::BitmapFontMethods;
pub use contract::BitmapFontSummary;
pub use contract::GlyphAtlasBitmapFontMethods;

pub use contract::create_bitmap_font;
pub use contract::create_bitmap_font_from_glyph_atlas;
pub use contract::create_bitmap_font_guard_state;
pub use contract::create_glyph_source_from_bitmap_font;
pub use contract::disable_bitmap_font_guards;
pub use contract::enable_bitmap_font_guards;
pub use contract::explain_bitmap_font_glyph;
pub use contract::get_bitmap_font_encoding;
pub use contract::get_bitmap_font_encoding_string;
pub use contract::get_bitmap_font_glyph;
pub use contract::get_bitmap_font_glyph_explanation_reason_string;
pub use contract::get_bitmap_font_guard_log_key_string;
pub use contract::get_bitmap_font_guard_reason_string;
pub use contract::get_bitmap_font_kerning;
pub use contract::get_bitmap_font_metrics;
pub use contract::get_bitmap_font_page;
pub use contract::get_bitmap_font_pages;
pub use contract::has_bitmap_font_glyph;
pub use contract::pack_bitmap_font_kerning_key;
pub use contract::parse_bitmap_font_encoding;
pub use contract::parse_bitmap_font_glyph_explanation_reason;
pub use contract::parse_bitmap_font_guard_log_key;
pub use contract::parse_bitmap_font_guard_reason;
pub use contract::summarize_bitmap_font;
pub use contract::unpack_bitmap_font_kerning_key;
