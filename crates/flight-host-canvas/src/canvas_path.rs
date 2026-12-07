//! Canvas path building in device space. The DOM maps each point through the current transform
//! when it is added, so a path keeps its device position when the transform later changes (a fill
//! applies a paint matrix that way). Curves map exactly, since the transform is affine; arcs and
//! ellipses become cubic segments of at most a quarter turn each.

// flight-lint: allow-file(f64) D1: canvas path coordinates and angles are the DOM's JS-number doubles; each point narrows once to the rasterizer's f32 lanes after the transform

use std::f64::consts::{FRAC_PI_2, PI, TAU};

use tiny_skia::{PathBuilder, Point, Transform};

/// One ellipse arc as the DOM `ellipse` takes it, angles in radians.
pub(crate) struct CanvasPathEllipse {
    pub(crate) x: f64,
    pub(crate) y: f64,
    pub(crate) radius_x: f64,
    pub(crate) radius_y: f64,
    pub(crate) rotation: f64,
    pub(crate) start_angle: f64,
    pub(crate) end_angle: f64,
    pub(crate) counterclockwise: bool,
}

/// Appends a cubic Bézier, starting a subpath at the first control point when there is none.
pub(crate) fn append_canvas_path_bezier(
    path: &mut PathBuilder,
    transform: Transform,
    points: [f64; 6],
) {
    if !points.iter().all(|value| value.is_finite()) {
        return;
    }
    let [cp1x, cp1y, cp2x, cp2y, x, y] = points;
    ensure_canvas_path_subpath(path, transform, cp1x, cp1y);
    let c1 = map_canvas_path_point(transform, cp1x, cp1y);
    let c2 = map_canvas_path_point(transform, cp2x, cp2y);
    let end = map_canvas_path_point(transform, x, y);
    path.cubic_to(c1.x, c1.y, c2.x, c2.y, end.x, end.y);
}

/// Appends an ellipse arc: a line from the current point (or a new subpath) to its start, then the
/// arc. A negative radius or a non-finite argument adds nothing, as the DOM rejects them.
pub(crate) fn append_canvas_path_ellipse(
    path: &mut PathBuilder,
    transform: Transform,
    ellipse: &CanvasPathEllipse,
) {
    let values = [
        ellipse.x,
        ellipse.y,
        ellipse.radius_x,
        ellipse.radius_y,
        ellipse.rotation,
        ellipse.start_angle,
        ellipse.end_angle,
    ];
    if !values.iter().all(|value| value.is_finite())
        || ellipse.radius_x < 0.0
        || ellipse.radius_y < 0.0
    {
        return;
    }
    let end_angle = resolve_canvas_path_arc_end_angle(
        ellipse.start_angle,
        ellipse.end_angle,
        ellipse.counterclockwise,
    );
    let start = get_canvas_path_ellipse_point(ellipse, ellipse.start_angle);
    append_canvas_path_point(path, transform, start.0, start.1);
    append_canvas_path_ellipse_segments(path, transform, ellipse, ellipse.start_angle, end_angle);
}

/// Appends a line to a point, or starts a subpath there when there is none.
pub(crate) fn append_canvas_path_point(
    path: &mut PathBuilder,
    transform: Transform,
    x: f64,
    y: f64,
) {
    if !(x.is_finite() && y.is_finite()) {
        return;
    }
    let point = map_canvas_path_point(transform, x, y);
    if path.is_empty() {
        path.move_to(point.x, point.y);
    } else {
        path.line_to(point.x, point.y);
    }
}

/// Appends a quadratic Bézier, starting a subpath at the control point when there is none.
pub(crate) fn append_canvas_path_quadratic(
    path: &mut PathBuilder,
    transform: Transform,
    points: [f64; 4],
) {
    if !points.iter().all(|value| value.is_finite()) {
        return;
    }
    let [cpx, cpy, x, y] = points;
    ensure_canvas_path_subpath(path, transform, cpx, cpy);
    let control = map_canvas_path_point(transform, cpx, cpy);
    let end = map_canvas_path_point(transform, x, y);
    path.quad_to(control.x, control.y, end.x, end.y);
}

/// Appends a closed rectangle subpath, then starts a new subpath at its origin.
pub(crate) fn append_canvas_path_rect(
    path: &mut PathBuilder,
    transform: Transform,
    rect: [f64; 4],
) {
    if !rect.iter().all(|value| value.is_finite()) {
        return;
    }
    let [x, y, width, height] = rect;
    move_canvas_path_to(path, transform, x, y);
    for (px, py) in [(x + width, y), (x + width, y + height), (x, y + height)] {
        let point = map_canvas_path_point(transform, px, py);
        path.line_to(point.x, point.y);
    }
    path.close();
    move_canvas_path_to(path, transform, x, y);
}

