//! flight-compiler: target-native

//! Nine-slice paint mapping (TS `scale9ShapePaint.ts`): a nine-sliced shape looks as if drawn at its
//! natural size, cut into nine regions by the grid and each region scaled on its own, paint
//! included. Geometry under a gradient or texture fill is split at the grid and each piece carries
//! its region's paint transform. Opt in with `register_scale9_shape_paint_commands`; without it the
//! mapper reaches none of this module.

// flight-lint: allow-file(f64) D1: shape command coordinates and paint matrices are the TS Number lane the command stream carries

use std::sync::Arc;

use flight_geometry::{Matrix, create_matrix, matrix_identity, multiply_matrix};
use flight_path::{
    Path, PathCommand, StrokeCap, StrokeJoin, StrokeStyle, append_path_line_to,
    append_path_move_to, create_path, flatten_path,
};

use crate::compact_stroke_path::compact_stroke_path;
use crate::scale9_shape_commands::{
    get_scale9_shape_paint_commands, has_scale9_shape_paint_split, set_scale9_shape_paint_command,
    set_scale9_shape_paint_split,
};
use crate::shape_command_geometry::{ShapeGeometryEnd, write_shape_geometry_command_end};
use crate::shape_fill::{append_shape_geometry_command, get_path_command_operand_count};
use crate::types::*;

struct Scale9PaintRegion {
    bounds: [f64; 4],
    transform: Matrix,
}

// One subpath of a geometry run, opening with a move, and the bounds `[left, top, right, bottom]` of
// every operand it carries.
struct Scale9Subpath {
    verbs: Vec<u8>,
    data: Vec<f64>,
    bounds: [f64; 4],
}

// Where geometry lies against a region (`bounds_placement`).
#[derive(Clone, Copy, PartialEq, Eq)]
enum Placement {
    Outside,
    Inside,
    Crossing,
}

// Each region's share of a geometry run: the subpaths kept whole there and the clipped pieces.
struct Scale9RegionPieces<'a> {
    whole: Vec<Vec<&'a Scale9Subpath>>,
    cut: Vec<Vec<(Vec<f64>, bool)>>,
}

fn create_scale9_paint_regions(
    mapper: &ShapeScale9Mapper,
    grid: &ShapeScale9Grid,
) -> Vec<Scale9PaintRegion> {
    let columns = axis_spans(grid.x, grid.width, &mapper.map_x);
    let rows = axis_spans(grid.y, grid.height, &mapper.map_y);
    let mut regions = Vec::with_capacity(9);
    for &(top, bottom, scale_y, offset_y) in &rows {
        for &(left, right, scale_x, offset_x) in &columns {
            regions.push(Scale9PaintRegion {
                bounds: [left, top, right, bottom],
                transform: create_matrix(scale_x, 0.0, 0.0, scale_y, offset_x, offset_y),
            });
        }
    }
    return regions;
}

// The x or y spans of the three regions on one axis, with the region's linear map `(scale, offset)`.
fn axis_spans(start: f64, span: f64, map: &Scale9Mapper) -> Vec<(f64, f64, f64, f64)> {
    let end = start + span;
    let linear = |p0: f64, p1: f64| -> (f64, f64) {
        let (m0, m1) = ((map)(p0), (map)(p1));
        let scale = (m1 - m0) / (p1 - p0);
        return (scale, m0 - scale * p0);
    };
    let mut spans = Vec::with_capacity(3);
    let (scale, offset) = linear(start - 1.0, start);
    spans.push((f64::NEG_INFINITY, start, scale, offset));
    if span > 0.0 {
        let (scale, offset) = linear(start, end);
        spans.push((start, end, scale, offset));
    }
    let (scale, offset) = linear(end, end + 1.0);
    spans.push((end, f64::INFINITY, scale, offset));
    return spans;
}

// Where the box `[left, top, right, bottom]` lies against the region: Outside when no point of it can
// reach the region, Inside when every point does, Crossing otherwise. Touching counts as reaching, so
// geometry on a cut is clipped as any other.
fn bounds_placement(bounds: &[f64; 4], region: &Scale9PaintRegion) -> Placement {
    let [left, top, right, bottom] = *bounds;
    let [region_left, region_top, region_right, region_bottom] = region.bounds;
    if right < region_left || left > region_right || bottom < region_top || top > region_bottom {
        return Placement::Outside;
    }
    if left >= region_left && right <= region_right && top >= region_top && bottom <= region_bottom
    {
        return Placement::Inside;
    }
    return Placement::Crossing;
}

// Clips each closed contour to the region with Sutherland-Hodgman. A contour whose bounds miss the
// region is skipped, one whose bounds lie inside it is kept whole, and an edge the bounds already lie
// within costs no pass, so only the cuts a contour crosses are clipped.
fn clip_contours(contours: &[Vec<f64>], region: &Scale9PaintRegion) -> Vec<Vec<f64>> {
    let [left, top, right, bottom] = region.bounds;
    let mut pieces = Vec::new();
    for contour in contours {
        let bounds = contour_bounds(contour);
        if bounds_placement(&bounds, region) == Placement::Outside || contour.len() < 6 {
            continue;
        }
        let mut points = contour.clone();
        if bounds[0] < left {
            points = clip_edge(&points, 0, left, 1.0);
        }
        if bounds[2] > right {
            points = clip_edge(&points, 0, right, -1.0);
        }
        if bounds[1] < top {
            points = clip_edge(&points, 1, top, 1.0);
        }
        if bounds[3] > bottom {
            points = clip_edge(&points, 1, bottom, -1.0);
        }
        if points.len() >= 6 {
            pieces.push(points);
        }
    }
    return pieces;
}

