//! Length refusals for the bitmap region pixel buffers C passes.
//!
//! These SDK functions index a pixel buffer by the region's own width and height, as a TypeScript
//! typed array sized for the region would be. A shorter C buffer would index past its end and
//! panic inside the `extern "C"` wrapper. Each listed wrapper instead refuses, without reading or
//! writing anything, a buffer too short for its region. The region's clipping to the bitmap is
//! unchanged.

/// (function, region parameter, buffer parameter, buffer elements per region pixel).
const REGION_PIXEL_BUFFERS: &[(&str, &str, &str, usize)] = &[
    ("composite_bitmap_pixels", "dest", "pixels", 4),
    ("extract_bitmap_pixels", "source", "out", 4),
    ("extract_bitmap_pixels32", "source", "out", 1),
    ("write_bitmap_pixels", "dest", "pixels", 4),
    ("write_bitmap_pixels32", "dest", "pixels", 1),
];

pub const SOURCE: &str = r#"// The buffer length a region's pixels need at per_pixel elements each; None when it overflows.
fn ffi_bitmap_region_buffer_len(region: &flight_sdk::BitmapRegion, per_pixel: usize) -> Option<usize> {
    let width = usize::try_from(region.width.max(0)).ok()?;
    let height = usize::try_from(region.height.max(0)).ok()?;
    width.checked_mul(height)?.checked_mul(per_pixel)
}
"#;

/// Inserts each listed wrapper's length refusal right after its region NULL check.
pub fn guard(output: &mut String) {
    for &(function, region, buffer, per_pixel) in REGION_PIXEL_BUFFERS {
        let signature = format!("pub unsafe extern \"C\" fn flight_{function}(");
        let start = output
            .find(&signature)
            .unwrap_or_else(|| panic!("flight_{function} is generated"));
        let null_check = format!("    if {region}.is_null() {{ return; }}\n");
        let offset = output[start..]
            .find(&null_check)
            .unwrap_or_else(|| panic!("flight_{function} refuses a NULL {region}"));
        let at = start + offset + null_check.len();
        output.insert_str(
            at,
            &format!(
                "    if ffi_bitmap_region_buffer_len(unsafe {{ &*{region} }}, {per_pixel}).is_none_or(|needed| {buffer}_len < needed) {{ return; }}\n"
            ),
        );
    }
}
