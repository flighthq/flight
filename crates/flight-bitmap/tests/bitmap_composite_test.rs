//! flight-compiler: target-native

use flight_bitmap::contract::*;

fn region(bmp: Bitmap) -> BitmapRegion {
    let w = bmp.width as i32;
    let h = bmp.height as i32;
    return BitmapRegion {
        bitmap: std::sync::Arc::new(std::sync::RwLock::new(bmp)),
        x: 0,
        y: 0,
        width: w,
        height: h,
    };
}

fn region_at(bmp: Bitmap, x: i32, y: i32, width: i32, height: i32) -> BitmapRegion {
    return BitmapRegion {
        bitmap: std::sync::Arc::new(std::sync::RwLock::new(bmp)),
        x,
        y,
        width,
        height,
    };
}

mod composite_bitmap_pixels {
    use super::*;

    #[test]
    fn alpha_composites_pixels_over_dest() {
        let dest = create_bitmap(1, 1, Some(0x0000ffff));
        let pixels: Vec<u8> = vec![0xff, 0, 0, 0xff];
        let mut dr = region(dest);
        composite_bitmap_pixels(&mut dr, &pixels, BitmapCompositeMode::Normal);
        assert_eq!(dr.bitmap.read().unwrap().data[0], 0xff);
        assert_eq!(dr.bitmap.read().unwrap().data[2], 0);
        assert_eq!(dr.bitmap.read().unwrap().data[3], 0xff);
    }

    #[test]
    fn blends_semi_transparent_source_over_destination() {
        let dest = create_bitmap(1, 1, Some(0x000000ff));
        let pixels: Vec<u8> = vec![0xff, 0xff, 0xff, 0x80];
        let mut dr = region(dest);
        composite_bitmap_pixels(&mut dr, &pixels, BitmapCompositeMode::Normal);
        assert!(dr.bitmap.read().unwrap().data[0] > 0);
        assert!(dr.bitmap.read().unwrap().data[0] < 0xff);
        assert_eq!(dr.bitmap.read().unwrap().data[3], 0xff);
    }

    #[test]
    fn silently_skips_pixels_outside_destination_bounds() {
        let dest = create_bitmap(1, 1, None);
        let pixels: Vec<u8> = vec![0xff, 0xff, 0xff, 0xff];
        let mut dr = region_at(dest, 5, 5, 1, 1);
        composite_bitmap_pixels(&mut dr, &pixels, BitmapCompositeMode::Normal);
        assert_eq!(dr.bitmap.read().unwrap().data[3], 0);
    }

    #[test]
    fn multiply_blend() {
        let dest = create_bitmap(1, 1, Some(0xff0000ff));
        let pixels: Vec<u8> = vec![128, 128, 128, 255];
        let mut dr = region(dest);
        composite_bitmap_pixels(&mut dr, &pixels, BitmapCompositeMode::Multiply);
        assert_eq!(dr.bitmap.read().unwrap().data[0], 128);
        assert_eq!(dr.bitmap.read().unwrap().data[1], 0);
    }

    #[test]
    fn add_blend_clamps() {
        let dest = create_bitmap(1, 1, Some(0x640000ff));
        let pixels: Vec<u8> = vec![200, 0, 0, 255];
        let mut dr = region(dest);
        composite_bitmap_pixels(&mut dr, &pixels, BitmapCompositeMode::Add);
        assert_eq!(dr.bitmap.read().unwrap().data[0], 255);
    }

    #[test]
    fn defaults_to_source_over_normal() {
        let dest = create_bitmap(1, 1, Some(0xff0000ff));
        let pixels: Vec<u8> = vec![0, 0, 255, 255];
        let mut dr = region(dest);
        composite_bitmap_pixels(&mut dr, &pixels, BitmapCompositeMode::Normal);
        assert_eq!(dr.bitmap.read().unwrap().data[0], 0);
        assert_eq!(dr.bitmap.read().unwrap().data[2], 255);
    }

