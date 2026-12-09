// This file is included in the host-canvas section when the host-text feature is also built. The
// text host crosses as `void *` so the declaration needs only the canvas section's own typedef.

#[doc = "flight-ffi section|FLIGHT_HOST_CANVAS"]
#[doc = "flight-ffi contract|Creates a native software Canvas 2D host whose surfaces draw and measure text through the glyph rasterizer of a live text host (FLIGHT_HOST_TEXT), and returns an owned opaque host; release it with flight_destroy_native_canvas_host. text_host is a FlightTextHost. Text draws in the faces loaded into that text host, by family name. The canvas host keeps the rasterizer, not the text host: once the text host is disposed, text on these surfaces draws and measures nothing. Returns NULL for a NULL, disposed, unknown or foreign text host, a contained panic, or an exhausted handle sequence."]
#[doc = "flight-ffi ownership|owned-return|flight_destroy_native_canvas_host|FfiNativeCanvasHostHandle"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_create_native_canvas_host_with_text_host(
    text_host: *mut std::ffi::c_void,
) -> *mut FfiNativeCanvasHostHandle {
    let Some(glyphs) = ffi_with_text_host(text_host.cast::<FfiTextHostHandle>(), |entry| {
        return flight_host_text::get_text_host_glyph_capabilities(&entry.host).clone();
    }) else {
        return std::ptr::null_mut();
    };
    return ffi_register_native_canvas_host(Some(&glyphs));
}
