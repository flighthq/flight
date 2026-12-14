//! flight-compiler: target-native

use std::sync::Arc;

use flight_entity::allocate_entity;
use flight_geometry::create_rectangle;
use flight_path::Path;
use flight_path::{PathWinding, create_path, flatten_path, get_path_bounds};

use crate::types::*;

#[cfg(all(test, feature = "object-api"))]
mod sugar_tests {
    use super::*;

    #[test]
    fn glyphoutlinesource_new_matches_constructor_callback_metrics_and_entity_behavior() {
        let metrics = Arc::new(GlyphOutlineMetrics {
            ascent: 4.0,
            descent: 1.0,
            line_gap: 2.0,
            units_per_em: 8.0,
        });
        let retained = Arc::clone(&metrics);
        let outline: Arc<dyn Fn(&mut Path, i32) -> bool + Send + Sync> =
            Arc::new(|_, glyph| glyph == 2);
        let advance: Arc<dyn Fn(i32) -> f32 + Send + Sync> = Arc::new(|glyph| glyph as f32 * 2.0);
        let index: Arc<dyn Fn(u32) -> i32 + Send + Sync> = Arc::new(|point| point as i32 - 1);
        let read_metrics: Arc<dyn Fn() -> Arc<GlyphOutlineMetrics> + Send + Sync> =
            Arc::new(move || Arc::clone(&retained));
        let mut method = GlyphOutlineSource::new(
            Arc::clone(&outline),
            Arc::clone(&advance),
            Arc::clone(&index),
            Arc::clone(&read_metrics),
        );
        let mut free = create_glyph_outline_source(outline, advance, index, read_metrics);
        assert!(Arc::ptr_eq(
            &method.get_glyph_outline,
            &free.get_glyph_outline
        ));
        assert!(Arc::ptr_eq(
            &method.get_glyph_outline_advance,
            &free.get_glyph_outline_advance
        ));
        assert!(Arc::ptr_eq(
            &method.get_glyph_outline_index_for_code_point,
            &free.get_glyph_outline_index_for_code_point
        ));
        assert!(Arc::ptr_eq(
            &method.get_glyph_outline_metrics,
            &free.get_glyph_outline_metrics
        ));
        assert!(Arc::ptr_eq(&(method.get_glyph_outline_metrics)(), &metrics));
        assert!(Arc::ptr_eq(&(free.get_glyph_outline_metrics)(), &metrics));
        flight_entity::set_entity_uid(&mut method, "method".to_string());
        flight_entity::set_entity_uid(&mut free, "free".to_string());
        assert_eq!(flight_entity::get_entity_uid(&mut method), "method");
        assert_eq!(flight_entity::get_entity_uid(&mut free), "free");
    }

    #[test]
    fn glyphoutlinesource_allocate_glyph_rasterizer_backend_matches_the_free_function() {
        let source = Arc::new(create_glyph_outline_source(
            Arc::new(|_out, _glyph_index| false),
            Arc::new(|_glyph_index| 0.0),
            Arc::new(|_code_point| -1),
            {
                let metrics = Arc::new(GlyphOutlineMetrics {
                    ascent: 0.0,
                    descent: 0.0,
                    line_gap: 0.0,
                    units_per_em: 0.0,
                });
                Arc::new(move || Arc::clone(&metrics))
            },
        ));
        let method = source.allocate_glyph_rasterizer_backend();
        let free = allocate_glyph_rasterizer_backend_from_glyph_outline_source(source.clone());
        let method_provider = method
            .provider
            .clone()
            .downcast::<GlyphOutlineSource>()
            .unwrap();
        let free_provider = free
            .provider
            .clone()
            .downcast::<GlyphOutlineSource>()
            .unwrap();
        assert!(Arc::ptr_eq(&source, &method_provider));
        assert!(Arc::ptr_eq(&source, &free_provider));
    }
}

// flight-lint: allow(conform-extra) D12: construction of an entity-capable callback record
pub fn create_glyph_outline_source(
    get_glyph_outline: Arc<dyn Fn(&mut Path, i32) -> bool + Send + Sync>,
    get_glyph_outline_advance: Arc<dyn Fn(i32) -> f32 + Send + Sync>,
    get_glyph_outline_index_for_code_point: Arc<dyn Fn(u32) -> i32 + Send + Sync>,
    get_glyph_outline_metrics: Arc<dyn Fn() -> Arc<GlyphOutlineMetrics> + Send + Sync>,
) -> GlyphOutlineSource {
    let mut out: GlyphOutlineSource = allocate_entity();
    initialize_glyph_outline_source(
        &mut out,
        get_glyph_outline,
        get_glyph_outline_advance,
        get_glyph_outline_index_for_code_point,
        get_glyph_outline_metrics,
    );
    return out;
}