    #[test]
    fn overlay_blend_mode_darkens_on_dark_backdrops() {
        let dest = create_bitmap(1, 1, Some(0x400000ff));
        let pixels: Vec<u8> = vec![200, 0, 0, 255];
        let mut dr = region(dest);
        composite_bitmap_pixels(&mut dr, &pixels, BitmapCompositeMode::Overlay);
        assert_eq!(dr.bitmap.read().unwrap().data[0], 100);
    }

    #[test]
    fn hardlight_blend_mode_is_overlay_with_operands_swapped() {
        let dest = create_bitmap(1, 1, Some(0xc80000ff));
        let pixels: Vec<u8> = vec![64, 0, 0, 255];
        let mut dr = region(dest);
        composite_bitmap_pixels(&mut dr, &pixels, BitmapCompositeMode::HardLight);
        assert_eq!(dr.bitmap.read().unwrap().data[0], 100);
    }

    #[test]
    fn invert_blend_mode_inverts_the_backdrop() {
        let dest = create_bitmap(1, 1, Some(0xc80000ff));
        let pixels: Vec<u8> = vec![0, 0, 0, 255];
        let mut dr = region(dest);
        composite_bitmap_pixels(&mut dr, &pixels, BitmapCompositeMode::Invert);
        assert_eq!(dr.bitmap.read().unwrap().data[0], 55);
    }

    #[test]
    fn destination_out_knocks_alpha_out_of_backdrop() {
        let dest = create_bitmap(1, 1, Some(0xff0000ff));
        let pixels: Vec<u8> = vec![0, 0, 0, 128];
        let mut dr = region(dest);
        composite_bitmap_pixels(&mut dr, &pixels, BitmapCompositeMode::DestinationOut);
        assert_eq!(dr.bitmap.read().unwrap().data[0], 255);
        assert_eq!(dr.bitmap.read().unwrap().data[3], 127);
    }

    #[test]
    fn destination_in_masks_backdrop_to_source_coverage() {
        let dest = create_bitmap(1, 1, Some(0xff0000ff));
        let pixels: Vec<u8> = vec![0, 0, 0, 128];
        let mut dr = region(dest);
        composite_bitmap_pixels(&mut dr, &pixels, BitmapCompositeMode::DestinationIn);
        assert_eq!(dr.bitmap.read().unwrap().data[0], 255);
        assert_eq!(dr.bitmap.read().unwrap().data[3], 128);
    }

    #[test]
    fn copy_overwrites_the_backdrop_with_the_source() {
        let dest = create_bitmap(1, 1, Some(0xff0000ff));
        let pixels: Vec<u8> = vec![0, 0, 255, 128];
        let mut dr = region(dest);
        composite_bitmap_pixels(&mut dr, &pixels, BitmapCompositeMode::Copy);
        assert_eq!(dr.bitmap.read().unwrap().data[2], 255);
        assert_eq!(dr.bitmap.read().unwrap().data[3], 128);
    }
}

mod composite_bitmap_region {
    use super::*;

    #[test]
    fn composites_source_over_dest() {
        let source = create_bitmap(1, 1, Some(0xff0000ff));
        let dest = create_bitmap(1, 1, Some(0x0000ffff));
        let mut dr = region(dest);
        composite_bitmap_region(&mut dr, &region(source), BitmapCompositeMode::Normal);
        assert_eq!(dr.bitmap.read().unwrap().data[0], 0xff);
        assert_eq!(dr.bitmap.read().unwrap().data[2], 0);
    }

    #[test]
    fn clips_to_the_smaller_of_source_and_dest_dimensions() {
        let source = create_bitmap(1, 1, Some(0xff0000ff));
        let dest = create_bitmap(3, 3, None);
        let mut dr = region_at(dest, 1, 1, 2, 2);
        composite_bitmap_region(&mut dr, &region(source), BitmapCompositeMode::Normal);
        assert_eq!(dr.bitmap.read().unwrap().data[(1 * 3 + 1) * 4], 0xff);
        assert_eq!(dr.bitmap.read().unwrap().data[(1 * 3 + 2) * 4], 0);
    }