// One Sutherland-Hodgman pass of flat points against the half-plane `side * (p[axis] - bound) >= 0`.
// Clipping a closed contour to a convex region keeps the winding number of every point inside it,
// so either fill rule still holds.
fn clip_edge(points: &[f64], axis: usize, bound: f64, side: f64) -> Vec<f64> {
    let mut out = Vec::with_capacity(points.len() + 8);
    let count = points.len() / 2;
    if count == 0 {
        return out;
    }
    let (mut px, mut py) = (points[count * 2 - 2], points[count * 2 - 1]);
    let mut previous_inside = side * ((if axis == 0 { px } else { py }) - bound) >= 0.0;
    for pair in points.chunks_exact(2) {
        let (x, y) = (pair[0], pair[1]);
        let inside = side * ((if axis == 0 { x } else { y }) - bound) >= 0.0;
        if inside != previous_inside {
            if axis == 0 {
                out.extend([bound, py + (y - py) * ((bound - px) / (x - px))]);
            } else {
                out.extend([px + (x - px) * ((bound - py) / (y - py)), bound]);
            }
        }
        if inside {
            out.extend([x, y]);
        }
        (px, py, previous_inside) = (x, y, inside);
    }
    return out;
}

// Cuts one flattened contour to a region as open polylines. A closed contour no cut touches stays
// closed (the bool), and a closed contour's pieces on either side of its start are joined, so no
// cut lands on an authored corner.
fn clip_polylines(contour: &[f64], region: &Scale9PaintRegion) -> Vec<(Vec<f64>, bool)> {
    let count = contour.len() / 2;
    let closed = count > 2
        && contour[0] == contour[contour.len() - 2]
        && contour[1] == contour[contour.len() - 1];
    if count < 2 {
        return Vec::new();
    }
    match bounds_placement(&contour_bounds(contour), region) {
        Placement::Outside => return Vec::new(),
        Placement::Inside => return vec![(contour.to_vec(), closed)],
        Placement::Crossing => {}
    }
    let mut pieces: Vec<Vec<f64>> = Vec::new();
    let mut open = false;
    let mut whole = true;
    let mut starts_at_origin = false;
    for k in 0..count.saturating_sub(1) {
        let segment = clip_segment(
            (contour[k * 2], contour[k * 2 + 1]),
            (contour[k * 2 + 2], contour[k * 2 + 3]),
            region,
        );
        let Some((t0, t1, start, end)) = segment else {
            whole = false;
            open = false;
            continue;
        };
        if t0 > 0.0 || t1 < 1.0 {
            whole = false;
        }
        if !open || t0 > 0.0 {
            pieces.push(vec![start.0, start.1]);
            if k == 0 && t0 == 0.0 {
                starts_at_origin = true;
            }
        }
        pieces.last_mut().unwrap().extend([end.0, end.1]);
        open = t1 >= 1.0;
    }
    if closed && whole && pieces.len() == 1 {
        return vec![(pieces.remove(0), true)];
    }
    if closed && starts_at_origin && open && pieces.len() > 1 {
        let first = pieces.remove(0);
        pieces.last_mut().unwrap().extend_from_slice(&first[2..]);
    }
    return pieces.into_iter().map(|piece| (piece, false)).collect();
}

// Liang-Barsky: the part of a segment inside the region as (t0, t1, start, end), or `None`.
fn clip_segment(
    a: (f64, f64),
    b: (f64, f64),
    region: &Scale9PaintRegion,
) -> Option<(f64, f64, (f64, f64), (f64, f64))> {
    let [left, top, right, bottom] = region.bounds;
    let (dx, dy) = (b.0 - a.0, b.1 - a.1);
    let (mut t0, mut t1) = (0.0f64, 1.0f64);
    for (p, q) in [
        (-dx, a.0 - left),
        (dx, right - a.0),
        (-dy, a.1 - top),
        (dy, bottom - a.1),
    ] {
        if p == 0.0 {
            if q < 0.0 {
                return None;
            }
        } else if p < 0.0 {
            t0 = t0.max(q / p);
        } else {
            t1 = t1.min(q / p);
        }
    }
    if t0 > t1 || (t0 == t1 && (dx != 0.0 || dy != 0.0)) {
        return None;
    }
    return Some((
        t0,
        t1,
        (a.0 + dx * t0, a.1 + dy * t0),
        (a.0 + dx * t1, a.1 + dy * t1),
    ));
}

fn command(key: &str, arguments: Vec<ShapeCommandToken>) -> Vec<ShapeCommandToken> {
    let mut tokens = vec![
        ShapeCommandToken::String(key.to_string()),
        ShapeCommandToken::Number(arguments.len() as f64),
    ];
    tokens.extend(arguments);
    return tokens;
}

fn command_end(commands: &[ShapeCommandToken], index: usize) -> usize {
    let count = commands
        .get(index + 1)
        .and_then(|token| token.as_number())
        .unwrap_or(0.0) as usize;
    return (index + 2 + count).min(commands.len());
}

fn command_starts(commands: &[ShapeCommandToken], start: usize, end: usize) -> Vec<usize> {
    let mut starts = Vec::new();
    let mut at = start;
    while at < end {
        starts.push(at);
        at = command_end(commands, at);
    }
    return starts;
}

fn compose_paint_matrix(out: &mut [ShapeCommandToken], index: usize, region: &Matrix) {
    let Some(token) = out.get_mut(index) else {
        return;
    };
    let paint = match token {
        ShapeCommandToken::Matrix(matrix) => matrix.clone(),
        _ => matrix_identity(),
    };
    let mut composed = matrix_identity();
    multiply_matrix(&mut composed, region, &paint);
    *token = ShapeCommandToken::Matrix(composed);
}

// The bounds `[left, top, right, bottom]` of a flattened contour.
fn contour_bounds(contour: &[f64]) -> [f64; 4] {
    let mut bounds = [
        f64::INFINITY,
        f64::INFINITY,
        f64::NEG_INFINITY,
        f64::NEG_INFINITY,
    ];
    for pair in contour.chunks_exact(2) {
        extend_bounds(&mut bounds, pair[0], pair[1]);
    }
    return bounds;
}

