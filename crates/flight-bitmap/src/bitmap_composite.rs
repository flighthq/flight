//! flight-compiler: target-native

use crate::bitmap::invalidate_bitmap;
use crate::bitmap_format::storage_offsets;
use crate::region_access::*;
use crate::types::*;
use flight_entity::Uint8Array;

#[cfg(all(test, feature = "object-api"))]
mod sugar_tests {
    use crate::contract::*;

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
    fn bitmapregion_composite_pixels_matches_composite_bitmap_pixels() {
        let mut a = test_region();
        let mut b = test_region();
        let ra = a.composite_pixels(&vec![7u8; 64], BitmapCompositeMode::Multiply);
        let rb = composite_bitmap_pixels(&mut b, &vec![7u8; 64], BitmapCompositeMode::Multiply);
        assert_eq!(format!("{:?}", ra), format!("{:?}", rb));
        assert_eq!(format!("{:?}", a), format!("{:?}", b));
    }

    #[test]
    fn bitmapregion_composite_region_matches_composite_bitmap_region() {
        let mut a = test_region();
        let mut b = test_region();
        let ra = a.composite_region(&test_region(), BitmapCompositeMode::Multiply);
        let rb = composite_bitmap_region(&mut b, &test_region(), BitmapCompositeMode::Multiply);
        assert_eq!(format!("{:?}", ra), format!("{:?}", rb));
        assert_eq!(format!("{:?}", a), format!("{:?}", b));
    }

    #[test]
    fn bitmapregion_write_pixels_matches_write_bitmap_pixels() {
        let mut a = test_region();
        let mut b = test_region();
        let ra = a.write_pixels(&vec![7u8; 64]);
        let rb = write_bitmap_pixels(&mut b, &vec![7u8; 64]);
        assert_eq!(format!("{:?}", ra), format!("{:?}", rb));
        assert_eq!(format!("{:?}", a), format!("{:?}", b));
    }

    #[test]
    fn bitmapregion_write_pixels32_matches_write_bitmap_pixels32() {
        let mut a = test_region();
        let mut b = test_region();
        let ra = a.write_pixels32(&vec![0x11223344u32; 16]);
        let rb = write_bitmap_pixels32(&mut b, &vec![0x11223344u32; 16]);
        assert_eq!(format!("{:?}", ra), format!("{:?}", rb));
        assert_eq!(format!("{:?}", a), format!("{:?}", b));
    }
}

fn blend_channel(mode: BitmapCompositeMode, cb: f32, cs: f32) -> f32 {
    match mode {
        BitmapCompositeMode::Multiply => (cb * cs) / 255.0,
        BitmapCompositeMode::Screen => cb + cs - (cb * cs) / 255.0,
        BitmapCompositeMode::Add => (cb + cs).min(255.0),
        BitmapCompositeMode::Subtract => (cb - cs).max(0.0),
        BitmapCompositeMode::Darken => cb.min(cs),
        BitmapCompositeMode::Lighten => cb.max(cs),
        BitmapCompositeMode::Difference => (cb - cs).abs(),
        BitmapCompositeMode::Exclusion => cb + cs - (2.0 * cb * cs) / 255.0,
        BitmapCompositeMode::Overlay => {
            if cb < 128.0 {
                (2.0 * cb * cs) / 255.0
            } else {
                255.0 - (2.0 * (255.0 - cb) * (255.0 - cs)) / 255.0
            }
        }
        BitmapCompositeMode::HardLight => {
            if cs < 128.0 {
                (2.0 * cb * cs) / 255.0
            } else {
                255.0 - (2.0 * (255.0 - cb) * (255.0 - cs)) / 255.0
            }
        }
        BitmapCompositeMode::SoftLight => soft_light_channel(cb, cs),
        BitmapCompositeMode::ColorDodge => {
            if cs >= 255.0 {
                255.0
            } else {
                ((cb * 255.0) / (255.0 - cs)).min(255.0)
            }
        }
        BitmapCompositeMode::ColorBurn => {
            if cs <= 0.0 {
                0.0
            } else {
                255.0 - (((255.0 - cb) * 255.0) / cs).min(255.0)
            }
        }
        BitmapCompositeMode::Invert => 255.0 - cb,
        _ => cs,
    }
}