    #[test]
    fn applies_the_blend_mode_to_the_source_region() {
        let source = create_bitmap(1, 1, Some(0x808080ff));
        let dest = create_bitmap(1, 1, Some(0xff0000ff));
        let mut dr = region(dest);
        composite_bitmap_region(&mut dr, &region(source), BitmapCompositeMode::Multiply);
        assert_eq!(dr.bitmap.read().unwrap().data[0], 128);
        assert_eq!(dr.bitmap.read().unwrap().data[1], 0);
    }
}

mod extract_bitmap_pixels {
    use super::*;

    #[test]
    fn copies_region_into_buffer() {
        let mut source = create_bitmap(2, 2, None);
        let i = (1 * 2 + 1) * 4;
        source.data[i] = 0xff;
        source.data[i + 3] = 0xff;
        let mut out = vec![0u8; 4];
        let sr = BitmapRegion {
            bitmap: std::sync::Arc::new(std::sync::RwLock::new(source)),
            x: 1,
            y: 1,
            width: 1,
            height: 1,
        };
        extract_bitmap_pixels(&mut out, &sr);
        assert_eq!(out[0], 0xff);
        assert_eq!(out[3], 0xff);
    }

    #[test]
    fn silently_skips_pixels_outside_source_bounds() {
        let source = create_bitmap(1, 1, Some(0xffffffff));
        let mut out = vec![0u8; 4 * 4];
        let sr = BitmapRegion {
            bitmap: std::sync::Arc::new(std::sync::RwLock::new(source)),
            x: -1,
            y: -1,
            width: 2,
            height: 2,
        };
        extract_bitmap_pixels(&mut out, &sr);
        let i = (1 * 2 + 1) * 4;
        assert_eq!(out[i], 0xff);
        assert_eq!(out[i + 3], 0xff);
        assert_eq!(out[0], 0);
    }

    #[test]
    fn full_bitmap_extraction() {
        let source = create_bitmap(2, 2, Some(0xaabbccff));
        let mut out = vec![0u8; 2 * 2 * 4];
        let sr = region(source);
        extract_bitmap_pixels(&mut out, &sr);
        assert_eq!(out[0], 0xaa);
        assert_eq!(out[3], 0xff);
    }

    #[test]
    fn maps_bitmap_pixels_into_the_region_when_clipped_on_every_edge() {
        let mut source = create_bitmap(3, 3, None);
        for y in 0..3 {
            for x in 0..3 {
                set_bitmap_pixel(&mut source, x, y, 0x10203000 | (y * 3 + x));
            }
        }
        let sr = region_at(source, -1, -1, 5, 5);
        let mut out = vec![0x77_u8; 100];
        extract_bitmap_pixels(&mut out, &sr);
        for ry in 0..5usize {
            for rx in 0..5usize {
                let pixel = &out[(ry * 5 + rx) * 4..(ry * 5 + rx) * 4 + 4];
                if (1..4).contains(&rx) && (1..4).contains(&ry) {
                    assert_eq!(pixel, &[0x10, 0x20, 0x30, ((ry - 1) * 3 + rx - 1) as u8]);
                } else {
                    assert_eq!(pixel, &[0x77; 4], "({rx},{ry})");
                }
            }
        }
    }
}

mod extract_bitmap_pixels32 {
    use super::*;

    #[test]
    fn packs_each_pixel_into_one_rgba_entry() {
        let mut source = create_bitmap(2, 2, None);
        let i = (1 * 2 + 1) * 4;
        source.data[i] = 0x11;
        source.data[i + 1] = 0x22;
        source.data[i + 2] = 0x33;
        source.data[i + 3] = 0x44;
        let mut out = vec![0u32; 1];
        let sr = BitmapRegion {
            bitmap: std::sync::Arc::new(std::sync::RwLock::new(source)),
            x: 1,
            y: 1,
            width: 1,
            height: 1,
        };
        extract_bitmap_pixels32(&mut out, &sr);
        assert_eq!(out[0], 0x11223344);
    }

