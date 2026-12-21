//! flight-compiler: target-native

use flight_materials::ColorScaleBias;

use crate::bitmap::invalidate_bitmap;
use crate::bitmap_format::storage_offsets;
use crate::region_access::*;
use crate::types::*;

#[cfg(all(test, feature = "object-api"))]
mod sugar_tests {
    use flight_materials::ColorScaleBias;
    use flight_materials::contract::create_color_scale_bias;

    use crate::contract::*;

    fn test_scale_bias() -> ColorScaleBias {
        let mut out = create_color_scale_bias();
        out.red_scale = 0.5;
        out.blue_scale = 1.5;
        out.red_bias = 0.1;
        out.blue_bias = -0.1;
        return out;
    }

    fn test_bitmap() -> Bitmap {
        let mut out = create_bitmap(4, 4, Some(0x336699ff));
        set_bitmap_pixel(&mut out, 1, 1, 0x00000000);
        set_bitmap_pixel(&mut out, 2, 1, 0xff8000c0);
        return out;
    }

    fn test_region() -> BitmapRegion {
        return create_bitmap_region(
            &std::sync::Arc::new(std::sync::RwLock::new(test_bitmap())),
            0,
            0,
            4,
            4,
        );
    }

    #[test]
    fn bitmap_scroll_matches_scroll_bitmap() {
        let mut a = test_bitmap();
        let mut b = test_bitmap();
        let ra = a.scroll(1, 1);
        let rb = scroll_bitmap(&mut b, 1, 1);
        assert_eq!(format!("{:?}", ra), format!("{:?}", rb));
        assert_eq!(format!("{:?}", a), format!("{:?}", b));
    }

    #[test]
    fn bitmapregion_apply_color_scale_bias_matches_apply_bitmap_color_scale_bias() {
        let mut a = test_region();
        let mut b = test_region();
        let ra = a.apply_color_scale_bias(&test_region(), &test_scale_bias());
        let rb = apply_bitmap_color_scale_bias(&mut b, &test_region(), &test_scale_bias());
        assert_eq!(format!("{:?}", ra), format!("{:?}", rb));
        assert_eq!(format!("{:?}", a), format!("{:?}", b));
    }

    #[test]
    fn bitmapregion_apply_threshold_matches_apply_bitmap_threshold() {
        let mut a = test_region();
        let mut b = test_region();
        let ra = a.apply_threshold(
            &test_region(),
            ThresholdOperation::LessThan,
            128,
            0xff0000ff,
            0xff0000ff,
            true,
        );
        let rb = apply_bitmap_threshold(
            &mut b,
            &test_region(),
            ThresholdOperation::LessThan,
            128,
            0xff0000ff,
            0xff0000ff,
            true,
        );
        assert_eq!(format!("{:?}", ra), format!("{:?}", rb));
        assert_eq!(format!("{:?}", a), format!("{:?}", b));
    }

    #[test]
    fn bitmapregion_merge_matches_merge_bitmap() {
        let mut a = test_region();
        let mut b = test_region();
        let ra = a.merge(&test_region(), 0.5, 0.5, 0.5, 0.5);
        let rb = merge_bitmap(&mut b, &test_region(), 0.5, 0.5, 0.5, 0.5);
        assert_eq!(format!("{:?}", ra), format!("{:?}", rb));
        assert_eq!(format!("{:?}", a), format!("{:?}", b));
    }
}