/// Composites pixels over dest using the given mode.
// flight-lint: allow(conform-array) pixel ruling (agents/rust/ir-vocabulary.md): no clamped array in the IR; TS Uint8ClampedArray pixel buffers become Uint8Array, stores clamp explicitly
pub fn composite_bitmap_pixels(
    dest: &mut BitmapRegion,
    pixels: &Uint8Array,
    mode: BitmapCompositeMode,
) {
    return write_region_bitmap(dest, |bitmap| {
        for py in 0..dest.height {
            let y = dest.y + py;
            if y < 0 || y >= bitmap.height as i32 {
                continue;
            }
            for px in 0..dest.width {
                let x = dest.x + px;
                if x < 0 || x >= bitmap.width as i32 {
                    continue;
                }
                let si = (py as usize * dest.width as usize + px as usize) * 4;
                let di = (y as usize * bitmap.width as usize + x as usize) * 4;
                composite_pixel_into(
                    &mut bitmap.data,
                    bitmap.format,
                    di,
                    pixels[si],
                    pixels[si + 1],
                    pixels[si + 2],
                    pixels[si + 3],
                    mode,
                );
            }
        }
        invalidate_bitmap(bitmap);
    });
}

/// Composites source region over dest region.
pub fn composite_bitmap_region(
    dest: &mut BitmapRegion,
    source: &BitmapRegion,
    mode: BitmapCompositeMode,
) {
    return write_region_with_sources(dest, [source], |bitmap, [source_pixels]| {
        let sw = dest.width.min(source.width);
        let sh = dest.height.min(source.height);
        let sd = &source_pixels;
        for py in 0..sh {
            let source_y = source.y + py;
            let y = dest.y + py;
            if source_y < 0
                || source_y >= source_pixels.height as i32
                || y < 0
                || y >= bitmap.height as i32
            {
                continue;
            }
            for px in 0..sw {
                let source_x = source.x + px;
                let x = dest.x + px;
                if source_x < 0
                    || source_x >= source_pixels.width as i32
                    || x < 0
                    || x >= bitmap.width as i32
                {
                    continue;
                }
                let si = (source_y as usize * source_pixels.width as usize + source_x as usize) * 4;
                let di = (y as usize * bitmap.width as usize + x as usize) * 4;
                composite_pixel_into(
                    &mut bitmap.data,
                    bitmap.format,
                    di,
                    sd[si],
                    sd[si + 1],
                    sd[si + 2],
                    sd[si + 3],
                    mode,
                );
            }
        }
        invalidate_bitmap(bitmap);
    });
}

fn composite_pixel_into(
    dest: &mut [u8],
    format: PixelFormat,
    di: usize,
    r: u8,
    g: u8,
    b: u8,
    a: u8,
    mode: BitmapCompositeMode,
) {
    let format_offsets = storage_offsets(format);
    let src_a = a as f32 / 255.0;
    let dst_a = dest[di + 3] as f32 / 255.0;
    let (fa, fb) = porter_duff_factors(mode, src_a, dst_a);
    let out_a = fa * src_a + fb * dst_a;
    if out_a <= 0.0 {
        dest[di + format_offsets[0]] = 0;
        dest[di + 1] = 0;
        dest[di + format_offsets[2]] = 0;
        dest[di + 3] = 0;
        return;
    }
    let cb_r = dest[di + format_offsets[0]] as f32;
    let cb_g = dest[di + 1] as f32;
    let cb_b = dest[di + format_offsets[2]] as f32;
    let cs_r = (1.0 - dst_a) * r as f32 + dst_a * blend_channel(mode, cb_r, r as f32);
    let cs_g = (1.0 - dst_a) * g as f32 + dst_a * blend_channel(mode, cb_g, g as f32);
    let cs_b = (1.0 - dst_a) * b as f32 + dst_a * blend_channel(mode, cb_b, b as f32);
    dest[di + format_offsets[0]] = ((fa * src_a * cs_r + fb * dst_a * cb_r) / out_a).round() as u8;
    dest[di + 1] = ((fa * src_a * cs_g + fb * dst_a * cb_g) / out_a).round() as u8;
    dest[di + format_offsets[2]] = ((fa * src_a * cs_b + fb * dst_a * cb_b) / out_a).round() as u8;
    dest[di + 3] = (out_a * 255.0).round() as u8;
}