    #[test]
    fn round_trips_with_write_bitmap_pixels32() {
        let mut source = create_bitmap(3, 2, None);
        for p in 0..6 {
            let i = p * 4;
            source.data[i] = (p * 10 + 1) as u8;
            source.data[i + 1] = (p * 10 + 2) as u8;
            source.data[i + 2] = (p * 10 + 3) as u8;
            source.data[i + 3] = (p * 10 + 4) as u8;
        }
        let mut packed = vec![0u32; 6];
        let sr = region(source);
        extract_bitmap_pixels32(&mut packed, &sr);
        let dest = create_bitmap(3, 2, None);
        let mut dr = region(dest);
        write_bitmap_pixels32(&mut dr, &packed);
        assert_eq!(
            dr.bitmap.read().unwrap().data,
            sr.bitmap.read().unwrap().data
        );
    }

    #[test]
    fn silently_skips_pixels_outside_source_bounds() {
        let source = create_bitmap(1, 1, Some(0xffffffff));
        let mut out = vec![0u32; 4];
        let sr = BitmapRegion {
            bitmap: std::sync::Arc::new(std::sync::RwLock::new(source)),
            x: -1,
            y: -1,
            width: 2,
            height: 2,
        };
        extract_bitmap_pixels32(&mut out, &sr);
        assert_eq!(out[1 * 2 + 1], 0xffffffff);
        assert_eq!(out[0], 0);
    }

    // The inverse mapping: bitmap (x, y) lands on region pixel (x+1, y+1); the region's border that
    // falls off the bitmap is left untouched.
    #[test]
    fn maps_bitmap_pixels_into_the_region_when_clipped_on_every_edge() {
        let mut source = create_bitmap(3, 3, None);
        for y in 0..3 {
            for x in 0..3 {
                set_bitmap_pixel(&mut source, x, y, 0x0a0b0c00 | (y * 3 + x));
            }
        }
        let sr = region_at(source, -1, -1, 5, 5);
        let mut out = vec![0xdeadbeef_u32; 25];
        extract_bitmap_pixels32(&mut out, &sr);
        for ry in 0..5u32 {
            for rx in 0..5u32 {
                let expected = if (1..4).contains(&rx) && (1..4).contains(&ry) {
                    0x0a0b0c00 | ((ry - 1) * 3 + rx - 1)
                } else {
                    0xdeadbeef
                };
                assert_eq!(out[(ry * 5 + rx) as usize], expected, "({rx},{ry})");
            }
        }
    }
}

mod write_bitmap_pixels {
    use super::*;

    #[test]
    fn writes_at_given_region() {
        let dest = create_bitmap(3, 3, None);
        let pixels: Vec<u8> = vec![0x33, 0x66, 0x99, 0xff];
        let mut dr = BitmapRegion {
            bitmap: std::sync::Arc::new(std::sync::RwLock::new(dest)),
            x: 1,
            y: 1,
            width: 1,
            height: 1,
        };
        write_bitmap_pixels(&mut dr, &pixels);
        let i = (1 * 3 + 1) * 4;
        assert_eq!(dr.bitmap.read().unwrap().data[i], 0x33);
        assert_eq!(dr.bitmap.read().unwrap().data[i + 3], 0xff);
    }

    #[test]
    fn overwrites_existing_content() {
        let dest = create_bitmap(1, 1, Some(0x0000ffff));
        let pixels: Vec<u8> = vec![0xff, 0, 0, 0xff];
        let mut dr = region(dest);
        write_bitmap_pixels(&mut dr, &pixels);
        assert_eq!(dr.bitmap.read().unwrap().data[2], 0);
        assert_eq!(dr.bitmap.read().unwrap().data[0], 0xff);
    }

    #[test]
    fn silently_clips_writes_outside_destination_bounds() {
        let dest = create_bitmap(1, 1, None);
        let pixels: Vec<u8> = vec![0xff, 0xff, 0xff, 0xff];
        let mut dr = region_at(dest, 5, 5, 1, 1);
        write_bitmap_pixels(&mut dr, &pixels);
        assert_eq!(dr.bitmap.read().unwrap().data[3], 0);
    }

