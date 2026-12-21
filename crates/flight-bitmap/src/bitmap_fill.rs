//! flight-compiler: target-native

use crate::bitmap::invalidate_bitmap;
use crate::bitmap_format::storage_offsets;
use crate::region_access::*;
use crate::types::*;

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
    fn bitmap_flood_fill_matches_flood_fill_bitmap() {
        let mut a = test_bitmap();
        let mut b = test_bitmap();
        let ra = a.flood_fill(1, 1, 0xff0000ff);
        let rb = flood_fill_bitmap(&mut b, 1, 1, 0xff0000ff);
        assert_eq!(format!("{:?}", ra), format!("{:?}", rb));
        assert_eq!(format!("{:?}", a), format!("{:?}", b));
    }

    #[test]
    fn bitmapregion_fill_rectangle_matches_fill_bitmap_rectangle() {
        let mut a = test_region();
        let mut b = test_region();
        let ra = a.fill_rectangle(0xff0000ff);
        let rb = fill_bitmap_rectangle(&mut b, 0xff0000ff);
        assert_eq!(format!("{:?}", ra), format!("{:?}", rb));
        assert_eq!(format!("{:?}", a), format!("{:?}", b));
    }
}

/// Fills the rectangular dest region with `color`, a packed `0xRRGGBBAA` color (build one with
/// `pack_color` or `pack_opaque_color` from `flight_color`).
pub fn fill_bitmap_rectangle(dest: &mut BitmapRegion, color: u32) {
    return write_region_bitmap(dest, |bitmap| {
        let mut rgba = color.to_be_bytes();
        if bitmap.format == PixelFormat::Bgra8Unorm {
            rgba.swap(0, 2);
        }
        let (Some((_, x, columns)), Some((_, y, rows))) = (
            get_region_axis_span(dest.x, dest.width, bitmap.width),
            get_region_axis_span(dest.y, dest.height, bitmap.height),
        ) else {
            invalidate_bitmap(bitmap);
            return;
        };
        let stride = bitmap.width as usize * 4;
        for row in y..y + rows {
            let start = row * stride + x * 4;
            for pixel in bitmap.data[start..start + columns * 4].chunks_exact_mut(4) {
                pixel.copy_from_slice(&rgba);
            }
        }
        invalidate_bitmap(bitmap);
    });
}

/// Flood-fills a connected region of out starting at (x, y) with `color`, a packed `0xRRGGBBAA`
/// color (build one with `pack_color` or `pack_opaque_color` from `flight_color`).
pub fn flood_fill_bitmap(out: &mut Bitmap, x: i32, y: i32, color: u32) {
    let out_offsets = storage_offsets(out.format);
    if x < 0 || x >= out.width as i32 || y < 0 || y >= out.height as i32 {
        return;
    }

    let fill_r = ((color >> 24) & 0xff) as u8;
    let fill_g = ((color >> 16) & 0xff) as u8;
    let fill_b = ((color >> 8) & 0xff) as u8;
    let fill_a = (color & 0xff) as u8;

    let w = out.width as usize;
    let target_i = (y as usize * w + x as usize) * 4;
    let target_r = out.data[target_i + out_offsets[0]];
    let target_g = out.data[target_i + 1];
    let target_b = out.data[target_i + out_offsets[2]];
    let target_a = out.data[target_i + 3];

    if target_r == fill_r && target_g == fill_g && target_b == fill_b && target_a == fill_a {
        return;
    }

    let needed = out.width as usize * out.height as usize;
    let mut visited = vec![0u8; needed];

    let mut stack = vec![x as usize + y as usize * w];

    while let Some(idx) = stack.pop() {
        if visited[idx] != 0 {
            continue;
        }
        visited[idx] = 1;

        let i = idx * 4;
        if out.data[i + out_offsets[0]] != target_r
            || out.data[i + 1] != target_g
            || out.data[i + out_offsets[2]] != target_b
            || out.data[i + 3] != target_a
        {
            continue;
        }

        out.data[i + out_offsets[0]] = fill_r;
        out.data[i + 1] = fill_g;
        out.data[i + out_offsets[2]] = fill_b;
        out.data[i + 3] = fill_a;

        let px = idx % w;
        let py = idx / w;
        if px > 0 {
            stack.push(idx - 1);
        }
        if px < w - 1 {
            stack.push(idx + 1);
        }
        if py > 0 {
            stack.push(idx - w);
        }
        if py < out.height as usize - 1 {
            stack.push(idx + w);
        }
    }
    invalidate_bitmap(out);
}

#[cfg(feature = "object-api")]
impl Bitmap {
    /// See [`flood_fill_bitmap`]; `color` is a packed `0xRRGGBBAA` color.
    pub fn flood_fill(&mut self, x: i32, y: i32, color: u32) {
        return flood_fill_bitmap(self, x, y, color);
    }
}

#[cfg(feature = "object-api")]
impl BitmapRegion {
    /// See [`fill_bitmap_rectangle`]; `color` is a packed `0xRRGGBBAA` color.
    pub fn fill_rectangle(&mut self, color: u32) {
        return fill_bitmap_rectangle(self, color);
    }
}