// Swapping red and blue converts in either direction between BGRA and RGBA.
fn copy_pixel_row(dest: &mut [u8], source: &[u8], format: PixelFormat) {
    if format == PixelFormat::Rgba8Unorm {
        dest.copy_from_slice(source);
        return;
    }
    for (target, pixel) in dest.chunks_exact_mut(4).zip(source.chunks_exact(4)) {
        target.copy_from_slice(&[pixel[2], pixel[1], pixel[0], pixel[3]]);
    }
}

/// Extracts source region pixels into an RGBA buffer.
// flight-lint: allow(conform-array) pixel ruling (agents/rust/ir-vocabulary.md): no clamped array in the IR; TS Uint8ClampedArray pixel buffers become Uint8Array, stores clamp explicitly
pub fn extract_bitmap_pixels(out: &mut [u8], source: &BitmapRegion) {
    return read_region_bitmap(source, |source_bitmap| {
        let (Some((region_x, x, columns)), Some((region_y, y, rows))) = (
            get_region_axis_span(source.x, source.width, source_bitmap.width),
            get_region_axis_span(source.y, source.height, source_bitmap.height),
        ) else {
            return;
        };
        let source_stride = source_bitmap.width as usize * 4;
        let out_stride = source.width as usize * 4;
        for row in 0..rows {
            let si = (y + row) * source_stride + x * 4;
            let di = (region_y + row) * out_stride + region_x * 4;
            copy_pixel_row(
                &mut out[di..di + columns * 4],
                &source_bitmap.data[si..si + columns * 4],
                source_bitmap.format,
            );
        }
    });
}

/// Extracts source region as packed 0xRRGGBBAA u32 values.
pub fn extract_bitmap_pixels32(out: &mut [u32], source: &BitmapRegion) {
    return read_region_bitmap(source, |source_bitmap| {
        let source_offsets = storage_offsets(source_bitmap.format);
        let (Some((region_x, x, columns)), Some((region_y, y, rows))) = (
            get_region_axis_span(source.x, source.width, source_bitmap.width),
            get_region_axis_span(source.y, source.height, source_bitmap.height),
        ) else {
            return;
        };
        let source_stride = source_bitmap.width as usize * 4;
        let out_stride = source.width as usize;
        for row in 0..rows {
            let si = (y + row) * source_stride + x * 4;
            let di = (region_y + row) * out_stride + region_x;
            let pixels = source_bitmap.data[si..si + columns * 4].chunks_exact(4);
            for (target, pixel) in out[di..di + columns].iter_mut().zip(pixels) {
                *target = u32::from_be_bytes([
                    pixel[source_offsets[0]],
                    pixel[1],
                    pixel[source_offsets[2]],
                    pixel[3],
                ]);
            }
        }
    });
}

fn porter_duff_factors(mode: BitmapCompositeMode, src_a: f32, dst_a: f32) -> (f32, f32) {
    match mode {
        BitmapCompositeMode::DestinationOver => (1.0 - dst_a, 1.0),
        BitmapCompositeMode::SourceIn => (dst_a, 0.0),
        BitmapCompositeMode::DestinationIn => (0.0, src_a),
        BitmapCompositeMode::SourceOut => (1.0 - dst_a, 0.0),
        BitmapCompositeMode::DestinationOut => (0.0, 1.0 - src_a),
        BitmapCompositeMode::SourceAtop => (dst_a, 1.0 - src_a),
        BitmapCompositeMode::DestinationAtop => (1.0 - dst_a, src_a),
        BitmapCompositeMode::Xor => (1.0 - dst_a, 1.0 - src_a),
        BitmapCompositeMode::Copy => (1.0, 0.0),
        BitmapCompositeMode::Clear => (0.0, 0.0),
        _ => (1.0, 1.0 - src_a),
    }
}