/// Applies normalized-linear color scale/bias to `source`, writing into `dest`.
pub fn apply_bitmap_color_scale_bias(
    dest: &mut BitmapRegion,
    source: &BitmapRegion,
    ct: &ColorScaleBias,
) {
    return write_region_with_sources(dest, [source], |bitmap, [source_pixels]| {
        let dest_offsets = storage_offsets(bitmap.format);
        let w = dest.width.min(source.width);
        let h = dest.height.min(source.height);
        let sd = &source_pixels;
        let s_bw = source_pixels.width as i32;
        let d_bw = bitmap.width as i32;
        for py in 0..h {
            let sy = source.y + py;
            let dy = dest.y + py;
            if sy < 0 || sy >= source_pixels.height as i32 || dy < 0 || dy >= bitmap.height as i32 {
                continue;
            }
            for px in 0..w {
                let sx = source.x + px;
                let dx = dest.x + px;
                if sx < 0 || sx >= s_bw || dx < 0 || dx >= d_bw {
                    continue;
                }
                let si = (sy as usize * s_bw as usize + sx as usize) * 4;
                let di = (dy as usize * d_bw as usize + dx as usize) * 4;
                let r = sd[si] as f32;
                let g = sd[si + 1] as f32;
                let b = sd[si + 2] as f32;
                let a = sd[si + 3] as f32;
                bitmap.data[di + dest_offsets[0]] = (r * ct.red_scale + ct.red_bias * 255.0)
                    .round()
                    .max(0.0)
                    .min(255.0) as u8;
                bitmap.data[di + 1] = (g * ct.green_scale + ct.green_bias * 255.0)
                    .round()
                    .max(0.0)
                    .min(255.0) as u8;
                bitmap.data[di + dest_offsets[2]] = (b * ct.blue_scale + ct.blue_bias * 255.0)
                    .round()
                    .max(0.0)
                    .min(255.0) as u8;
                bitmap.data[di + 3] = (a * ct.alpha_scale + ct.alpha_bias * 255.0)
                    .round()
                    .max(0.0)
                    .min(255.0) as u8;
            }
        }
        invalidate_bitmap(bitmap);
    });
}

/// Tests each pixel and writes `color`, a packed `0xRRGGBBAA` color (build one with `pack_color` or
/// `pack_opaque_color` from `flight_color`), where the test passes.
pub fn apply_bitmap_threshold(
    dest: &mut BitmapRegion,
    source: &BitmapRegion,
    operation: ThresholdOperation,
    threshold_value: u32,
    color: u32,
    mask: u32,
    copy_source: bool,
) -> u32 {
    return write_region_with_sources(dest, [source], |bitmap, [source_pixels]| {
        let dest_offsets = storage_offsets(bitmap.format);
        let w = dest.width.min(source.width);
        let h = dest.height.min(source.height);
        let sd = &source_pixels;
        let s_bw = source_pixels.width as i32;
        let d_bw = bitmap.width as i32;
        let mut changed = 0u32;
        for py in 0..h {
            let sy = source.y + py;
            let dy = dest.y + py;
            if sy < 0 || sy >= source_pixels.height as i32 || dy < 0 || dy >= bitmap.height as i32 {
                continue;
            }
            for px in 0..w {
                let sx = source.x + px;
                let dx = dest.x + px;
                if sx < 0 || sx >= s_bw || dx < 0 || dx >= d_bw {
                    continue;
                }
                let si = (sy as usize * s_bw as usize + sx as usize) * 4;
                let di = (dy as usize * d_bw as usize + dx as usize) * 4;
                let pixel = (((sd[si] as u32) << 24)
                    | ((sd[si + 1] as u32) << 16)
                    | ((sd[si + 2] as u32) << 8)
                    | (sd[si + 3] as u32))
                    & mask;
                let passes = compare(pixel, &operation, threshold_value);
                if passes {
                    bitmap.data[di + dest_offsets[0]] = ((color >> 24) & 0xff) as u8;
                    bitmap.data[di + 1] = ((color >> 16) & 0xff) as u8;
                    bitmap.data[di + dest_offsets[2]] = ((color >> 8) & 0xff) as u8;
                    bitmap.data[di + 3] = (color & 0xff) as u8;
                    changed += 1;
                } else if copy_source {
                    bitmap.data[di + dest_offsets[0]] = sd[si];
                    bitmap.data[di + 1] = sd[si + 1];
                    bitmap.data[di + dest_offsets[2]] = sd[si + 2];
                    bitmap.data[di + 3] = sd[si + 3];
                }
            }
        }
        invalidate_bitmap(bitmap);
        changed
    });
}

fn compare(a: u32, op: &ThresholdOperation, b: u32) -> bool {
    match op {
        ThresholdOperation::LessThan => a < b,
        ThresholdOperation::LessThanOrEqual => a <= b,
        ThresholdOperation::GreaterThan => a > b,
        ThresholdOperation::GreaterThanOrEqual => a >= b,
        ThresholdOperation::Equal => a == b,
        ThresholdOperation::NotEqual => a != b,
    }
}