// Draws a region's whole subpaths and clipped pieces as one path, so the fill rule holds across them.
fn draw_path_command(
    whole: &[&Scale9Subpath],
    pieces: &[(Vec<f64>, bool)],
    winding: &str,
) -> Vec<ShapeCommandToken> {
    let (mut verbs, mut data) = subpath_operands(whole);
    for (piece, _) in pieces {
        for (point, pair) in piece.chunks_exact(2).enumerate() {
            verbs.push(if point == 0 { 1.0 } else { 2.0 });
            data.extend_from_slice(pair);
        }
    }
    return command(
        "drawPath",
        vec![
            ShapeCommandToken::Numbers(ShapeCommandNumbers { values: verbs }),
            ShapeCommandToken::Numbers(ShapeCommandNumbers { values: data }),
            ShapeCommandToken::String(winding.to_string()),
        ],
    );
}

/// Why paint in `commands` would be left unmapped by `map_scale9_shape_commands` under `mapper`
/// and the registrations on `state` (TS `explainScale9ShapePaint`). Solid fills and strokes never
/// need mapping and are not reported. Geometry the split cannot cut under mapped paint is drawn
/// whole under the authored paint and reported by command key; triangles under a texture fill that
/// carry texture coordinates take their paint from them and are not.
// flight-lint: allow(conform-params) D5: the caller-owned registry is an explicit parameter
pub fn explain_scale9_shape_paint(
    commands: &[ShapeCommandToken],
    mapper: &ShapeScale9Mapper,
    state: &ShapeBoundsStateRef,
) -> Scale9ShapePaintExplanation {
    let guard = state.read().unwrap();
    let mut explanation = Scale9ShapePaintExplanation::default();
    let regions = match (mapper.grid, guard.scale9_paint_split.is_some()) {
        (Some(grid), true) => Some(create_scale9_paint_regions(mapper, &grid)),
        _ => None,
    };
    let handlers = &guard.scale9_paint_commands;
    let is_registered = |key: &str| handlers.iter().any(|(entry, _)| entry == key);
    let mut has_paint = false;
    let mut fill: Option<String> = None;
    let mut line: Option<Vec<ShapeCommandToken>> = None;
    let mut index = 0;
    while index + 1 < commands.len() {
        let key = commands[index].as_str().unwrap_or("");
        let end = command_end(commands, index);
        let handler = handlers
            .iter()
            .find(|(entry, _)| entry == key)
            .map(|(_, handler)| handler.clone());
        if SCALE9_SHAPE_FILL_KEYS.contains(&key) || (handler.is_some() && !key.starts_with("line"))
        {
            fill = handler.is_some().then(|| key.to_string());
        }
        track_line(&mut line, key, &commands[index..end]);
        if regions.is_some()
            && handler.is_none()
            && !SCALE9_SHAPE_GEOMETRY_KEYS.contains(&key)
            && !SCALE9_SHAPE_FILL_KEYS.contains(&key)
            && !is_line_key(key)
            && !SCALE9_SHAPE_PAINT_KEYS.contains(&key)
            && !explanation.unsplit_geometry_keys.iter().any(|k| k == key)
        {
            let stroked = line.as_ref().is_some_and(|tokens| {
                return is_registered(tokens[line_paint_start(tokens)].as_str().unwrap_or(""));
            });
            let filled = fill.as_deref().is_some_and(|fill| {
                return !(key == "drawTriangles"
                    && fill == "beginTextureFill"
                    && has_uvs(commands, index));
            });
            if stroked || filled {
                explanation.unsplit_geometry_keys.push(key.to_string());
            }
        }
        if handler.is_some() || SCALE9_SHAPE_PAINT_KEYS.contains(&key) {
            has_paint = true;
            if handler.is_none() && !explanation.unmapped_paint_keys.iter().any(|k| k == key) {
                explanation.unmapped_paint_keys.push(key.to_string());
            }
            if let (Some(regions), Some(handler)) = (&regions, &handler)
                && !explanation.refused_paint_keys.iter().any(|k| k == key)
                && is_scale9_stroke_refused(&commands[index..end], regions, handler)
            {
                explanation.refused_paint_keys.push(key.to_string());
            }
        }
        index = end;
    }
    explanation.missing_grid = has_paint && mapper.grid.is_none();
    explanation.missing_split = has_paint && guard.scale9_paint_split.is_none();
    explanation.complete = explanation.unmapped_paint_keys.is_empty()
        && explanation.refused_paint_keys.is_empty()
        && explanation.unsplit_geometry_keys.is_empty()
        && !explanation.missing_grid
        && !explanation.missing_split;
    return explanation;
}

fn extend_bounds(bounds: &mut [f64; 4], x: f64, y: f64) {
    bounds[0] = bounds[0].min(x);
    bounds[1] = bounds[1].min(y);
    bounds[2] = bounds[2].max(x);
    bounds[3] = bounds[3].max(y);
}

// The end of the fill group a paint command opens: the next command that changes or ends the fill.
fn find_fill_group_end(
    commands: &[ShapeCommandToken],
    start: usize,
    handlers: &[(String, Scale9ShapePaintRemap)],
) -> usize {
    let mut at = start;
    while at + 1 < commands.len() {
        let key = commands[at].as_str().unwrap_or("");
        let is_fill_paint = handlers
            .iter()
            .any(|(entry, _)| entry == key && !entry.starts_with("line"));
        if is_fill_paint || SCALE9_SHAPE_FILL_KEYS.contains(&key) {
            return at;
        }
        at = command_end(commands, at);
    }
    return commands.len();
}

