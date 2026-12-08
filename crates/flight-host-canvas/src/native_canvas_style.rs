//! The paint styles a native canvas fills and strokes with: a CSS color, a gradient or a pattern,
//! and the tiny-skia shader each one paints as. Gradients and patterns live in user space at the
//! time they paint, as the DOM's do.

// flight-lint: allow-file(f64) D1: gradient geometry and stop offsets are the DOM's JS-number doubles, taken as f64 at the Canvas2DGradient boundary and narrowed once into the rasterizer's f32 lanes

use std::sync::{Arc, Mutex, PoisonError};

use flight_host::Canvas2DGradient;
use tiny_skia::{
    Color, FilterQuality, GradientStop, LinearGradient, Pattern, Pixmap, Point, RadialGradient,
    Rect, Shader, SpreadMode, Transform,
};

use crate::canvas_color::parse_canvas_color;

/// A gradient a native canvas made: its geometry, fixed at creation, and its color stops, added in
/// place.
pub(crate) struct NativeCanvasGradient {
    geometry: NativeCanvasGradientGeometry,
    // Stops in the order they were added; painting sorts them stably by offset.
    stops: Mutex<Vec<(f32, Color)>>,
}

#[derive(Clone, Copy)]
enum NativeCanvasGradientGeometry {
    Linear {
        start: Point,
        end: Point,
    },
    Radial {
        start: Point,
        start_radius: f32,
        end: Point,
        end_radius: f32,
    },
}

/// A copied image, the axes it repeats along, and its tile-to-user-space transform.
pub(crate) struct NativeCanvasPattern {
    pixmap: Pixmap,
    repeat_x: bool,
    repeat_y: bool,
    transform: Transform,
}

/// What a fill or stroke paints with.
#[derive(Clone)]
pub(crate) enum NativeCanvasStyle {
    Color(Color),
    Gradient(Arc<NativeCanvasGradient>),
    Pattern(Arc<NativeCanvasPattern>),
}

/// A linear gradient along `[x0, y0, x1, y1]`. A coordinate that is not finite makes a gradient
/// whose ends meet, which paints nothing.
pub(crate) fn create_native_canvas_linear_gradient(line: [f64; 4]) -> NativeCanvasGradient {
    let line = match line.iter().all(|value| value.is_finite()) {
        true => line,
        false => [0.0; 4],
    };
    let [x0, y0, x1, y1] = line.map(|value| value as f32);
    return NativeCanvasGradient {
        geometry: NativeCanvasGradientGeometry::Linear {
            start: Point::from_xy(x0, y0),
            end: Point::from_xy(x1, y1),
        },
        stops: Mutex::new(Vec::new()),
    };
}

/// A pattern over a copy of `pixmap`, or `None` for an unknown `repetition` keyword (`repeat`,
/// `repeat-x`, `repeat-y`, `no-repeat`; empty means `repeat`).
pub(crate) fn create_native_canvas_pattern(
    pixmap: Pixmap,
    repetition: &str,
    transform: Transform,
) -> Option<NativeCanvasPattern> {
    let (repeat_x, repeat_y) = match repetition {
        "" | "repeat" => (true, true),
        "no-repeat" => (false, false),
        "repeat-x" => (true, false),
        "repeat-y" => (false, true),
        _ => return None,
    };
    return Some(NativeCanvasPattern {
        pixmap,
        repeat_x,
        repeat_y,
        transform,
    });
}

/// A radial gradient between the circles `[x0, y0, r0]` and `[x1, y1, r1]`. A value that is not
/// finite, or a negative radius, makes a gradient whose circles coincide, which paints nothing.
pub(crate) fn create_native_canvas_radial_gradient(
    start: [f64; 3],
    end: [f64; 3],
) -> NativeCanvasGradient {
    let valid = start
        .iter()
        .chain(end.iter())
        .all(|value| value.is_finite())
        && start[2] >= 0.0
        && end[2] >= 0.0;
    let (start, end) = match valid {
        true => (start, end),
        false => ([0.0; 3], [0.0; 3]),
    };
    let [x0, y0, r0] = start.map(|value| value as f32);
    let [x1, y1, r1] = end.map(|value| value as f32);
    return NativeCanvasGradient {
        geometry: NativeCanvasGradientGeometry::Radial {
            start: Point::from_xy(x0, y0),
            start_radius: r0,
            end: Point::from_xy(x1, y1),
            end_radius: r1,
        },
        stops: Mutex::new(Vec::new()),
    };
}

/// `addColorStop(offset, color)`: an offset outside `[0, 1]` or not finite, or an unparseable
/// color, adds nothing.
pub(crate) fn add_native_canvas_gradient_stop(
    gradient: &NativeCanvasGradient,
    offset: f64,
    color: &str,
) {
    if !(offset.is_finite() && (0.0..=1.0).contains(&offset)) {
        return;
    }
    let Some(color) = parse_canvas_color(color) else {
        return;
    };
    gradient
        .stops
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .push((offset as f32, color));
}