/// Blends each channel of `source` into `dest` using per-channel multipliers.
pub fn merge_bitmap(
    dest: &mut BitmapRegion,
    source: &BitmapRegion,
    red_scale: f32,
    green_scale: f32,
    blue_scale: f32,
    alpha_scale: f32,
) {
    return write_region_with_sources(dest, [source], |bitmap, [source_pixels]| {
        let dest_offsets = storage_offsets(bitmap.format);
        let w = dest.width.min(source.width);
        let h = dest.height.min(source.height);
        let sd = &source_pixels;
        let s_bw = source_pixels.width as i32;
        let d_bw = bitmap.width as i32;
        for py in 0..h {
            let sy = source.y + py;
            let dy = dest.y + py;
            if sy < 0 || sy >= source_pixels.height as i32 || dy < 0 || dy >= bitmap.height as i32 {
                continue;
            }
            for px in 0..w {
                let sx = source.x + px;
                let dx = dest.x + px;
                if sx < 0 || sx >= s_bw || dx < 0 || dx >= d_bw {
                    continue;
                }
                let si = (sy as usize * s_bw as usize + sx as usize) * 4;
                let di = (dy as usize * d_bw as usize + dx as usize) * 4;
                bitmap.data[di + dest_offsets[0]] = (sd[si] as f32 * red_scale
                    + bitmap.data[di + dest_offsets[0]] as f32 * (1.0 - red_scale))
                    .round() as u8;
                bitmap.data[di + 1] = (sd[si + 1] as f32 * green_scale
                    + bitmap.data[di + 1] as f32 * (1.0 - green_scale))
                    .round() as u8;
                bitmap.data[di + dest_offsets[2]] = (sd[si + 2] as f32 * blue_scale
                    + bitmap.data[di + dest_offsets[2]] as f32 * (1.0 - blue_scale))
                    .round() as u8;
                bitmap.data[di + 3] = (sd[si + 3] as f32 * alpha_scale
                    + bitmap.data[di + 3] as f32 * (1.0 - alpha_scale))
                    .round() as u8;
            }
        }
        invalidate_bitmap(bitmap);
    });
}

/// Scrolls the content of `out` by (dx, dy), wrapping at the edges.
pub fn scroll_bitmap(out: &mut Bitmap, dx: i32, dy: i32) {
    let scratch = out.data.clone();
    let w = out.width as i32;
    let h = out.height as i32;
    for py in 0..h {
        let src_y = ((py - dy) % h + h) % h;
        for px in 0..w {
            let src_x = ((px - dx) % w + w) % w;
            let si = (src_y as usize * w as usize + src_x as usize) * 4;
            let di = (py as usize * w as usize + px as usize) * 4;
            out.data[di] = scratch[si];
            out.data[di + 1] = scratch[si + 1];
            out.data[di + 2] = scratch[si + 2];
            out.data[di + 3] = scratch[si + 3];
        }
    }
    invalidate_bitmap(out);
}

#[cfg(feature = "object-api")]
impl Bitmap {
    pub fn scroll(&mut self, dx: i32, dy: i32) {
        return scroll_bitmap(self, dx, dy);
    }
}

#[cfg(feature = "object-api")]
impl BitmapRegion {
    pub fn apply_color_scale_bias(&mut self, source: &BitmapRegion, ct: &ColorScaleBias) {
        return apply_bitmap_color_scale_bias(self, source, ct);
    }

    /// See [`apply_bitmap_threshold`]; `color` is a packed `0xRRGGBBAA` color.
    pub fn apply_threshold(
        &mut self,
        source: &BitmapRegion,
        operation: ThresholdOperation,
        threshold_value: u32,
        color: u32,
        mask: u32,
        copy_source: bool,
    ) -> u32 {
        return apply_bitmap_threshold(
            self,
            source,
            operation,
            threshold_value,
            color,
            mask,
            copy_source,
        );
    }

    pub fn merge(
        &mut self,
        source: &BitmapRegion,
        red_scale: f32,
        green_scale: f32,
        blue_scale: f32,
        alpha_scale: f32,
    ) {
        return merge_bitmap(
            self,
            source,
            red_scale,
            green_scale,
            blue_scale,
            alpha_scale,
        );
    }
}