// flight-lint: allow(conform-extra) D12: construction of an entity-capable callback record
pub fn initialize_glyph_outline_source(
    out: &mut GlyphOutlineSource,
    get_glyph_outline: Arc<dyn Fn(&mut Path, i32) -> bool + Send + Sync>,
    get_glyph_outline_advance: Arc<dyn Fn(i32) -> f32 + Send + Sync>,
    get_glyph_outline_index_for_code_point: Arc<dyn Fn(u32) -> i32 + Send + Sync>,
    get_glyph_outline_metrics: Arc<dyn Fn() -> Arc<GlyphOutlineMetrics> + Send + Sync>,
) {
    out.get_glyph_outline = get_glyph_outline;
    out.get_glyph_outline_advance = get_glyph_outline_advance;
    out.get_glyph_outline_index_for_code_point = get_glyph_outline_index_for_code_point;
    out.get_glyph_outline_metrics = get_glyph_outline_metrics;
}

/// Replaces an existing capability with callbacks bound to one exact, shared outline source.
pub fn initialize_glyph_rasterizer_backend_from_glyph_outline_source(
    out: &mut HostGlyphRasterizerCapability,
    source: Arc<GlyphOutlineSource>,
) {
    *out = build_glyph_rasterizer_backend_from_glyph_outline_source(source);
}

/// Adapts one exact, shared outline source into the codepoint-keyed rasterizer consumed by an atlas.
pub fn allocate_glyph_rasterizer_backend_from_glyph_outline_source(
    source: Arc<GlyphOutlineSource>,
) -> HostGlyphRasterizerCapability {
    return build_glyph_rasterizer_backend_from_glyph_outline_source(source);
}

fn build_glyph_rasterizer_backend_from_glyph_outline_source(
    source: Arc<GlyphOutlineSource>,
) -> HostGlyphRasterizerCapability {
    let metrics_source = source.clone();
    let raster_source = source.clone();
    return HostGlyphRasterizerCapability {
        measure_metrics: Some(Arc::new(move |options| {
            let metrics = (metrics_source.get_glyph_outline_metrics)();
            let scale = resolve_glyph_outline_scale(metrics.units_per_em, options.font_size)?;
            return Some(GlyphMetrics {
                ascent: metrics.ascent * scale,
                descent: metrics.descent * scale,
                line_gap: metrics.line_gap * scale,
            });
        })),
        provider: source,
        rasterize: Arc::new(move |code_point, options| {
            return rasterize_glyph_outline_source(&raster_source, code_point, options);
        }),
    };
}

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