// Flattens curves finely enough that the largest region scale keeps them within a tenth of a unit.
fn flatten_tolerance(regions: &[Scale9PaintRegion]) -> f64 {
    let scale = regions
        .iter()
        .map(|region| region.transform.a.abs().max(region.transform.d.abs()))
        .fold(1e-9, f64::max);
    return 0.1 / scale;
}

// Whether the triangles command at `index` carries texture coordinates.
fn has_uvs(commands: &[ShapeCommandToken], index: usize) -> bool {
    return commands
        .get(index + 4)
        .and_then(|token| token.as_numbers())
        .is_some_and(|values| !values.is_empty());
}

fn is_line_key(key: &str) -> bool {
    return matches!(
        key,
        "lineStyle" | "lineGradientStyle" | "lineTextureStyle" | "endStroke"
    );
}

// Whether `line` is a radial gradient stroke whose paint some region composes into a matrix that is
// not a similarity, so a stroke cannot draw it: a stroke's paint shares its pen's transform.
fn is_radial_stroke_stretched(
    line: &[ShapeCommandToken],
    regions: &[Scale9PaintRegion],
    handler: &Scale9ShapePaintRemap,
) -> bool {
    let text = |index: usize| line.get(index).and_then(|token| token.as_str());
    if text(0) != Some("lineGradientStyle") || text(3) != Some("radial") {
        return false;
    }
    return regions.iter().any(|region| {
        let mut paint = line.to_vec();
        handler(&mut paint, 2, &region.transform);
        return paint
            .get(6)
            .and_then(|token| token.as_matrix())
            .is_some_and(|matrix| !is_similarity_matrix(matrix));
    });
}

// Whether the definition cannot be drawn for `line`: a stretched radial gradient stroke whose width
// the renderer resolves after mapping (any line scale mode but normal), so no outline of the right
// width can be built here. Such a stroke is refused, left out of the mapped stream, and reported by
// `explain_scale9_shape_paint`.
fn is_scale9_stroke_refused(
    line: &[ShapeCommandToken],
    regions: &[Scale9PaintRegion],
    handler: &Scale9ShapePaintRemap,
) -> bool {
    return line.get(11).and_then(|token| token.as_str()) != Some("normal")
        && is_radial_stroke_stretched(line, regions, handler);
}

fn is_similarity_matrix(m: &Matrix) -> bool {
    let epsilon = 1e-9
        * m.a
            .abs()
            .max(m.b.abs())
            .max(m.c.abs())
            .max(m.d.abs())
            .max(1e-12);
    let rotation = (m.a - m.d).abs() <= epsilon && (m.b + m.c).abs() <= epsilon;
    let reflection = (m.a + m.d).abs() <= epsilon && (m.b - m.c).abs() <= epsilon;
    return rotation || reflection;
}

// Where the paint command of a line state starts: a texture line style follows the style it paints.
fn line_paint_start(line: &[ShapeCommandToken]) -> usize {
    let first = command_end(line, 0);
    return if first < line.len() { first } else { 0 };
}

/// Composes a region's transform into a `beginGradientFill`'s matrix (TS
/// `mapScale9ShapeGradientFillPaint`); a missing matrix is the identity.
pub fn map_scale9_shape_gradient_fill_paint(
    out: &mut [ShapeCommandToken],
    argument_index: usize,
    region: &Matrix,
) {
    compose_paint_matrix(out, argument_index + 3, region);
}

/// Composes a region's transform into a `lineGradientStyle`'s matrix (TS
/// `mapScale9ShapeGradientLinePaint`); a missing matrix is the identity.
pub fn map_scale9_shape_gradient_line_paint(
    out: &mut [ShapeCommandToken],
    argument_index: usize,
    region: &Matrix,
) {
    compose_paint_matrix(out, argument_index + 4, region);
}

/// Composes a region's transform into a `beginTextureFill`'s matrix (TS
/// `mapScale9ShapeTextureFillPaint`); a missing matrix is the identity.
pub fn map_scale9_shape_texture_fill_paint(
    out: &mut [ShapeCommandToken],
    argument_index: usize,
    region: &Matrix,
) {
    compose_paint_matrix(out, argument_index + 1, region);
}

/// Composes a region's transform into a `lineTextureStyle`'s matrix (TS
/// `mapScale9ShapeTextureLinePaint`); a missing matrix is the identity.
pub fn map_scale9_shape_texture_line_paint(
    out: &mut [ShapeCommandToken],
    argument_index: usize,
    region: &Matrix,
) {
    compose_paint_matrix(out, argument_index + 1, region);
}

// Splits a path into its subpaths, each opening with a move, with curves kept and every operand,
// control points included, in its bounds, so the curve lies within them. Drawing after a close starts
// a new subpath at the closed one's start, as a renderer continues the pen there.
fn path_subpaths(path: &Path) -> Vec<Scale9Subpath> {
    let mut subpaths: Vec<Scale9Subpath> = Vec::new();
    let data = &path.data;
    let mut open = false;
    let (mut x, mut y, mut start_x, mut start_y) = (0.0, 0.0, 0.0, 0.0);
    let mut di = 0;
    for &verb in &path.commands {
        if verb == PathCommand::MOVE_TO as u8 || verb == PathCommand::WIDE_MOVE_TO as u8 {
            if verb == PathCommand::WIDE_MOVE_TO as u8 {
                di += 2;
            }
            (x, y) = (data[di], data[di + 1]);
            (start_x, start_y) = (x, y);
            di += 2;
            open = false;
            continue;
        }
        if verb == PathCommand::CLOSE as u8 {
            if open && let Some(subpath) = subpaths.last_mut() {
                subpath.verbs.push(verb);
            }
            (x, y) = (start_x, start_y);
            open = false;
            continue;
        }
        let count = get_path_command_operand_count(verb);
        if count == 0 {
            continue;
        }
        if !open {
            subpaths.push(Scale9Subpath {
                verbs: vec![PathCommand::MOVE_TO as u8],
                data: vec![x, y],
                bounds: [x, y, x, y],
            });
            (start_x, start_y) = (x, y);
            open = true;
        }
        let subpath = subpaths.last_mut().unwrap();
        let wide = verb == PathCommand::WIDE_LINE_TO as u8;
        subpath.verbs.push(if wide {
            PathCommand::LINE_TO as u8
        } else {
            verb
        });
        let mut k = if wide { 2 } else { 0 };
        while k < count {
            (x, y) = (data[di + k], data[di + k + 1]);
            subpath.data.extend([x, y]);
            extend_bounds(&mut subpath.bounds, x, y);
            k += 2;
        }
        di += count;
    }
    return subpaths;
}