fn soft_light_channel(cb: f32, cs: f32) -> f32 {
    let b = cb / 255.0;
    let s = cs / 255.0;
    let d = if b <= 0.25 {
        ((16.0 * b - 12.0) * b + 4.0) * b
    } else {
        b.sqrt()
    };
    let out = if s <= 0.5 {
        b - (1.0 - 2.0 * s) * b * (1.0 - b)
    } else {
        b + (2.0 * s - 1.0) * (d - b)
    };
    out * 255.0
}

/// Writes pixels into dest, overwriting content.
// flight-lint: allow(conform-array) pixel ruling (agents/rust/ir-vocabulary.md): no clamped array in the IR; TS Uint8ClampedArray pixel buffers become Uint8Array, stores clamp explicitly
pub fn write_bitmap_pixels(dest: &mut BitmapRegion, pixels: &Uint8Array) {
    return write_region_bitmap(dest, |bitmap| {
        let (Some((region_x, x, columns)), Some((region_y, y, rows))) = (
            get_region_axis_span(dest.x, dest.width, bitmap.width),
            get_region_axis_span(dest.y, dest.height, bitmap.height),
        ) else {
            {
                invalidate_bitmap(bitmap);
                return;
            }
        };
        let stride = bitmap.width as usize * 4;
        let source_stride = dest.width as usize * 4;
        for row in 0..rows {
            let si = (region_y + row) * source_stride + region_x * 4;
            let di = (y + row) * stride + x * 4;
            copy_pixel_row(
                &mut bitmap.data[di..di + columns * 4],
                &pixels[si..si + columns * 4],
                bitmap.format,
            );
        }
        invalidate_bitmap(bitmap);
    });
}

/// Writes packed 0xRRGGBBAA pixels into dest.
pub fn write_bitmap_pixels32(dest: &mut BitmapRegion, pixels: &[u32]) {
    return write_region_bitmap(dest, |bitmap| {
        let (Some((region_x, x, columns)), Some((region_y, y, rows))) = (
            get_region_axis_span(dest.x, dest.width, bitmap.width),
            get_region_axis_span(dest.y, dest.height, bitmap.height),
        ) else {
            {
                invalidate_bitmap(bitmap);
                return;
            }
        };
        let stride = bitmap.width as usize * 4;
        let source_stride = dest.width as usize;
        for row in 0..rows {
            let si = (region_y + row) * source_stride + region_x;
            let di = (y + row) * stride + x * 4;
            let targets = bitmap.data[di..di + columns * 4].chunks_exact_mut(4);
            for (target, color) in targets.zip(&pixels[si..si + columns]) {
                target.copy_from_slice(&color.to_be_bytes());
                if bitmap.format == PixelFormat::Bgra8Unorm {
                    target.swap(0, 2);
                }
            }
        }
        invalidate_bitmap(bitmap);
    });
}

#[cfg(feature = "object-api")]
impl BitmapRegion {
    pub fn composite_pixels(&mut self, pixels: &Uint8Array, mode: BitmapCompositeMode) {
        return composite_bitmap_pixels(self, pixels, mode);
    }

    pub fn composite_region(&mut self, source: &BitmapRegion, mode: BitmapCompositeMode) {
        return composite_bitmap_region(self, source, mode);
    }

    pub fn write_pixels(&mut self, pixels: &Uint8Array) {
        return write_bitmap_pixels(self, pixels);
    }

    pub fn write_pixels32(&mut self, pixels: &[u32]) {
        return write_bitmap_pixels32(self, pixels);
    }
}
