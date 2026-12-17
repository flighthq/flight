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

    fn test_lut() -> Vec<u8> {
        return (0..=255u8).rev().collect();
    }

    #[test]
    fn bitmapregion_apply_palette_map_matches_apply_bitmap_palette_map() {
        let mut a = test_region();
        let mut b = test_region();
        let ra = a.apply_palette_map(
            &test_region(),
            Some(&test_lut()[..]),
            Some(&test_lut()[..]),
            Some(&test_lut()[..]),
            Some(&test_lut()[..]),
        );
        let rb = apply_bitmap_palette_map(
            &mut b,
            &test_region(),
            Some(&test_lut()[..]),
            Some(&test_lut()[..]),
            Some(&test_lut()[..]),
            Some(&test_lut()[..]),
        );
        assert_eq!(format!("{:?}", ra), format!("{:?}", rb));
        assert_eq!(format!("{:?}", a), format!("{:?}", b));
    }
}

/// Remaps each color channel of `source` independently through a 256-entry
/// lookup table, writing into `dest`.
pub fn apply_bitmap_palette_map(
    dest: &mut BitmapRegion,
    source: &BitmapRegion,
    red_map: Option<&[u8]>,
    green_map: Option<&[u8]>,
    blue_map: Option<&[u8]>,
    alpha_map: Option<&[u8]>,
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
                let r = sd[si];
                let g = sd[si + 1];
                let b = sd[si + 2];
                let a = sd[si + 3];
                bitmap.data[di + dest_offsets[0]] = red_map.map_or(r, |m| m[r as usize]);
                bitmap.data[di + 1] = green_map.map_or(g, |m| m[g as usize]);
                bitmap.data[di + dest_offsets[2]] = blue_map.map_or(b, |m| m[b as usize]);
                bitmap.data[di + 3] = alpha_map.map_or(a, |m| m[a as usize]);
            }
        }
        invalidate_bitmap(bitmap);
    });
}

#[cfg(feature = "object-api")]
impl BitmapRegion {
    pub fn apply_palette_map(
        &mut self,
        source: &BitmapRegion,
        red_map: Option<&[u8]>,
        green_map: Option<&[u8]>,
        blue_map: Option<&[u8]>,
        alpha_map: Option<&[u8]>,
    ) {
        return apply_bitmap_palette_map(self, source, red_map, green_map, blue_map, alpha_map);
    }
}
