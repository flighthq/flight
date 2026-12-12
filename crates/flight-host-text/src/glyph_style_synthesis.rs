//! Synthetic bold and oblique for a glyph drawn from a face that lacks the requested style, the way a
//! browser synthesizes a style a family does not carry. Both work on the rasterized straight-alpha
//! RGBA bitmap, so every glyph source gets them.

use flight_font::GlyphRasterizedBitmap;

/// Emboldens and/or slants `bitmap`, rasterized from a regular face at `font_size`. Bold spreads each
/// row right by a stroke of `font_size / 24` pixels (at least one) and widens the advance by the same;
/// oblique shears each row right in proportion to its height above the baseline.
pub(crate) fn synthesize_glyph_style(
    bitmap: GlyphRasterizedBitmap,
    bold: bool,
    oblique: bool,
    font_size: f32,
) -> GlyphRasterizedBitmap {
    let mut bitmap = bitmap;
    if bold {
        bitmap = embolden_glyph_bitmap(bitmap, font_size);
    }
    if oblique {
        bitmap = shear_glyph_bitmap(bitmap);
    }
    return bitmap;
}

/// The pixels a synthetic bold adds to each glyph's width and advance at `font_size`.
pub(crate) fn get_synthetic_bold_stroke(font_size: f32) -> f32 {
    return (font_size / 24.0).round().max(1.0);
}

fn embolden_glyph_bitmap(bitmap: GlyphRasterizedBitmap, font_size: f32) -> GlyphRasterizedBitmap {
    let stroke = get_synthetic_bold_stroke(font_size) as u32;
    let width = bitmap.width as usize;
    let height = bitmap.height as usize;
    let out_width = width + stroke as usize;
    let mut pixels = vec![0_u8; out_width * height * 4];
    for row in 0..height {
        for x in 0..out_width {
            let target = (row * out_width + x) * 4;
            for offset in 0..=stroke as usize {
                if x < offset || x - offset >= width {
                    continue;
                }
                let source = (row * width + x - offset) * 4;
                for channel in 0..4 {
                    pixels[target + channel] =
                        pixels[target + channel].max(bitmap.pixels[source + channel]);
                }
            }
        }
    }
    return GlyphRasterizedBitmap {
        advance: bitmap.advance + stroke as f32,
        bearing_x: bitmap.bearing_x,
        bearing_y: bitmap.bearing_y,
        height: bitmap.height,
        pixels: pixels.into_boxed_slice(),
        width: out_width as u32,
    };
}

fn shear_glyph_bitmap(bitmap: GlyphRasterizedBitmap) -> GlyphRasterizedBitmap {
    let width = bitmap.width as usize;
    let height = bitmap.height as usize;
    if height == 0 || width == 0 {
        return bitmap;
    }
    // Row r's center sits bearing_y - r - 0.5 pixels above the baseline; the baseline does not move.
    let shift = |row: usize| -> i32 {
        (OBLIQUE_SHEAR * (bitmap.bearing_y as f32 - row as f32 - 0.5)).round() as i32
    };
    let min_shift = (0..height).map(shift).min().unwrap_or(0);
    let max_shift = (0..height).map(shift).max().unwrap_or(0);
    let out_width = width + (max_shift - min_shift) as usize;
    let mut pixels = vec![0_u8; out_width * height * 4];
    for row in 0..height {
        let start = (shift(row) - min_shift) as usize;
        let source = row * width * 4;
        let target = (row * out_width + start) * 4;
        pixels[target..target + width * 4]
            .copy_from_slice(&bitmap.pixels[source..source + width * 4]);
    }
    return GlyphRasterizedBitmap {
        advance: bitmap.advance,
        bearing_x: bitmap.bearing_x + min_shift,
        bearing_y: bitmap.bearing_y,
        height: bitmap.height,
        pixels: pixels.into_boxed_slice(),
        width: out_width as u32,
    };
}

#[cfg(test)]
mod tests {
    use super::*;

    // A 2x4 opaque column whose top row is 3 pixels above the baseline.
    fn column() -> GlyphRasterizedBitmap {
        return GlyphRasterizedBitmap {
            advance: 4.0,
            bearing_x: 1,
            bearing_y: 3,
            height: 4,
            pixels: vec![255_u8; 2 * 4 * 4].into_boxed_slice(),
            width: 2,
        };
    }

    fn alpha(bitmap: &GlyphRasterizedBitmap, x: usize, row: usize) -> u8 {
        return bitmap.pixels[(row * bitmap.width as usize + x) * 4 + 3];
    }

    #[test]
    fn bold_spreads_each_row_and_widens_the_advance_by_the_stroke() {
        let bold = synthesize_glyph_style(column(), true, false, 48.0);
        assert_eq!((bold.width, bold.advance, bold.bearing_x), (4, 6.0, 1));
        assert!((0..4).all(|x| alpha(&bold, x, 0) == 255));
    }

    #[test]
    fn oblique_leans_rows_right_in_proportion_to_their_height_above_the_baseline() {
        let oblique = synthesize_glyph_style(column(), false, true, 48.0);
        // Rows sit 2.5, 1.5, 0.5 and -0.5 pixels above the baseline: shifts 1, 0, 0 and 0.
        assert_eq!(
            (oblique.width, oblique.bearing_x, oblique.advance),
            (3, 1, 4.0)
        );
        assert_eq!((alpha(&oblique, 0, 0), alpha(&oblique, 2, 0)), (0, 255));
        assert_eq!((alpha(&oblique, 0, 3), alpha(&oblique, 2, 3)), (255, 0));
    }

    #[test]
    fn leaves_the_glyph_unchanged_when_no_style_is_synthesized() {
        assert_eq!(
            synthesize_glyph_style(column(), false, false, 48.0),
            column()
        );
    }
}

/// The horizontal shear of a synthetic oblique: about 11 degrees, the slant browsers synthesize.
const OBLIQUE_SHEAR: f32 = 0.2;