// Fills the part of a laid-out stroke outline inside `region` under the stroke's radial gradient
// carrying the region's mapping. The outline is taken back to natural size through the region's
// inverse, so the layout returns it exactly, and clipped there.
fn push_radial_stroke_outline_piece(
    out: &mut Vec<ShapeCommandToken>,
    line: &[ShapeCommandToken],
    outline: &[Vec<f64>],
    region: &Scale9PaintRegion,
    handler: &Scale9ShapePaintRemap,
) {
    let Matrix { a, d, tx, ty, .. } = region.transform;
    if a == 0.0 || d == 0.0 {
        return;
    }
    let natural: Vec<Vec<f64>> = outline
        .iter()
        .map(|contour| {
            return contour
                .chunks_exact(2)
                .flat_map(|p| [(p[0] - tx) / a, (p[1] - ty) / d])
                .collect();
        })
        .collect();
    let pieces = clip_contours(&natural, region);
    // Every covered point of a stroke outline winds the same way, so pieces whose signed areas
    // cancel cover nothing: the region lies wholly inside the ring's hole or outside it.
    let mut area = 0.0;
    let mut extent: f64 = 0.0;
    for piece in &pieces {
        let count = piece.len() / 2;
        for k in 0..count {
            let next = (k + 1) % count;
            area += piece[k * 2] * piece[next * 2 + 1] - piece[next * 2] * piece[k * 2 + 1];
            extent = extent.max(piece[k * 2].abs()).max(piece[k * 2 + 1].abs());
        }
    }
    if pieces.is_empty() || area.abs() <= 1e-9 * (extent * extent).max(1.0) {
        return;
    }
    let mut paint = line.to_vec();
    handler(&mut paint, 2, &region.transform);
    let pieces: Vec<(Vec<f64>, bool)> = pieces.into_iter().map(|piece| (piece, false)).collect();
    out.extend(command("beginGradientFill", paint[3..10].to_vec()));
    out.extend(draw_path_command(&[], &pieces, "nonZero"));
    out.extend(command("endFill", Vec::new()));
}

// The centreline of `contours` at laid-out size, outlined at the authored thickness of the radial
// gradient stroke `line`, for a stroke some region's paint stretches unevenly. Each contour gains a
// vertex where it crosses a cut, so the piecewise layout moves it exactly, and the outline is taken
// from the whole laid-out centreline, so joins across a cut are the joins the stroke would draw.
fn radial_stroke_outline(
    line: &[ShapeCommandToken],
    contours: &[Vec<f64>],
    mapper: &ShapeScale9Mapper,
) -> Vec<Vec<f64>> {
    let Some(grid) = mapper.grid else {
        return Vec::new();
    };
    let text = |index: usize| {
        line.get(index)
            .and_then(|token| token.as_str())
            .unwrap_or("")
    };
    let map = |x: f64, y: f64| ((mapper.map_x)(x), (mapper.map_y)(y));
    let cuts_x = [grid.x, grid.x + grid.width];
    let cuts_y = [grid.y, grid.y + grid.height];
    let mut open = create_path(None);
    let mut loops = create_path(None);
    for contour in contours {
        let count = contour.len() / 2;
        if count < 2 {
            continue;
        }
        let closed = count > 2
            && contour[0] == contour[contour.len() - 2]
            && contour[1] == contour[contour.len() - 1];
        let (start_x, start_y) = map(contour[0], contour[1]);
        let mut points = vec![start_x, start_y];
        for k in 0..count - 1 {
            let (x0, y0, x1, y1) = (
                contour[k * 2],
                contour[k * 2 + 1],
                contour[k * 2 + 2],
                contour[k * 2 + 3],
            );
            let mut crossings: Vec<f64> = Vec::new();
            for cut in cuts_x {
                if (x0 - cut) * (x1 - cut) < 0.0 {
                    crossings.push((cut - x0) / (x1 - x0));
                }
            }
            for cut in cuts_y {
                if (y0 - cut) * (y1 - cut) < 0.0 {
                    crossings.push((cut - y0) / (y1 - y0));
                }
            }
            crossings.sort_by(|a, b| a.total_cmp(b));
            for t in crossings {
                let (x, y) = map(x0 + (x1 - x0) * t, y0 + (y1 - y0) * t);
                points.extend([x, y]);
            }
            let (x, y) = map(x1, y1);
            points.extend([x, y]);
        }
        // A closed contour is stroked as an open loop from the middle of its first segment back to
        // it: the two butt ends meet flush on a straight line and every corner, the start included,
        // gets its join.
        if closed {
            let middle = ((points[0] + points[2]) / 2.0, (points[1] + points[3]) / 2.0);
            points[0] = middle.0;
            points[1] = middle.1;
            points.extend([middle.0, middle.1]);
        }
        let centreline = if closed { &mut loops } else { &mut open };
        append_path_move_to(centreline, points[0], points[1]);
        for pair in points[2..].chunks_exact(2) {
            append_path_line_to(centreline, pair[0], pair[1]);
        }
    }
    let style = StrokeStyle {
        width: line.get(2).and_then(|token| token.as_number()),
        cap: Some(match text(12) {
            "round" => StrokeCap::Round,
            "square" => StrokeCap::Square,
            _ => StrokeCap::Butt,
        }),
        join: Some(match text(13) {
            "bevel" => StrokeJoin::Bevel,
            "miter" => StrokeJoin::Miter,
            _ => StrokeJoin::Round,
        }),
        miter_limit: line.get(14).and_then(|token| token.as_number()),
        dash: None,
        dash_offset: None,
    };
    let mut outline = create_path(None);
    compact_stroke_path(&mut outline, &open, &style, Some(0.1));
    let mut contours = flatten_path(&outline, Some(0.1));
    let loop_style = StrokeStyle {
        cap: Some(StrokeCap::Butt),
        ..style
    };
    compact_stroke_path(&mut outline, &loops, &loop_style, Some(0.1));
    contours.extend(flatten_path(&outline, Some(0.1)));
    return contours;
}

