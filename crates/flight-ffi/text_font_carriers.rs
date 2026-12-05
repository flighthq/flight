//! The text and font inputs C builds that no generated wrapper produces: a text layout context and
//! the SDK's DEFLATE decompressor as a `Decompressor` value.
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
"#;