    #[test]
    fn maps_region_pixels_onto_the_bitmap_when_clipped_on_every_edge() {
        let mut dr = region_at(create_bitmap(3, 3, None), -1, -1, 5, 5);
        let pixels: Vec<u8> = (0..100).map(|i| i as u8).collect();
        write_bitmap_pixels(&mut dr, &pixels);
        let bitmap = dr.bitmap.read().unwrap();
        for y in 0..3usize {
            for x in 0..3usize {
                let source = ((y + 1) * 5 + x + 1) * 4;
                let target = (y * 3 + x) * 4;
                assert_eq!(
                    &bitmap.data[target..target + 4],
                    &pixels[source..source + 4]
                );
            }
        }
    }
}

mod write_bitmap_pixels32 {
    use super::*;

    #[test]
    fn unpacks_each_rgba_entry_into_destination_region() {
        let dest = create_bitmap(3, 3, None);
        let mut dr = BitmapRegion {
            bitmap: std::sync::Arc::new(std::sync::RwLock::new(dest)),
            x: 1,
            y: 1,
            width: 1,
            height: 1,
        };
        write_bitmap_pixels32(&mut dr, &[0x336699ff]);
        let i = (1 * 3 + 1) * 4;
        assert_eq!(dr.bitmap.read().unwrap().data[i], 0x33);
        assert_eq!(dr.bitmap.read().unwrap().data[i + 1], 0x66);
        assert_eq!(dr.bitmap.read().unwrap().data[i + 2], 0x99);
        assert_eq!(dr.bitmap.read().unwrap().data[i + 3], 0xff);
    }

    #[test]
    fn overwrites_existing_content() {
        let dest = create_bitmap(1, 1, Some(0x0000ffff));
        let mut dr = region(dest);
        write_bitmap_pixels32(&mut dr, &[0xff0000ff]);
        assert_eq!(dr.bitmap.read().unwrap().data[0], 0xff);
        assert_eq!(dr.bitmap.read().unwrap().data[2], 0);
    }

    #[test]
    fn silently_clips_writes_outside_destination_bounds() {
        let dest = create_bitmap(1, 1, None);
        let mut dr = region_at(dest, 5, 5, 1, 1);
        write_bitmap_pixels32(&mut dr, &[0xffffffff]);
        assert_eq!(dr.bitmap.read().unwrap().data[3], 0);
    }

    // A 5x5 region at (-1,-1) over a 3x3 bitmap: region pixel (rx, ry) lands on bitmap (rx-1, ry-1),
    // and only the inner 3x3 of the region is written.
    #[test]
    fn maps_region_pixels_onto_the_bitmap_when_clipped_on_every_edge() {
        let mut dr = region_at(create_bitmap(3, 3, None), -1, -1, 5, 5);
        let pixels: Vec<u32> = (0..25).map(|i| 0x01020300 | i).collect();
        write_bitmap_pixels32(&mut dr, &pixels);
        let bitmap = dr.bitmap.read().unwrap();
        for y in 0..3 {
            for x in 0..3 {
                assert_eq!(
                    get_bitmap_pixel(&bitmap, x, y),
                    0x01020300 | ((y + 1) * 5 + x + 1)
                );
            }
        }
    }

    #[test]
    fn bumps_the_version_even_when_the_region_misses_the_bitmap() {
        let mut dr = region_at(create_bitmap(1, 1, None), 5, 5, 1, 1);
        let before = dr.bitmap.read().unwrap().version;
        write_bitmap_pixels32(&mut dr, &[0xffffffff]);
        assert_eq!(dr.bitmap.read().unwrap().version, before + 1);
    }
}

#[test]
fn bgra_region_io_keeps_rgba_order_and_respects_clipping() {
    let mut bmp = create_bitmap(2, 1, None);
    bmp.format = flight_texture::PixelFormat::Bgra8Unorm;
    let mut dest = region_at(bmp, 1, 0, 1, 1);
    write_bitmap_pixels(&mut dest, &vec![17, 34, 51, 68]);
    assert_eq!(
        &dest.bitmap.read().unwrap().data[..],
        &[0, 0, 0, 0, 51, 34, 17, 68]
    );
    let mut bytes = [0; 4];
    extract_bitmap_pixels(&mut bytes, &dest);
    assert_eq!(bytes, [17, 34, 51, 68]);
    write_bitmap_pixels32(&mut dest, &[0xabcdef01]);
    assert_eq!(
        &dest.bitmap.read().unwrap().data[..],
        &[0, 0, 0, 0, 239, 205, 171, 1]
    );
    let mut packed = [0];
    extract_bitmap_pixels32(&mut packed, &dest);
    assert_eq!(packed[0], 0xabcdef01);
}