/// Registers how one paint command's paint transform maps into a nine-slice region (TS
/// `registerScale9ShapePaintCommand`), and installs the split strategy so the mapper slices
/// geometry under it.
// flight-lint: allow(conform-params) D5: the caller-owned registry is an explicit parameter
pub fn register_scale9_shape_paint_command(
    state: &ShapeBoundsStateRef,
    key: &str,
    remap: Scale9ShapePaintRemap,
) {
    set_scale9_shape_paint_command(state, key, Some(remap));
    if !has_scale9_shape_paint_split(state) {
        set_scale9_shape_paint_split(state, Some(Arc::new(split_scale9_shape_paint)));
    }
}

/// Registers every built-in paint handler (TS `registerScale9ShapePaintCommands`): gradient and
/// texture fills and strokes.
// flight-lint: allow(conform-params) D5: the caller-owned registry is an explicit parameter
pub fn register_scale9_shape_paint_commands(state: &ShapeBoundsStateRef) {
    register_scale9_shape_paint_command(
        state,
        "beginGradientFill",
        Arc::new(map_scale9_shape_gradient_fill_paint),
    );
    register_scale9_shape_paint_command(
        state,
        "beginTextureFill",
        Arc::new(map_scale9_shape_texture_fill_paint),
    );
    register_scale9_shape_paint_command(
        state,
        "lineGradientStyle",
        Arc::new(map_scale9_shape_gradient_line_paint),
    );
    register_scale9_shape_paint_command(
        state,
        "lineTextureStyle",
        Arc::new(map_scale9_shape_texture_line_paint),
    );
}

// Splits each fill group under a registered fill paint; strokes over it are drawn afterwards from
// the unsplit geometry.
fn split_fill_paint(
    out: &mut Vec<ShapeCommandToken>,
    regions: &[Scale9PaintRegion],
    handlers: &[(String, Scale9ShapePaintRemap)],
) {
    let source = std::mem::take(out);
    let mut line: Option<Vec<ShapeCommandToken>> = None;
    let mut pen = (0.0, 0.0);
    let mut index = 0;
    while index + 1 < source.len() {
        let key = source[index].as_str().unwrap_or("").to_string();
        let end = command_end(&source, index);
        let handler = handlers
            .iter()
            .find(|(entry, _)| *entry == key && !entry.starts_with("line"));
        let Some((_, handler)) = handler else {
            track_line(&mut line, &key, &source[index..end]);
            track_pen(&mut pen, &key, &source, index);
            out.extend_from_slice(&source[index..end]);
            index = end;
            continue;
        };
        let group_end = find_fill_group_end(&source, end, handlers);
        let start_pen = pen;
        let mut has_stroke = line.is_some();
        let mut path = create_path(None);
        path.commands.push(PathCommand::MOVE_TO as u8);
        path.data.extend([pen.0, pen.1]);
        let mut unsplit = Vec::new();
        for at in command_starts(&source, end, group_end) {
            let name = source[at].as_str().unwrap_or("");
            if SCALE9_SHAPE_GEOMETRY_KEYS.contains(&name) {
                append_shape_geometry_command(&mut path, name, &source, at + 2);
            } else if !is_line_key(name) {
                unsplit.push(at);
            }
            has_stroke |= is_line_key(name);
            track_pen(&mut pen, name, &source, at);
        }
        let winding = winding_string(path.winding);
        let subpaths = path_subpaths(&path);
        let pieces = split_subpaths(&subpaths, regions, false);
        if line.is_some() {
            out.extend(command("endStroke", Vec::new()));
        }
        for (r, region) in regions.iter().enumerate() {
            if pieces.whole[r].is_empty() && pieces.cut[r].is_empty() {
                continue;
            }
            let mut paint = source[index..end].to_vec();
            handler(&mut paint, 2, &region.transform);
            out.extend(paint);
            out.extend(draw_path_command(&pieces.whole[r], &pieces.cut[r], winding));
            out.extend(command("endFill", Vec::new()));
        }
        // Geometry the split cannot cut, such as triangles, is left whole to its registered
        // nine-slice rule under the authored paint: triangles carry their paint in their texture
        // coordinates.
        if !unsplit.is_empty() {
            out.extend_from_slice(&source[index..end]);
            for at in unsplit {
                out.extend_from_slice(&source[at..command_end(&source, at)]);
            }
            out.extend(command("endFill", Vec::new()));
        }
        if has_stroke {
            if let Some(tokens) = &line {
                out.extend_from_slice(tokens);
            }
            out.extend(command(
                "moveTo",
                vec![
                    ShapeCommandToken::Number(start_pen.0),
                    ShapeCommandToken::Number(start_pen.1),
                ],
            ));
            out.extend_from_slice(&source[end..group_end]);
            for at in command_starts(&source, end, group_end) {
                let name = source[at].as_str().unwrap_or("");
                track_line(&mut line, name, &source[at..command_end(&source, at)]);
            }
        } else {
            out.extend(command(
                "moveTo",
                vec![
                    ShapeCommandToken::Number(pen.0),
                    ShapeCommandToken::Number(pen.1),
                ],
            ));
        }
        index = group_end;
    }
}