// The (pixel, snapped pixel) anchors of one axis: the coordinates of segments that run along the
// other axis, rounded to whole pixels. `axis` is 0 for x (vertical edges) and 1 for y (horizontal
// edges). Sorted and unique by pixel coordinate; empty when the axis is not fitted.
// flight-lint: allow(f64) anchors are canonical f64 flattened Path coordinates in pixels
fn collect_glyph_outline_grid_anchors(
    contours: &[Vec<f64>],
    scale: f64,
    axis: usize,
    enabled: bool,
) -> Vec<(f64, f64)> {
    let mut anchors: Vec<(f64, f64)> = Vec::new();
    if !enabled {
        return anchors;
    }
    let across = 1 - axis;
    for contour in contours {
        let point_count = contour.len() / 2;
        if point_count < 2 {
            continue;
        }
        let mut from = point_count - 1;
        for to in 0..point_count {
            let along = (contour[to * 2 + axis] - contour[from * 2 + axis]) * scale;
            let run = (contour[to * 2 + across] - contour[from * 2 + across]) * scale;
            if along.abs() <= GRID_EDGE_TOLERANCE && run.abs() >= GRID_EDGE_MIN_RUN {
                let value = contour[to * 2 + axis] * scale;
                // Half rounds up, as the TypeScript twin's Math.round does.
                anchors.push((value, (value + 0.5).floor()));
            }
            from = to;
        }
    }
    anchors.sort_by(|a, b| a.0.total_cmp(&b.0));
    anchors.dedup_by(|a, b| (a.0 - b.0).abs() <= GRID_EDGE_TOLERANCE);
    return anchors;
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

// Fits flattened contours (design units) to the pixel grid for `hinting`, shifts them right by
// `offset_x` pixels, and returns their extent. Edge coordinates snap to whole pixels; every other
// point is interpolated between the snapped edges around it, so curves keep their shape.
// flight-lint: allow(f64) grid fitting moves canonical f64 flattened Path contour points
fn fit_glyph_outline_contours(
    contours: &mut [Vec<f64>],
    scale: f64,
    hinting: GlyphHinting,
    offset_x: f64,
) -> Option<(f64, f64, f64, f64)> {
    let fit_rows = hinting != GlyphHinting::None;
    let fit_columns = hinting == GlyphHinting::Full;
    let rows = collect_glyph_outline_grid_anchors(contours, scale, 1, fit_rows);
    let columns = collect_glyph_outline_grid_anchors(contours, scale, 0, fit_columns);
    let mut extent: Option<(f64, f64, f64, f64)> = None;
    for contour in contours.iter_mut() {
        for point in contour.chunks_exact_mut(2) {
            let x = map_glyph_outline_grid_coordinate(&columns, point[0] * scale) + offset_x;
            let y = map_glyph_outline_grid_coordinate(&rows, point[1] * scale);
            point[0] = x / scale;
            point[1] = y / scale;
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

// Moves one pixel coordinate with the anchors around it: onto an anchor's snapped value, linearly
// between two anchors, or by the nearest anchor's shift beyond the outermost ones.
// flight-lint: allow(f64) the mapped coordinate is a canonical f64 flattened Path coordinate
fn map_glyph_outline_grid_coordinate(anchors: &[(f64, f64)], value: f64) -> f64 {
    let (Some(first), Some(last)) = (anchors.first(), anchors.last()) else {
        return value;
    };
    if value <= first.0 {
        return value + (first.1 - first.0);
    }
    if value >= last.0 {
        return value + (last.1 - last.0);
    }
    let upper = anchors.partition_point(|anchor| anchor.0 < value);
    let (low, high) = (anchors[upper - 1], anchors[upper]);
    if high.0 - low.0 <= GRID_EDGE_TOLERANCE {
        return low.1;
    }
    return low.1 + (value - low.0) * (high.1 - low.1) / (high.0 - low.0);
}

// flight-lint: allow(f64) the pinned coverage scan samples canonical f64 flattened Path contours without narrowing
fn rasterize_glyph_outline_source(
    source: &GlyphOutlineSource,
    code_point: u32,
    options: &GlyphRasterizeOptions,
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
    let hinting = options.hinting.unwrap_or(GlyphHinting::None);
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
        fit_glyph_outline_contours(&mut contours, grid_scale, hinting, offset_x)?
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

fn resolve_glyph_outline_scale(units_per_em: f32, font_size: f32) -> Option<f32> {
    if !(units_per_em > 0.0)
        || !(font_size > 0.0)
        || !units_per_em.is_finite()
        || !font_size.is_finite()
    {
        return None;
    }
    return Some(font_size / units_per_em);
}

// A segment within this many pixels of level is an edge the grid fitting snaps.
// flight-lint: allow(f64) compared against canonical f64 flattened Path coordinates
const GRID_EDGE_TOLERANCE: f64 = 0.02;
// An edge shorter than this many pixels is a curve's turning point, not a stem or alignment edge.
// flight-lint: allow(f64) compared against canonical f64 flattened Path coordinates
const GRID_EDGE_MIN_RUN: f64 = 0.25;
const RASTER_GUARD: i32 = 1;
const RASTER_SAMPLE_AXIS: u32 = 4;
const RASTER_SAMPLE_COUNT: u32 = RASTER_SAMPLE_AXIS * RASTER_SAMPLE_AXIS;

#[cfg(feature = "object-api")]
impl GlyphOutlineSource {
    pub fn new(
        get_glyph_outline: Arc<dyn Fn(&mut Path, i32) -> bool + Send + Sync>,
        get_glyph_outline_advance: Arc<dyn Fn(i32) -> f32 + Send + Sync>,
        get_glyph_outline_index_for_code_point: Arc<dyn Fn(u32) -> i32 + Send + Sync>,
        get_glyph_outline_metrics: Arc<dyn Fn() -> Arc<GlyphOutlineMetrics> + Send + Sync>,
    ) -> Self {
        return create_glyph_outline_source(
            get_glyph_outline,
            get_glyph_outline_advance,
            get_glyph_outline_index_for_code_point,
            get_glyph_outline_metrics,
        );
    }

    pub fn allocate_glyph_rasterizer_backend(self: &Arc<Self>) -> HostGlyphRasterizerCapability {
        return allocate_glyph_rasterizer_backend_from_glyph_outline_source(self.clone());
    }
}
