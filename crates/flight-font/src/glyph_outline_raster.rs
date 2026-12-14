//! flight-compiler: target-native
// flight-lint: conform-skip(rasterizeGlyphOutlineSource, resolveGlyphOutlineScale) TS shares the coverage scan between its unhinted and hinted modules through module exports that contract.ts does not re-export; Rust keeps it pub(crate)

//! Crate-private: the portable coverage scan shared by the unhinted and hinted outline rasterizer
//! backends (TS `glyphOutlineRaster.ts`). Grid fitting reaches it only as `fit_grid`.

use flight_geometry::create_rectangle;
use flight_path::{PathWinding, create_path, flatten_path, get_path_bounds};

use crate::types::*;

/// Fits flattened contours (design units) to the pixel grid for one hinting level and shifts them
/// right by `offset_x` pixels, in place, returning their extent.
// flight-lint: allow(f64) grid fitting moves canonical f64 flattened Path contour points
pub(crate) type GlyphOutlineGridFit =
    fn(&mut [Vec<f64>], f64, GlyphHinting, f64) -> Option<(f64, f64, f64, f64)>;

// flight-lint: allow(f64) pixel-grid edges are taken from the canonical f64 Path bounds
fn checked_ceil_i32(value: f64) -> Option<i32> {
    let value = value.ceil();
    if !value.is_finite() || value < f64::from(i32::MIN) || value > f64::from(i32::MAX) {
        return None;
    }
    return Some(value as i32);
}

// flight-lint: allow(f64) pixel-grid edges are taken from the canonical f64 Path bounds
fn checked_floor_i32(value: f64) -> Option<i32> {
    let value = value.floor();
    if !value.is_finite() || value < f64::from(i32::MIN) || value > f64::from(i32::MAX) {
        return None;
    }
    return Some(value as i32);
}

// flight-lint: allow(f64) flattened contours inherit the canonical f64 Path coordinate precision
fn contains_flattened_glyph_outline_point(
    contours: &[Vec<f64>],
    winding: PathWinding,
    x: f64,
    y: f64,
) -> bool {
    let mut crossings = 0_i32;
    for contour in contours {
        let point_count = contour.len() / 2;
        if point_count < 2 {
            continue;
        }
        let mut from_x = contour[(point_count - 1) * 2];
        let mut from_y = contour[(point_count - 1) * 2 + 1];
        for point_index in 0..point_count {
            let to_x = contour[point_index * 2];
            let to_y = contour[point_index * 2 + 1];
            if (from_y <= y && to_y > y) || (to_y <= y && from_y > y) {
                let crossing_x = from_x + ((y - from_y) * (to_x - from_x)) / (to_y - from_y);
                if x < crossing_x {
                    crossings += if to_y > from_y { 1 } else { -1 };
                }
            }
            from_x = to_x;
            from_y = to_y;
        }
    }
    return match winding {
        PathWinding::EvenOdd => (crossings.abs() & 1) != 0,
        PathWinding::NonZero => crossings != 0,
    };
}