#[test]
fn bgra_region_copies_between_formats_and_counts_logical_channels() {
    let mut src = region(create_bitmap(1, 1, Some(0x112233ff)));
    let mut dest = region(create_bitmap(1, 1, None));
    dest.bitmap.write().unwrap().format = flight_texture::PixelFormat::Bgra8Unorm;
    copy_bitmap_pixels(&mut dest, &src, false);
    assert_eq!(&dest.bitmap.read().unwrap().data[..], &[51, 34, 17, 255]);
    assert_eq!(get_bitmap_histogram(&dest).red[17], 1);
    src.bitmap.write().unwrap().data.fill(0);
    copy_bitmap_pixels(&mut src, &dest, false);
    assert_eq!(&src.bitmap.read().unwrap().data[..], &[17, 34, 51, 255]);
}

#[test]
fn bgra_region_in_place_channels_analysis_and_filters() {
    let mut target = region(create_bitmap(1, 1, None));
    target.bitmap.write().unwrap().format = flight_texture::PixelFormat::Bgra8Unorm;
    fill_bitmap_rectangle(&mut target, 0x112233ff);
    let rgba = create_bitmap(1, 1, Some(0x112233ff));
    {
        let bmp = target.bitmap.read().unwrap();
        assert!(compare_bitmap(&bmp, &rgba).is_none());
        assert_eq!(get_bitmap_mismatch(&bmp, &rgba, 0).max_channel_delta, 0);
        assert_eq!(get_bitmap_coverage(&bmp, 0x112233ff, 0), 0.0);
        assert_eq!(&create_bitmap_fingerprint(&bmp, 1).cells[..], &[17, 34, 51]);
    }
    let mut matrix = [0.0; 20];
    set_bitmap_color_matrix_identity(&mut matrix);
    let mut out = vec![0; 4];
    color_matrix_bitmap(&mut out, &target, &matrix);
    assert_eq!(out, [17, 34, 51, 255]);
    let src = target.clone();
    copy_bitmap_channel(&mut target, ImageChannel::Green, &src, ImageChannel::Red);
    let bmp = target.bitmap.read().unwrap();
    assert_eq!(&bmp.data[..], &[51, 17, 17, 255]);
    assert_eq!(bmp.version, 2);
}

#[test]
fn bgra_region_stores_generated_and_resampled_pixels_in_destination_order() {
    let mut rgba = region(create_bitmap(2, 1, None));
    let mut bgra = region(create_bitmap(2, 1, None));
    bgra.bitmap.write().unwrap().format = flight_texture::PixelFormat::Bgra8Unorm;
    fill_bitmap_noise(&mut rgba, 42, 0, 255, false);
    fill_bitmap_noise(&mut bgra, 42, 0, 255, false);
    assert!(compare_bitmap(&rgba.bitmap.read().unwrap(), &bgra.bitmap.read().unwrap()).is_none());
    fill_bitmap_rectangle(&mut rgba, 0x112233ff);
    let identity = [1., 0., 0., 1., 0., 0.];
    transform_bitmap(
        &mut bgra,
        &rgba,
        &identity,
        BitmapEdgeMode::Clamp,
        BitmapResizeMode::Bilinear,
    );
    assert_eq!(
        &bgra.bitmap.read().unwrap().data[..],
        &[51, 34, 17, 255, 51, 34, 17, 255]
    );
    rgba.bitmap.write().unwrap().data.fill(0);
    transform_bitmap(
        &mut rgba,
        &bgra,
        &identity,
        BitmapEdgeMode::Clamp,
        BitmapResizeMode::Nearest,
    );
    assert_eq!(
        &rgba.bitmap.read().unwrap().data[..],
        &[17, 34, 51, 255, 17, 34, 51, 255]
    );
}
