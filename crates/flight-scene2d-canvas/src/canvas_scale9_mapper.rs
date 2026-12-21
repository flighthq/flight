//! flight-compiler: target-native

//! The coordinate mapper a nine-slice shape's command stream is remapped through.

// flight-lint: allow-file(f64) D1: shape command coordinates and node scales are the TS Number lane the command stream carries

use std::sync::Arc;

use flight_shape::{ShapeCommandToken, ShapeScale9Grid, ShapeScale9Mapper};

/// A mapper that lays `commands` out nine-slice at `scale_x`x`scale_y` under `scale9_grid` (TS
/// `buildScale9Mapper`): corners keep their authored size, edges and centre stretch, and a target
/// smaller than the corners shrinks them proportionally. `None` when the grid cannot apply: a
/// non-positive scale or commands with an empty extent. The caller draws under a transform with
/// the node's own scale removed.
pub fn build_canvas_scale9_mapper(
    commands: &[ShapeCommandToken],
    scale9_grid: &ShapeScale9Grid,
    scale_x: f64,
    scale_y: f64,
) -> Option<ShapeScale9Mapper> {
    if scale_x <= 0.0 || scale_y <= 0.0 {
        return None;
    }
    let (width, height) = get_canvas_scale9_command_extent(commands)?;
    if width <= 0.0 || height <= 0.0 {
        return None;
    }
    let (gx, gy, gw, gh) = (
        scale9_grid.x,
        scale9_grid.y,
        scale9_grid.width,
        scale9_grid.height,
    );
    return Some(ShapeScale9Mapper {
        map_x: Arc::new(move |x: f64| to_canvas_scale9_position(x, gx, gw, width, scale_x)),
        map_y: Arc::new(move |y: f64| to_canvas_scale9_position(y, gy, gh, height, scale_y)),
        grid: Some(ShapeScale9Grid {
            x: gx,
            y: gy,
            width: gw,
            height: gh,
        }),
    });
}

// Expands the extent over a drawPath's points: move/line (1, 2), quadratic (3), wide move/line
// (4, 5, whose first pair is skipped) and cubic (6).
fn expand_canvas_scale9_path(expand: &mut impl FnMut(f64, f64), verbs: &[f64], data: &[f64]) {
    let point = |index: usize| data.get(index).copied().unwrap_or(f64::NAN);
    let mut at = 0;
    for &verb in verbs {
        match verb as i32 {
            1 | 2 => {
                expand(point(at), point(at + 1));
                at += 2;
            }
            3 => {
                expand(point(at), point(at + 1));
                expand(point(at + 2), point(at + 3));
                at += 4;
            }
            4 | 5 => {
                expand(point(at + 2), point(at + 3));
                at += 4;
            }
            6 => {
                expand(point(at), point(at + 1));
                expand(point(at + 2), point(at + 3));
                expand(point(at + 4), point(at + 5));
                at += 6;
            }
            _ => {}
        }
    }
}

// The width and height of the box the commands' endpoints and control points span, a conservative
// over-estimate of curve extents; `None` for a stream with no points.
fn get_canvas_scale9_command_extent(commands: &[ShapeCommandToken]) -> Option<(f64, f64)> {
    let mut min = (f64::INFINITY, f64::INFINITY);
    let mut max = (f64::NEG_INFINITY, f64::NEG_INFINITY);
    let mut expand = |x: f64, y: f64| {
        min = (min.0.min(x), min.1.min(y));
        max = (max.0.max(x), max.1.max(y));
    };
    let number = |index: usize| -> f64 {
        return commands
            .get(index)
            .and_then(ShapeCommandToken::as_number)
            .unwrap_or(f64::NAN);
    };
    let mut index = 0;
    while index + 1 < commands.len() {
        let key = commands[index].as_str().unwrap_or("");
        let argument_count = commands[index + 1].as_number().unwrap_or(0.0) as usize;
        let at = index + 2;
        match key {
            "moveTo" | "lineTo" => expand(number(at), number(at + 1)),
            "quadraticCurveTo" => {
                expand(number(at), number(at + 1));
                expand(number(at + 2), number(at + 3));
            }
            "cubicCurveTo" => {
                expand(number(at), number(at + 1));
                expand(number(at + 2), number(at + 3));
                expand(number(at + 4), number(at + 5));
            }
            "drawCircle" => {
                let (cx, cy, r) = (number(at), number(at + 1), number(at + 2));
                expand(cx - r, cy - r);
                expand(cx + r, cy + r);
            }
            "drawEllipse" => {
                let (cx, cy) = (number(at), number(at + 1));
                let (rx, ry) = (number(at + 2).abs(), number(at + 3).abs());
                expand(cx - rx, cy - ry);
                expand(cx + rx, cy + ry);
            }
            "drawRectangle" | "drawRoundedRectangle" => {
                let (x, y) = (number(at), number(at + 1));
                expand(x, y);
                expand(x + number(at + 2), y + number(at + 3));
            }
            "drawPath" => {
                let verbs = commands.get(at).and_then(ShapeCommandToken::as_numbers);
                let data = commands.get(at + 1).and_then(ShapeCommandToken::as_numbers);
                if let (Some(verbs), Some(data)) = (verbs, data) {
                    expand_canvas_scale9_path(&mut expand, verbs, data);
                }
            }
            _ => {}
        }
        index += argument_count + 2;
    }
    if !min.0.is_finite() {
        return None;
    }
    return Some((max.0 - min.0, max.1 - min.1));
}

fn to_canvas_scale9_position(
    position: f64,
    start: f64,
    centre_size: f64,
    unscaled_size: f64,
    scale: f64,
) -> f64 {
    let end = unscaled_size - centre_size - start;
    let centre = unscaled_size * scale - start - end;
    if position <= start {
        if centre < 0.0 {
            return position * (start + end + centre) / (start + end);
        }
        return position;
    }
    if position >= start + centre_size {
        if centre < 0.0 {
            return (start + (position - start - centre_size)) * (start + end + centre)
                / (start + end);
        }
        return start + centre + (position - start - centre_size);
    }
    if centre < 0.0 {
        return start * (start + end + centre) / (start + end);
    }
    return start + centre * (position - start) / centre_size;
}
