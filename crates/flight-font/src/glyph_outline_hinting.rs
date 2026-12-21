//! flight-compiler: rust-only
//! TypeScript keeps hinting in glyphOutlineSource.ts.

use std::sync::Arc;

use crate::glyph_outline_source::build_glyph_rasterizer_backend_from_glyph_outline_source;
use crate::types::*;

/// Replaces an existing capability with the hinted backend bound to one exact, shared source.
pub fn initialize_hinted_glyph_rasterizer_backend_from_glyph_outline_source(
    out: &mut HostGlyphRasterizerCapability,
    source: Arc<GlyphOutlineSource>,
) {
    *out = allocate_hinted_glyph_rasterizer_backend_from_glyph_outline_source(source);
}

/// The outline rasterizer backend with grid fitting: `GlyphRasterizeOptions::hinting` `Light`
/// snaps horizontal edges to whole pixel rows and `Full` also snaps vertical edges and rounds the
/// advance. It is otherwise `allocate_glyph_rasterizer_backend_from_glyph_outline_source`.
pub fn allocate_hinted_glyph_rasterizer_backend_from_glyph_outline_source(
    source: Arc<GlyphOutlineSource>,
) -> HostGlyphRasterizerCapability {
    return build_glyph_rasterizer_backend_from_glyph_outline_source(
        source,
        Some(fit_glyph_outline_contours_to_grid),
    );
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

// Fits flattened contours (design units) to the pixel grid for `hinting`, shifts them right by
// `offset_x` pixels, and returns their extent. Edge coordinates snap to whole pixels; every other
// point is interpolated between the snapped edges around it, so curves keep their shape.
// flight-lint: allow(f64) grid fitting moves canonical f64 flattened Path contour points
fn fit_glyph_outline_contours_to_grid(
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

// A segment within this many pixels of level is an edge the grid fitting snaps.
// flight-lint: allow(f64) compared against canonical f64 flattened Path coordinates
const GRID_EDGE_TOLERANCE: f64 = 0.02;
// An edge shorter than this many pixels is a curve's turning point, not a stem or alignment edge.
// flight-lint: allow(f64) compared against canonical f64 flattened Path coordinates
const GRID_EDGE_MIN_RUN: f64 = 0.25;