// flight-lint: allow(f64) the pinned coverage scan samples canonical f64 flattened Path contours without narrowing
pub(crate) fn rasterize_glyph_outline_source(
    source: &GlyphOutlineSource,
    code_point: u32,
    options: &GlyphRasterizeOptions,
    fit_grid: Option<GlyphOutlineGridFit>,
) -> Option<GlyphRasterizedBitmap> {
    let glyph_index = (source.get_glyph_outline_index_for_code_point)(code_point);
    if glyph_index < 0 {
        return None;
    }

    let metrics = (source.get_glyph_outline_metrics)();
    let scale = resolve_glyph_outline_scale(metrics.units_per_em, options.font_size)?;
    let mut path = create_path(Some(flight_path::PathWinding::NonZero));
    if !(source.get_glyph_outline)(&mut path, glyph_index) {
        return None;
    }
    let advance = (source.get_glyph_outline_advance)(glyph_index) * scale;
    if !advance.is_finite() {
        return None;
    }
    let antialiasing = options.antialiasing.unwrap_or(GlyphAntialiasing::Greyscale);
    let hinting = match fit_grid {
        Some(_) => options.hinting.unwrap_or(GlyphHinting::None),
        None => GlyphHinting::None,
    };
    let offset_x = f64::from(options.subpixel_offset_x.unwrap_or(0.0));
    if !(0.0..1.0).contains(&offset_x) {
        return None;
    }
    let advance = if hinting == GlyphHinting::Full {
        (advance + 0.5).floor()
    } else {
        advance
    };

    let mut bounds = create_rectangle(0.0, 0.0, 0.0, 0.0);
    if !get_path_bounds(&path, &mut bounds) || bounds.width == 0.0 || bounds.height == 0.0 {
        return Some(GlyphRasterizedBitmap {
            advance,
            bearing_x: 0,
            bearing_y: 0,
            height: 0,
            pixels: Vec::new().into_boxed_slice(),
            width: 0,
        });
    }

    // The f32 em scale widens once; the pixel grid is derived from the f64 Path bounds.
    let grid_scale = f64::from(scale);
    let mut contours = flatten_path(&path, Some(f64::from(0.25 / scale)));
    // An exact, unshifted raster keeps the Path bounds; a fitted or shifted one moves points by
    // under a pixel, so its grid comes from the moved points themselves.
    let (min_x, min_y, max_x, max_y) = if hinting == GlyphHinting::None && offset_x == 0.0 {
        (
            bounds.x,
            bounds.y,
            bounds.x + bounds.width,
            bounds.y + bounds.height,
        )
    } else {
        match fit_grid {
            Some(fit) if hinting != GlyphHinting::None => {
                fit(&mut contours, grid_scale, hinting, offset_x)?
            }
            _ => shift_glyph_outline_contours(&mut contours, grid_scale, offset_x)?,
        }
    };
    let left = checked_floor_i32(min_x * grid_scale)?.checked_sub(RASTER_GUARD)?;
    let top = checked_floor_i32(min_y * grid_scale)?.checked_sub(RASTER_GUARD)?;
    let right = checked_ceil_i32(max_x * grid_scale)?.checked_add(RASTER_GUARD)?;
    let bottom = checked_ceil_i32(max_y * grid_scale)?.checked_add(RASTER_GUARD)?;
    let width = right.checked_sub(left)?;
    let height = bottom.checked_sub(top)?;
    if width <= 0 || height <= 0 {
        return None;
    }
    let width = u32::try_from(width).ok()?;
    let height = u32::try_from(height).ok()?;
    let pixel_count = usize::try_from(width)
        .ok()?
        .checked_mul(usize::try_from(height).ok()?)?;
    let byte_count = pixel_count.checked_mul(4)?;

    let sample_axis = match antialiasing {
        GlyphAntialiasing::None => 1,
        GlyphAntialiasing::Greyscale => RASTER_SAMPLE_AXIS,
    };
    let sample_count = sample_axis * sample_axis;
    let mut pixels = vec![0_u8; byte_count];
    for pixel_y in 0..height {
        for pixel_x in 0..width {
            let mut covered = 0_u32;
            for sample_y in 0..sample_axis {
                let y = (f64::from(top)
                    + f64::from(pixel_y)
                    + (f64::from(sample_y) + 0.5) / f64::from(sample_axis))
                    / f64::from(scale);
                for sample_x in 0..sample_axis {
                    let x = (f64::from(left)
                        + f64::from(pixel_x)
                        + (f64::from(sample_x) + 0.5) / f64::from(sample_axis))
                        / f64::from(scale);
                    if contains_flattened_glyph_outline_point(&contours, path.winding, x, y) {
                        covered += 1;
                    }
                }
            }
            if covered == 0 {
                continue;
            }
            let offset = (usize::try_from(pixel_y).ok()? * usize::try_from(width).ok()?
                + usize::try_from(pixel_x).ok()?)
                * 4;
            pixels[offset] = 0xff;
            pixels[offset + 1] = 0xff;
            pixels[offset + 2] = 0xff;
            pixels[offset + 3] = ((covered * 0xff) as f32 / sample_count as f32).round() as u8;
        }
    }
    return Some(GlyphRasterizedBitmap {
        advance,
        bearing_x: left,
        bearing_y: top.checked_neg()?,
        height,
        pixels: pixels.into_boxed_slice(),
        width,
    });
}

pub(crate) fn resolve_glyph_outline_scale(units_per_em: f32, font_size: f32) -> Option<f32> {
    if !(units_per_em > 0.0)
        || !(font_size > 0.0)
        || !units_per_em.is_finite()
        || !font_size.is_finite()
    {
        return None;
    }
    return Some(font_size / units_per_em);
}

// Shifts flattened contours (design units) right by `offset_x` pixels and returns their extent.
// flight-lint: allow(f64) the shift moves canonical f64 flattened Path contour points
fn shift_glyph_outline_contours(
    contours: &mut [Vec<f64>],
    scale: f64,
    offset_x: f64,
) -> Option<(f64, f64, f64, f64)> {
    let mut extent: Option<(f64, f64, f64, f64)> = None;
    for contour in contours.iter_mut() {
        for point in contour.chunks_exact_mut(2) {
            point[0] = (point[0] * scale + offset_x) / scale;
            extent = Some(match extent {
                None => (point[0], point[1], point[0], point[1]),
                Some((min_x, min_y, max_x, max_y)) => (
                    min_x.min(point[0]),
                    min_y.min(point[1]),
                    max_x.max(point[0]),
                    max_y.max(point[1]),
                ),
            });
        }
    }
    return extent;
}

const RASTER_GUARD: i32 = 1;
const RASTER_SAMPLE_AXIS: u32 = 4;