// A gradient's shader. One stop paints its color everywhere. A linear gradient whose ends meet,
// or a radial one whose circles coincide, paints nothing, as the DOM's does. Two concentric
// circles remap the stops onto the larger radius, so the inner radius is exact; for circles that
// are not concentric the inner radius is taken as zero (a focal gradient).
fn get_native_canvas_gradient_shader(
    gradient: &NativeCanvasGradient,
    transform: Transform,
) -> Option<Shader<'static>> {
    let stops = get_native_canvas_gradient_stops(gradient);
    if stops.is_empty() {
        return None;
    }
    let to_stops = |stops: &[(f32, Color)]| -> Vec<GradientStop> {
        return stops
            .iter()
            .map(|(offset, color)| GradientStop::new(*offset, *color))
            .collect();
    };
    match gradient.geometry {
        NativeCanvasGradientGeometry::Linear { start, end } => {
            if start == end {
                return None;
            }
            if stops.len() == 1 {
                return Some(Shader::SolidColor(stops[0].1));
            }
            let stops = to_stops(&stops);
            return LinearGradient::new(start, end, stops, SpreadMode::Pad, transform);
        }
        NativeCanvasGradientGeometry::Radial {
            start,
            start_radius,
            end,
            end_radius,
        } => {
            if start == end && start_radius == end_radius {
                return None;
            }
            if stops.len() == 1 {
                return Some(Shader::SolidColor(stops[0].1));
            }
            if start != end || start_radius == 0.0 {
                let stops = to_stops(&stops);
                return RadialGradient::new(
                    start,
                    end,
                    end_radius,
                    stops,
                    SpreadMode::Pad,
                    transform,
                );
            }
            let radius = start_radius.max(end_radius);
            let mut remapped: Vec<(f32, Color)> = stops
                .iter()
                .map(|(offset, color)| {
                    let at = start_radius + offset * (end_radius - start_radius);
                    return (at / radius, *color);
                })
                .collect();
            if start_radius > end_radius {
                remapped.reverse();
            }
            let stops = to_stops(&remapped);
            return RadialGradient::new(end, end, radius, stops, SpreadMode::Pad, transform);
        }
    }
}

// The color stops sorted stably by offset, so stops sharing an offset keep the order they were
// added in and make a hard edge.
fn get_native_canvas_gradient_stops(gradient: &NativeCanvasGradient) -> Vec<(f32, Color)> {
    let mut stops = gradient
        .stops
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .clone();
    stops.sort_by(|a, b| a.0.total_cmp(&b.0));
    return stops;
}

/// The user-space rectangle a pattern paints inside: the image's own extent along each axis it
/// does not repeat, unbounded along each axis it does. `None` when it repeats both ways.
pub(crate) fn get_native_canvas_pattern_bounds(pattern: &NativeCanvasPattern) -> Option<Rect> {
    if pattern.repeat_x && pattern.repeat_y {
        return None;
    }
    let (width, height) = (
        pattern.pixmap.width() as f32,
        pattern.pixmap.height() as f32,
    );
    let (left, right) = match pattern.repeat_x {
        true => (-NATIVE_CANVAS_PATTERN_EXTENT, NATIVE_CANVAS_PATTERN_EXTENT),
        false => (0.0, width),
    };
    let (top, bottom) = match pattern.repeat_y {
        true => (-NATIVE_CANVAS_PATTERN_EXTENT, NATIVE_CANVAS_PATTERN_EXTENT),
        false => (0.0, height),
    };
    return Rect::from_ltrb(left, top, right, bottom);
}

/// The shader a style paints with at `opacity`, with user space mapped by `transform` (the part of
/// the user-to-device transform the drawing call does not apply itself). `None` paints nothing: a
/// gradient with no stops or with degenerate geometry.
pub(crate) fn get_native_canvas_style_shader(
    style: &NativeCanvasStyle,
    opacity: f32,
    quality: FilterQuality,
    transform: Transform,
) -> Option<Shader<'_>> {
    return match style {
        NativeCanvasStyle::Color(color) => {
            let mut color = *color;
            color.apply_opacity(opacity);
            Some(Shader::SolidColor(color))
        }
        NativeCanvasStyle::Gradient(gradient) => {
            let mut shader = get_native_canvas_gradient_shader(gradient, transform)?;
            shader.apply_opacity(opacity);
            Some(shader)
        }
        NativeCanvasStyle::Pattern(pattern) => Some(Pattern::new(
            pattern.pixmap.as_ref(),
            SpreadMode::Repeat,
            quality,
            opacity,
            transform.pre_concat(pattern.transform),
        )),
    };
}

impl Canvas2DGradient for NativeCanvasGradient {
    fn add_color_stop(&self, offset: f64, color: &str) {
        add_native_canvas_gradient_stop(self, offset, color);
    }
}

// How far a repeating pattern axis reaches in user units: past any canvas a transform can show.
const NATIVE_CANVAS_PATTERN_EXTENT: f32 = 1.0e7;
