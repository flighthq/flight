//! flight-compiler: target-native

//! Nine-slice paint mapping (TS `scale9ShapePaint.ts`): a nine-sliced shape looks as if drawn at its
//! natural size, cut into nine regions by the grid and each region scaled on its own, paint
//! included. Geometry under a gradient or texture fill is split at the grid and each piece carries
//! its region's paint transform. Opt in with `register_scale9_shape_paint_commands`; without it the
//! mapper reaches none of this module.

// flight-lint: allow-file(f64) D1: shape command coordinates and paint matrices are the TS Number lane the command stream carries

use std::sync::Arc;

use flight_geometry::{Matrix, create_matrix, matrix_identity, multiply_matrix};
use flight_path::{PathCommand, create_path, flatten_path};

use crate::scale9_shape_commands::{
    get_scale9_shape_paint_commands, has_scale9_shape_paint_split, set_scale9_shape_paint_command,
    set_scale9_shape_paint_split,
};
use crate::shape_command_geometry::{ShapeGeometryEnd, write_shape_geometry_command_end};
use crate::shape_fill::append_shape_geometry_command;
use crate::types::*;

struct Scale9PaintRegion {
    bounds: [f64; 4],
    transform: Matrix,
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

fn clip_contours(contours: &[Vec<f64>], region: &Scale9PaintRegion) -> Vec<Vec<f64>> {
    let [left, top, right, bottom] = region.bounds;
    let mut pieces = Vec::new();
    for contour in contours {
        let mut points: Vec<(f64, f64)> = contour.chunks_exact(2).map(|p| (p[0], p[1])).collect();
        points = clip_edge(&points, |p| p.0 >= left, |a, b| intersect_x(a, b, left));
        points = clip_edge(&points, |p| p.0 <= right, |a, b| intersect_x(a, b, right));
        points = clip_edge(&points, |p| p.1 >= top, |a, b| intersect_y(a, b, top));
        points = clip_edge(&points, |p| p.1 <= bottom, |a, b| intersect_y(a, b, bottom));
        if points.len() >= 3 {
            pieces.push(points.iter().flat_map(|p| [p.0, p.1]).collect());
        }
    }
    return pieces;
}

// One Sutherland-Hodgman pass against a half-plane. Clipping a closed contour to a convex region
// keeps the winding number of every point inside it, so either fill rule still holds.
fn clip_edge(
    points: &[(f64, f64)],
    inside: impl Fn(&(f64, f64)) -> bool,
    intersect: impl Fn(&(f64, f64), &(f64, f64)) -> (f64, f64),
) -> Vec<(f64, f64)> {
    let mut out = Vec::with_capacity(points.len() + 4);
    let Some(mut previous) = points.last().copied() else {
        return out;
    };
    for point in points {
        match (inside(point), inside(&previous)) {
            (true, true) => out.push(*point),
            (true, false) => {
                out.push(intersect(&previous, point));
                out.push(*point);
            }
            (false, true) => out.push(intersect(&previous, point)),
            (false, false) => {}
        }
        previous = *point;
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

fn draw_path_command(pieces: &[Vec<f64>], winding: &str) -> Vec<ShapeCommandToken> {
    let mut verbs = Vec::new();
    let mut data = Vec::new();
    for piece in pieces {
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
/// need mapping and are not reported.
// flight-lint: allow(conform-params) D5: the caller-owned registry is an explicit parameter
pub fn explain_scale9_shape_paint(
    commands: &[ShapeCommandToken],
    mapper: &ShapeScale9Mapper,
    state: &ShapeBoundsStateRef,
) -> Scale9ShapePaintExplanation {
    let guard = state.read().unwrap();
    let mut explanation = Scale9ShapePaintExplanation::default();
    let mut has_paint = false;
    let mut index = 0;
    while index + 1 < commands.len() {
        let key = commands[index].as_str().unwrap_or("");
        let registered = guard
            .scale9_paint_commands
            .iter()
            .any(|(entry, _)| entry == key);
        if registered || SCALE9_SHAPE_PAINT_KEYS.contains(&key) {
            has_paint = true;
            if !registered && !explanation.unmapped_paint_keys.iter().any(|k| k == key) {
                explanation.unmapped_paint_keys.push(key.to_string());
            }
        }
        index += 2 + commands[index + 1].as_number().unwrap_or(0.0) as usize;
    }
    explanation.missing_grid = has_paint && mapper.grid.is_none();
    explanation.missing_split = has_paint && guard.scale9_paint_split.is_none();
    explanation.complete = explanation.unmapped_paint_keys.is_empty()
        && !explanation.missing_grid
        && !explanation.missing_split;
    return explanation;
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

fn intersect_x(a: &(f64, f64), b: &(f64, f64), x: f64) -> (f64, f64) {
    let t = (x - a.0) / (b.0 - a.0);
    return (x, a.1 + (b.1 - a.1) * t);
}

fn intersect_y(a: &(f64, f64), b: &(f64, f64), y: f64) -> (f64, f64) {
    let t = (y - a.1) / (b.1 - a.1);
    return (a.0 + (b.0 - a.0) * t, y);
}

fn is_line_key(key: &str) -> bool {
    return matches!(
        key,
        "lineStyle" | "lineGradientStyle" | "lineTextureStyle" | "endStroke"
    );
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
    tolerance: f64,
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
        let mut at = end;
        while at < group_end {
            let name = source[at].as_str().unwrap_or("").to_string();
            append_shape_geometry_command(&mut path, &name, &source, at + 2);
            has_stroke |= is_line_key(&name);
            track_pen(&mut pen, &name, &source, at);
            at = command_end(&source, at);
        }
        let winding = winding_string(path.winding);
        let contours = flatten_path(&path, Some(tolerance));
        if line.is_some() {
            out.extend(command("endStroke", Vec::new()));
        }
        for region in regions {
            let pieces = clip_contours(&contours, region);
            if pieces.is_empty() {
                continue;
            }
            let mut paint = source[index..end].to_vec();
            handler(&mut paint, 2, &region.transform);
            out.extend(paint);
            out.extend(draw_path_command(&pieces, winding));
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
// under a copy of the line paint carrying its mapping; the authored fill and line state are
// restored after.
fn split_line_paint(
    out: &mut Vec<ShapeCommandToken>,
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
        let handler = line.as_ref().and_then(|tokens| {
            let line_key = tokens[0].as_str().unwrap_or("");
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
        let contours = flatten_path(&path, Some(tolerance));
        out.extend(command("endStroke", Vec::new()));
        if fill.is_some() {
            out.extend_from_slice(&source[index..run_end]);
            out.extend(command("endFill", Vec::new()));
        }
        for region in regions {
            let pieces: Vec<(Vec<f64>, bool)> = contours
                .iter()
                .flat_map(|contour| clip_polylines(contour, region))
                .collect();
            if pieces.is_empty() {
                continue;
            }
            let mut paint = line_tokens.clone();
            handler(&mut paint, 2, &region.transform);
            out.extend(paint);
            out.extend(stroke_path_command(&pieces));
            out.extend(command("endStroke", Vec::new()));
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
/// the grid and each piece is stroked under its region's paint at the authored thickness. Solid
/// fills and strokes are left whole.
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
    split_fill_paint(out, &regions, tolerance, handlers);
    if handlers.iter().any(|(key, _)| key.starts_with("line")) {
        split_line_paint(out, &regions, tolerance, handlers);
    }
}

// Draws clipped centreline pieces as one path, closing the pieces marked closed.
fn stroke_path_command(pieces: &[(Vec<f64>, bool)]) -> Vec<ShapeCommandToken> {
    let mut verbs = Vec::new();
    let mut data = Vec::new();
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

fn track_line(line: &mut Option<Vec<ShapeCommandToken>>, key: &str, tokens: &[ShapeCommandToken]) {
    match key {
        "lineStyle" | "lineGradientStyle" | "lineTextureStyle" => *line = Some(tokens.to_vec()),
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