// Cuts the centreline of each geometry run under a registered line paint at the grid. A fill over
// the run is drawn first, stroke-free, from the same geometry; each region then strokes its pieces
// under a copy of the line state whose paint carries its mapping; the authored fill and line state
// are restored after.
fn split_line_paint(
    out: &mut Vec<ShapeCommandToken>,
    mapper: &ShapeScale9Mapper,
    regions: &[Scale9PaintRegion],
    tolerance: f64,
    handlers: &[(String, Scale9ShapePaintRemap)],
) {
    let source = std::mem::take(out);
    let mut line: Option<Vec<ShapeCommandToken>> = None;
    let mut fill: Option<Vec<ShapeCommandToken>> = None;
    let mut pen = (0.0, 0.0);
    let mut index = 0;
    while index + 1 < source.len() {
        let key = source[index].as_str().unwrap_or("").to_string();
        let end = command_end(&source, index);
        let paint_at = line.as_deref().map_or(0, line_paint_start);
        let handler = line.as_ref().and_then(|tokens| {
            let line_key = tokens[paint_at].as_str().unwrap_or("");
            return handlers
                .iter()
                .find(|(entry, _)| entry == line_key)
                .map(|(_, handler)| handler.clone());
        });
        let (Some(handler), Some(line_tokens), true) = (
            handler,
            line.clone(),
            SCALE9_SHAPE_GEOMETRY_KEYS.contains(&key.as_str()),
        ) else {
            track_line(&mut line, &key, &source[index..end]);
            if SCALE9_SHAPE_FILL_KEYS.contains(&key.as_str()) {
                fill = (key != "endFill").then(|| source[index..end].to_vec());
            }
            track_pen(&mut pen, &key, &source, index);
            out.extend_from_slice(&source[index..end]);
            index = end;
            continue;
        };
        let mut run_end = index;
        while run_end + 1 < source.len()
            && SCALE9_SHAPE_GEOMETRY_KEYS.contains(&source[run_end].as_str().unwrap_or(""))
        {
            run_end = command_end(&source, run_end);
        }
        let mut path = create_path(None);
        path.commands.push(PathCommand::MOVE_TO as u8);
        path.data.extend([pen.0, pen.1]);
        for at in command_starts(&source, index, run_end) {
            let name = source[at].as_str().unwrap_or("").to_string();
            append_shape_geometry_command(&mut path, &name, &source, at + 2);
            track_pen(&mut pen, &name, &source, at);
        }
        out.extend(command("endStroke", Vec::new()));
        if fill.is_some() {
            out.extend_from_slice(&source[index..run_end]);
            out.extend(command("endFill", Vec::new()));
        }
        let paint = &line_tokens[paint_at..];
        let normal = paint.get(11).and_then(|token| token.as_str()) == Some("normal");
        if !is_scale9_stroke_refused(paint, regions, &handler) {
            if normal && is_radial_stroke_stretched(paint, regions, &handler) {
                let contours = flatten_path(&path, Some(tolerance));
                let outline = radial_stroke_outline(paint, &contours, mapper);
                for region in regions {
                    push_radial_stroke_outline_piece(out, paint, &outline, region, &handler);
                }
            } else {
                let subpaths = path_subpaths(&path);
                let pieces = split_subpaths(&subpaths, regions, true);
                for (r, region) in regions.iter().enumerate() {
                    if pieces.whole[r].is_empty() && pieces.cut[r].is_empty() {
                        continue;
                    }
                    let mut state = line_tokens.clone();
                    handler(&mut state, paint_at + 2, &region.transform);
                    out.extend(state);
                    out.extend(stroke_path_command(&pieces.whole[r], &pieces.cut[r]));
                    out.extend(command("endStroke", Vec::new()));
                }
            }
        }
        out.extend(line_tokens);
        if let Some(tokens) = &fill {
            out.extend_from_slice(tokens);
        }
        out.extend(command(
            "moveTo",
            vec![
                ShapeCommandToken::Number(pen.0),
                ShapeCommandToken::Number(pen.1),
            ],
        ));
        index = run_end;
    }
}

/// Splits geometry under each registered paint at `mapper`'s grid (TS `splitScale9ShapePaint`).
/// Under a fill paint every non-empty region fills its clipped piece under a copy of the paint whose
/// transform carries the region's mapping, and a stroke over that geometry is drawn afterwards from
/// the unsplit geometry, so the cuts are never stroked. Under a line paint the centreline is cut at
/// the grid and each piece is stroked under its region's paint at the authored thickness. A radial
/// gradient stroke whose region paint is not a similarity is instead outlined once at laid-out size
/// and the outline filled region by region, since a stroke's paint shares its pen's transform and
/// would keep the rings round. Solid fills and strokes are left whole.
pub fn split_scale9_shape_paint(
    out: &mut Vec<ShapeCommandToken>,
    mapper: &ShapeScale9Mapper,
    handlers: &[(String, Scale9ShapePaintRemap)],
) {
    let Some(grid) = mapper.grid else {
        return;
    };
    let regions = create_scale9_paint_regions(mapper, &grid);
    let tolerance = flatten_tolerance(&regions);
    split_fill_paint(out, &regions, handlers);
    if handlers.iter().any(|(key, _)| key.starts_with("line")) {
        split_line_paint(out, mapper, &regions, tolerance, handlers);
    }
}

