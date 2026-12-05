//! The text and font inputs C builds that no generated wrapper produces: a text layout context, the
//! SDK's DEFLATE decompressor as a `Decompressor` value, and the plain construction input of a
//! static bitmap font, filled one glyph and one page at a time.
//!
//! `create_text_layout_context` is a Rust-only constructor (no TypeScript export), and
//! `decompress_deflate` already crosses as a call, so neither reaches C as a value on its own.

pub const SOURCE: &str = r#"#[doc = "flight-ffi contract|Creates a caller-owned shared TextLayoutContext without a host text shaper, for text labels and the text label guards."]
#[doc = "flight-ffi ownership|owned-return|flight_free_text_layout_context_ref|flight_sdk::Ref<flight_sdk::text::contract::TextLayoutContext>"]
#[unsafe(no_mangle)]
pub extern "C" fn flight_create_text_layout_context() -> *mut flight_sdk::Ref<flight_sdk::text::contract::TextLayoutContext> {
    Box::into_raw(Box::new(flight_sdk::text::contract::create_text_layout_context(None)))
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_free_text_layout_context_ref(context: *mut flight_sdk::Ref<flight_sdk::text::contract::TextLayoutContext>) {
    if !context.is_null() {
        unsafe { drop(Box::from_raw(context)); }
    }
}
#[doc = "flight-ffi contract|Returns a new owned Decompressor holding the SDK's DEFLATE/zlib decompressor (decompress_deflate) as a value, for the WOFF readers and any function that takes a Decompressor. Release it with flight_free_decompressor."]
#[doc = "flight-ffi ownership|owned-return|flight_free_decompressor|flight_sdk::Decompressor"]
#[unsafe(no_mangle)]
pub extern "C" fn flight_create_deflate_decompressor() -> *mut flight_sdk::Decompressor {
    let value: flight_sdk::Decompressor = std::sync::Arc::new(flight_sdk::decompress_deflate);
    Box::into_raw(Box::new(value))
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_free_decompressor(decompressor: *mut flight_sdk::Decompressor) {
    if !decompressor.is_null() {
        unsafe { drop(Box::from_raw(decompressor)); }
    }
}
#[doc = "flight-ffi contract|Creates a caller-owned BitmapFontGlyphData for codepoint with zero geometry and no page; set its fields through its accessors, then copy it into font data with flight_push_bitmap_font_data_glyph."]
#[doc = "flight-ffi ownership|owned-return|flight_free_bitmap_font_glyph_data|flight_sdk::BitmapFontGlyphData"]
#[unsafe(no_mangle)]
pub extern "C" fn flight_create_bitmap_font_glyph_data(codepoint: u32) -> *mut flight_sdk::BitmapFontGlyphData {
    Box::into_raw(Box::new(flight_sdk::BitmapFontGlyphData { advance: 0.0, bearing_x: 0, bearing_y: 0, codepoint, height: 0, page: None, width: 0, x: 0, y: 0 }))
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_free_bitmap_font_glyph_data(glyph: *mut flight_sdk::BitmapFontGlyphData) {
    if !glyph.is_null() {
        unsafe { drop(Box::from_raw(glyph)); }
    }
}
#[doc = "flight-ffi contract|Creates caller-owned BitmapFontData with a copy of metrics (NULL for zero metrics), no encoding, glyphs, kerning or pages, for flight_create_bitmap_font."]
#[doc = "flight-ffi ownership|owned-return|flight_free_bitmap_font_data|flight_sdk::BitmapFontData"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_create_bitmap_font_data(metrics: *const flight_sdk::GlyphMetrics) -> *mut flight_sdk::BitmapFontData {
    let metrics = unsafe { metrics.as_ref() }.copied().unwrap_or_default();
    Box::into_raw(Box::new(flight_sdk::BitmapFontData { encoding: None, glyphs: Vec::new(), kerning: None, metrics, pages: Vec::new() }))
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_free_bitmap_font_data(data: *mut flight_sdk::BitmapFontData) {
    if !data.is_null() {
        unsafe { drop(Box::from_raw(data)); }
    }
}
#[doc = "flight-ffi contract|Appends a copy of glyph to data's glyphs. False when data or glyph is NULL."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_push_bitmap_font_data_glyph(data: *mut flight_sdk::BitmapFontData, glyph: *const flight_sdk::BitmapFontGlyphData) -> bool {
    let (Some(data), Some(glyph)) = (unsafe { data.as_mut() }, unsafe { glyph.as_ref() }) else { return false; };
    data.glyphs.push(glyph.clone());
    true
}
#[doc = "flight-ffi contract|Appends the next indexed page to data: a share of atlas (a Ref<TextureAtlas> handle the caller keeps and still frees), or a sparse hole when atlas is NULL. False when data is NULL."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_push_bitmap_font_data_page(data: *mut flight_sdk::BitmapFontData, atlas: *const flight_sdk::Ref<flight_sdk::TextureAtlas>) -> bool {
    let Some(data) = (unsafe { data.as_mut() }) else { return false; };
    data.pages.push(unsafe { atlas.as_ref() }.cloned());
    true
}
"#;