/// Appends a closed rectangle with one uniform corner radius, clamped to half the shorter side, then
/// starts a new subpath at its origin. A negative radius adds nothing, as the DOM rejects it.
pub(crate) fn append_canvas_path_round_rect(
    path: &mut PathBuilder,
    transform: Transform,
    rect: [f64; 4],
    radius: f64,
) {
    if !(rect.iter().all(|value| value.is_finite()) && radius.is_finite()) || radius < 0.0 {
        return;
    }
    let [x, y, width, height] = rect;
    let (left, right) = (x.min(x + width), x.max(x + width));
    let (top, bottom) = (y.min(y + height), y.max(y + height));
    let radius = radius.min((right - left) / 2.0).min((bottom - top) / 2.0);
    move_canvas_path_to(path, transform, left + radius, top);
    let corners = [
        (right - radius, top + radius, -FRAC_PI_2),
        (right - radius, bottom - radius, 0.0),
        (left + radius, bottom - radius, FRAC_PI_2),
        (left + radius, top + radius, PI),
    ];
    for (center_x, center_y, start_angle) in corners {
        let corner = CanvasPathEllipse {
            x: center_x,
            y: center_y,
            radius_x: radius,
            radius_y: radius,
            rotation: 0.0,
            start_angle,
            end_angle: start_angle + FRAC_PI_2,
            counterclockwise: false,
        };
        let start = get_canvas_path_ellipse_point(&corner, start_angle);
        append_canvas_path_point(path, transform, start.0, start.1);
        append_canvas_path_ellipse_segments(
            path,
            transform,
            &corner,
            start_angle,
            start_angle + FRAC_PI_2,
        );
    }
    path.close();
    move_canvas_path_to(path, transform, x, y);
}

/// Starts a new subpath at a point.
pub(crate) fn move_canvas_path_to(path: &mut PathBuilder, transform: Transform, x: f64, y: f64) {
    if !(x.is_finite() && y.is_finite()) {
        return;
    }
    let point = map_canvas_path_point(transform, x, y);
    path.move_to(point.x, point.y);
}

// The arc from `start_angle` to `end_angle` as cubics of at most a quarter turn; the current point
// is already the arc's start.
fn append_canvas_path_ellipse_segments(
    path: &mut PathBuilder,
    transform: Transform,
    ellipse: &CanvasPathEllipse,
    start_angle: f64,
    end_angle: f64,
) {
    let sweep = end_angle - start_angle;
    if sweep == 0.0 {
        return;
    }
    let segments = (sweep.abs() / FRAC_PI_2).ceil().max(1.0) as usize;
    let step = sweep / segments as f64;
    let handle = 4.0 / 3.0 * (step / 4.0).tan();
    for index in 0..segments {
        let from = start_angle + step * index as f64;
        let to = from + step;
        let (from_x, from_y) = get_canvas_path_ellipse_point(ellipse, from);
        let (from_dx, from_dy) = get_canvas_path_ellipse_tangent(ellipse, from);
        let (to_x, to_y) = get_canvas_path_ellipse_point(ellipse, to);
        let (to_dx, to_dy) = get_canvas_path_ellipse_tangent(ellipse, to);
        let c1 = map_canvas_path_point(
            transform,
            from_x + handle * from_dx,
            from_y + handle * from_dy,
        );
        let c2 = map_canvas_path_point(transform, to_x - handle * to_dx, to_y - handle * to_dy);
        let end = map_canvas_path_point(transform, to_x, to_y);
        path.cubic_to(c1.x, c1.y, c2.x, c2.y, end.x, end.y);
    }
}

// A curve with no current point starts its subpath at its first control point, as the DOM does.
fn ensure_canvas_path_subpath(path: &mut PathBuilder, transform: Transform, x: f64, y: f64) {
    if path.is_empty() {
        move_canvas_path_to(path, transform, x, y);
    }
}

fn get_canvas_path_ellipse_point(ellipse: &CanvasPathEllipse, angle: f64) -> (f64, f64) {
    let (sin, cos) = angle.sin_cos();
    let (rotation_sin, rotation_cos) = ellipse.rotation.sin_cos();
    let (local_x, local_y) = (ellipse.radius_x * cos, ellipse.radius_y * sin);
    return (
        ellipse.x + local_x * rotation_cos - local_y * rotation_sin,
        ellipse.y + local_x * rotation_sin + local_y * rotation_cos,
    );
}

fn get_canvas_path_ellipse_tangent(ellipse: &CanvasPathEllipse, angle: f64) -> (f64, f64) {
    let (sin, cos) = angle.sin_cos();
    let (rotation_sin, rotation_cos) = ellipse.rotation.sin_cos();
    let (local_dx, local_dy) = (-ellipse.radius_x * sin, ellipse.radius_y * cos);
    return (
        local_dx * rotation_cos - local_dy * rotation_sin,
        local_dx * rotation_sin + local_dy * rotation_cos,
    );
}

fn map_canvas_path_point(transform: Transform, x: f64, y: f64) -> Point {
    let mut point = Point::from_xy(x as f32, y as f32);
    transform.map_point(&mut point);
    return point;
}

// The DOM end angle: a sweep of a full turn or more is exactly one turn, and otherwise the arc runs
// the short way round in its direction, so (0, 2π, counterclockwise) is a whole circle.
fn resolve_canvas_path_arc_end_angle(start: f64, end: f64, counterclockwise: bool) -> f64 {
    if !counterclockwise && end - start >= TAU {
        return start + TAU;
    }
    if counterclockwise && start - end >= TAU {
        return start - TAU;
    }
    if !counterclockwise && start > end {
        return start + (TAU - (start - end) % TAU);
    }
    if counterclockwise && start < end {
        return start - (TAU - (end - start) % TAU);
    }
    return end;
}