// Sorts subpaths into regions. A subpath inside one region is kept whole, curves and all, since
// that region maps it affinely; any other is flattened finely enough for the largest scale among the
// regions it reaches and clipped to each of them: as closed contours for a fill, as open polylines
// for a stroke `centreline`.
fn split_subpaths<'a>(
    subpaths: &'a [Scale9Subpath],
    regions: &[Scale9PaintRegion],
    centreline: bool,
) -> Scale9RegionPieces<'a> {
    let mut pieces = Scale9RegionPieces {
        whole: regions.iter().map(|_| Vec::new()).collect(),
        cut: regions.iter().map(|_| Vec::new()).collect(),
    };
    for subpath in subpaths {
        let placements: Vec<Placement> = regions
            .iter()
            .map(|region| bounds_placement(&subpath.bounds, region))
            .collect();
        if let Some(inside) = placements.iter().position(|p| *p == Placement::Inside) {
            pieces.whole[inside].push(subpath);
            continue;
        }
        let scale = regions
            .iter()
            .zip(&placements)
            .filter(|(_, placement)| **placement != Placement::Outside)
            .map(|(region, _)| region.transform.a.abs().max(region.transform.d.abs()))
            .fold(1e-9, f64::max);
        let mut path = create_path(None);
        path.commands = subpath.verbs.clone();
        path.data = subpath.data.clone();
        let contours = flatten_path(&path, Some(0.1 / scale));
        for (r, region) in regions.iter().enumerate() {
            if placements[r] == Placement::Outside {
                continue;
            }
            if !centreline {
                let clipped = clip_contours(&contours, region);
                pieces.cut[r].extend(clipped.into_iter().map(|piece| (piece, false)));
                continue;
            }
            for contour in &contours {
                pieces.cut[r].extend(clip_polylines(contour, region));
            }
        }
    }
    return pieces;
}

// Draws a region's whole centreline subpaths and clipped centreline pieces as one path, closing the
// pieces marked closed.
fn stroke_path_command(
    whole: &[&Scale9Subpath],
    pieces: &[(Vec<f64>, bool)],
) -> Vec<ShapeCommandToken> {
    let (mut verbs, mut data) = subpath_operands(whole);
    for (piece, closes) in pieces {
        for (point, pair) in piece.chunks_exact(2).enumerate() {
            verbs.push(if point == 0 { 1.0 } else { 2.0 });
            data.extend_from_slice(pair);
        }
        if *closes {
            verbs.push(PathCommand::CLOSE as u8 as f64);
        }
    }
    return command(
        "drawPath",
        vec![
            ShapeCommandToken::Numbers(ShapeCommandNumbers { values: verbs }),
            ShapeCommandToken::Numbers(ShapeCommandNumbers { values: data }),
            ShapeCommandToken::String("nonZero".to_string()),
        ],
    );
}

// The verbs and operands of `subpaths` in order, as drawPath arguments.
fn subpath_operands(subpaths: &[&Scale9Subpath]) -> (Vec<f64>, Vec<f64>) {
    let mut verbs = Vec::new();
    let mut data = Vec::new();
    for subpath in subpaths {
        verbs.extend(subpath.verbs.iter().map(|verb| *verb as f64));
        data.extend_from_slice(&subpath.data);
    }
    return (verbs, data);
}

// The line state after `tokens`: a line style or gradient line style replaces it, and a texture line
// style keeps the thickness and caps of the style before it and replaces only its paint.
fn track_line(line: &mut Option<Vec<ShapeCommandToken>>, key: &str, tokens: &[ShapeCommandToken]) {
    match key {
        "lineStyle" | "lineGradientStyle" => *line = Some(tokens.to_vec()),
        "lineTextureStyle" => {
            let mut state = match line.as_deref() {
                Some(previous)
                    if previous.first().and_then(|token| token.as_str())
                        != Some("lineTextureStyle") =>
                {
                    previous[..command_end(previous, 0)].to_vec()
                }
                _ => Vec::new(),
            };
            state.extend_from_slice(tokens);
            *line = Some(state);
        }
        "endStroke" => *line = None,
        _ => {}
    }
}

fn track_pen(pen: &mut (f64, f64), key: &str, commands: &[ShapeCommandToken], index: usize) {
    let mut end = ShapeGeometryEnd { x: 0.0, y: 0.0 };
    if write_shape_geometry_command_end(&mut end, pen.0, pen.1, key, commands, index + 2) {
        *pen = (end.x, end.y);
    }
}

/// Drops the paint handler registered for `key` (TS `unregisterScale9ShapePaintCommand`); the
/// split strategy goes with the last handler, so geometry-only mapping reaches no slicing code.
// flight-lint: allow(conform-params) D5: the caller-owned registry is an explicit parameter
pub fn unregister_scale9_shape_paint_command(state: &ShapeBoundsStateRef, key: &str) {
    set_scale9_shape_paint_command(state, key, None);
    if get_scale9_shape_paint_commands(state).is_empty() {
        set_scale9_shape_paint_split(state, None);
    }
}

fn winding_string(winding: flight_path::PathWinding) -> &'static str {
    return match winding {
        flight_path::PathWinding::EvenOdd => "evenOdd",
        _ => "nonZero",
    };
}

// The commands that end a fill group.
const SCALE9_SHAPE_FILL_KEYS: [&str; 4] = [
    "beginFill",
    "beginGradientFill",
    "beginTextureFill",
    "endFill",
];

// The commands that draw geometry a stroke follows.
const SCALE9_SHAPE_GEOMETRY_KEYS: [&str; 9] = [
    "cubicCurveTo",
    "drawCircle",
    "drawEllipse",
    "drawPath",
    "drawRectangle",
    "drawRoundedRectangle",
    "lineTo",
    "moveTo",
    "quadraticCurveTo",
];

// The built-in paint commands that need a handler to be mapped.
const SCALE9_SHAPE_PAINT_KEYS: [&str; 4] = [
    "beginGradientFill",
    "beginTextureFill",
    "lineGradientStyle",
    "lineTextureStyle",
];
