//! flight-compiler: target-native

use flight_bitmap::contract::*;
use flight_texture::{AlphaType, PixelFormat};

fn row(pixels: &[u32]) -> BitmapRegion {
    let mut bitmap = create_bitmap(pixels.len() as u32, 1, None);
    for (x, pixel) in pixels.iter().enumerate() {
        set_bitmap_pixel(&mut bitmap, x as u32, 0, *pixel);
    }
    create_bitmap_region(&share_bitmap(bitmap), 0, 0, pixels.len() as i32, 1)
}

fn pixels(region: &BitmapRegion) -> Vec<u32> {
    let bitmap = region.bitmap.read().unwrap();
    (0..bitmap.width)
        .map(|x| get_bitmap_pixel(&bitmap, x, 0))
        .collect()
}

mod copy_bitmap_region_with_alpha {
    use super::*;

    #[test]
    fn converts_clips_and_preserves_storage_order() {
        let source = row(&[0xff804080, 0xaabbcc00]);
        let mut out = row(&[0, 0, 0]);
        out.bitmap.write().unwrap().format = PixelFormat::Bgra8Unorm;
        out.x = 1;
        copy_bitmap_region_with_alpha(&mut out, &source, AlphaType::Premultiplied);
        assert_eq!(pixels(&out), [0, 0x80402080, 0]);
        let mut dest = row(&[0, 0]);
        copy_bitmap_region_with_alpha(&mut dest, &out, AlphaType::Straight);
        assert_eq!(pixels(&dest), [0xff804080, 0]);
        copy_bitmap_region_with_alpha(&mut dest, &source, AlphaType::Opaque);
        assert_eq!(pixels(&dest), [0xff8040ff, 0xaabbccff]);
    }

    #[test]
    fn snapshots_a_shifted_source() {
        let source = row(&[0xff000080, 0x00800080, 0]);
        let mut out = source.clone();
        out.x = 1;
        copy_bitmap_region_with_alpha(&mut out, &source, AlphaType::Premultiplied);
        assert_eq!(pixels(&out), [0xff000080, 0x80000080, 0x00400080]);
    }
}

mod composite_premultiplied_bitmap_region {
    use super::*;

    #[test]
    fn source_over_and_opaque_destination() {
        let source = row(&[0x80000080]);
        for (opaque, expected) in [(false, 0x800020a0), (true, 0x800020ff)] {
            let mut out = row(&[0x00004040]);
            composite_premultiplied_bitmap_region(&mut out, &source, opaque);
            assert_eq!(pixels(&out), [expected]);
        }
    }

    #[test]
    fn snapshots_both_sides_of_an_overlap() {
        let source = row(&[0x80000080, 0x00004040, 0]);
        let mut out = source.clone();
        out.x = 1;
        composite_premultiplied_bitmap_region(&mut out, &source, false);
        assert_eq!(pixels(&out), [0x80000080, 0x800020a0, 0x00004040]);
    }
}

mod combine_bitmap_alpha_mask {
    use super::*;

    #[test]
    fn multiplies_alpha_and_keeps_source_color() {
        let mut out = row(&[0, 0, 1]);
        combine_bitmap_alpha_mask(
            &mut out,
            &row(&[0x12345680, 0xabcdef00]),
            &row(&[0xffffff80, 0xffffffff]),
        );
        assert_eq!(pixels(&out), [0x12345640, 0xabcdef00, 1]);
    }

    #[test]
    fn clips_mask_and_source_in_common_coordinates_with_different_strides() {
        let mut out = row(&[1, 2, 3]);
        let source = row(&[0x11223380, 0xaabbcc80, 0x445566ff]);
        let mut mask = row(&[0x20, 0x80]);
        mask.x = -1;
        mask.width = 3;
        combine_bitmap_alpha_mask(&mut out, &source, &mask);
        assert_eq!(pixels(&out), [1, 0xaabbcc10, 0x44556680]);
    }

    #[test]
    fn snapshots_source_and_mask_when_either_or_both_alias() {
        for (source_alias, mask_alias) in [(true, false), (false, true), (true, true)] {
            let make = || row(&[0x11223380, 0x44556640, 0]);
            let mut out = make();
            let source = if source_alias { out.clone() } else { make() };
            let mask = if mask_alias { out.clone() } else { make() };
            out.x = 1;
            combine_bitmap_alpha_mask(&mut out, &source, &mask);
            assert_eq!(pixels(&out), [0x11223380, 0x11223340, 0x44556610]);
        }
    }
}
