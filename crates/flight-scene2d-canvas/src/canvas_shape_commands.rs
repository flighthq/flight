//! flight-compiler: target-native

//! The canvas handlers for the vector shape commands: fills, gradient fills, line styles and path
//! building. Texture-backed fills and strokes are a separate assembly.

// flight-lint: allow-file(f64) D1: command arguments are the TS Number lane the shape command stream carries

use std::f64::consts::PI;

use flight_entity::Ref;
use flight_geometry::{Matrix, create_vector2, inverse_matrix};
use flight_host::Canvas2DContext;
use flight_shape::{
    LineScaleMode, ShapeCommandToken, normalize_shape_stroke_miter_limit,
    normalize_shape_stroke_width,
};

use crate::canvas_fill_pattern::{
    CanvasGradientStops, create_canvas_bitmap_pattern, create_canvas_gradient_pattern,
    get_canvas_shape_rgba_string,
};
use crate::canvas_shape::flush_canvas_shape_path;
use crate::canvas_texture_window_source::resolve_canvas_texture_window_source;
use crate::types::{
    CanvasShapeCommand, CanvasShapeDrawState, CanvasShapeStyle, CanvasTextureResolvers,
};

/// The vector shape commands, one per key (TS `canvasShapeCommands`): `beginFill`,
/// `beginGradientFill`, `cubicCurveTo`, `drawCircle`, `drawEllipse`, `drawPath`, `drawRectangle`,
/// `drawRoundedRectangle`, `endFill`, `endStroke`, `lineGradientStyle`, `lineStyle`, `lineTo`, `moveTo` and
/// `quadraticCurveTo`.
pub fn create_canvas_shape_commands() -> Vec<CanvasShapeCommand> {
    let commands: [(&str, crate::types::CanvasShapeHandler); 15] = [
        ("beginFill", draw_canvas_begin_fill),
        ("beginGradientFill", draw_canvas_begin_gradient_fill),
        ("cubicCurveTo", draw_canvas_cubic_curve_to),
        ("drawCircle", draw_canvas_circle),
        ("drawEllipse", draw_canvas_ellipse),
        ("drawPath", draw_canvas_path),
        ("drawRectangle", draw_canvas_rectangle),
        ("drawRoundedRectangle", draw_canvas_rounded_rectangle),
        ("endFill", draw_canvas_end_fill),
        ("endStroke", |context, state, _, _, _| {
            flush_canvas_shape_pending_path(context, state);
            state.has_stroke = false;
        }),
        ("lineGradientStyle", draw_canvas_line_gradient_style),
        ("lineStyle", draw_canvas_line_style),
        ("lineTo", draw_canvas_line_to),
        ("moveTo", draw_canvas_move_to),
        ("quadraticCurveTo", draw_canvas_quadratic_curve_to),
    ];
    return commands
        .into_iter()
        .map(|(key, draw)| CanvasShapeCommand {
            draw,
            key: key.to_string(),
        })
        .collect();
}

// The gradient style a `beginGradientFill` or `lineGradientStyle` names, from its seven arguments.
fn create_canvas_shape_gradient_style(
    context: &dyn Canvas2DContext,
    buf: &[ShapeCommandToken],
    i: usize,
    resolvers: &CanvasTextureResolvers,
) -> Option<CanvasShapeStyle> {
    let stops = CanvasGradientStops {
        colors: read_canvas_shape_numbers(buf, i + 1),
        ratios: read_canvas_shape_numbers(buf, i + 2),
    };
    return create_canvas_gradient_pattern(
        context,
        resolvers,
        read_canvas_shape_string(buf, i),
        stops,
        read_canvas_shape_matrix(buf, i + 3),
        read_canvas_shape_string(buf, i + 4),
        read_canvas_shape_number(buf, i + 6),
    );
}

/// The texture-backed shape styles, an assembly apart from the vector commands so ordinary vector
/// shapes do not retain texture resolution (TS `canvasTextureShapeCommands`): `beginTextureFill`
/// and `lineTextureStyle`. Register them beside the vector commands when shapes carry bitmap fills
/// or strokes.
pub fn create_canvas_texture_shape_commands() -> Vec<CanvasShapeCommand> {
    let commands: [(&str, crate::types::CanvasShapeHandler); 2] = [
        ("beginTextureFill", draw_canvas_begin_texture_fill),
        ("lineTextureStyle", draw_canvas_line_texture_style),
    ];
    return commands
        .into_iter()
        .map(|(key, draw)| CanvasShapeCommand {
            draw,
            key: key.to_string(),
        })
        .collect();
}

fn advance_canvas_shape_pen(state: &mut CanvasShapeDrawState, x: f64, y: f64) {
    state.current_x = x;
    state.current_y = y;
    state.has_pending_path = true;
}

// `beginFill(color)`: a transparent color fills nothing.
pub(crate) fn draw_canvas_begin_fill(
    context: &dyn Canvas2DContext,
    state: &mut CanvasShapeDrawState,
    buf: &[ShapeCommandToken],
    i: usize,
    _resolvers: &CanvasTextureResolvers,
) {
    let color = read_canvas_shape_number(buf, i) as u32;
    let alpha = (color & 255) as f64 / 255.0;
    flush_canvas_shape_pending_path(context, state);
    state.has_fill = alpha > 0.0;
    state.fill_style = match state.has_fill {
        true => CanvasShapeStyle::Color(get_canvas_shape_rgba_string(color)),
        false => CanvasShapeStyle::Color(String::new()),
    };
    state.fill_matrix = None;
    state.fill_matrix_inverse = None;
    state.bitmap_src = None;
}

// `beginGradientFill(type, colors, ratios, matrix, spread, interpolation, focal)`.
pub(crate) fn draw_canvas_begin_gradient_fill(
    context: &dyn Canvas2DContext,
    state: &mut CanvasShapeDrawState,
    buf: &[ShapeCommandToken],
    i: usize,
    resolvers: &CanvasTextureResolvers,
) {
    flush_canvas_shape_pending_path(context, state);
    // The gradient is built in gradient space and the fill runs under its matrix, so a skewed or
    // non-uniformly scaled matrix keeps every isoline and a radial gradient becomes the ellipse it
    // names. A singular matrix keeps the endpoint construction, which needs no inverse. So does a
    // radial gradient whose matrix keeps circles circular: its endpoints are already exact, and
    // filling it under the matrix only moves where the rasterizer rounds its ramp.
    let radial = read_canvas_shape_string(buf, i) == "radial";
    let matrix = read_canvas_shape_matrix(buf, i + 3)
        .filter(|matrix| !(radial && is_matrix_conformal(matrix)))
        .cloned();
    let inverse = matrix.as_ref().and_then(|matrix| {
        let mut inverse = matrix.clone();
        return inverse_matrix(&mut inverse, matrix).then_some(inverse);
    });
    let style = match inverse {
        Some(_) => {
            let mut local = buf[i..].to_vec();
            local[3] = ShapeCommandToken::Null;
            create_canvas_shape_gradient_style(context, &local, 0, resolvers)
        }
        None => create_canvas_shape_gradient_style(context, buf, i, resolvers),
    };
    state.has_fill = style.is_some();
    state.fill_style = style.unwrap_or(CanvasShapeStyle::Color(String::new()));
    state.fill_matrix = inverse.as_ref().and(matrix);
    state.fill_matrix_inverse = inverse;
    state.bitmap_src = None;
}

// `beginTextureFill(texture, matrix)`: fills with a pattern over the texture's window, in the
// space of the fill matrix. A singular matrix fills untransformed, as no matrix does: its inverse
// would map every fill coordinate through a defined but wrong matrix.
pub(crate) fn draw_canvas_begin_texture_fill(
    context: &dyn Canvas2DContext,
    state: &mut CanvasShapeDrawState,
    buf: &[ShapeCommandToken],
    i: usize,
    resolvers: &CanvasTextureResolvers,
) {
    let texture = read_canvas_shape_texture(buf, i);
    let matrix = read_canvas_shape_matrix(buf, i + 1).cloned();
    flush_canvas_shape_pending_path(context, state);
    let pattern = texture.and_then(|texture| {
        return create_canvas_bitmap_pattern(context, texture, resolvers, state.allow_smoothing);
    });
    state.has_fill = pattern.is_some();
    state.fill_style = match pattern {
        Some(pattern) => CanvasShapeStyle::Pattern(pattern),
        None => CanvasShapeStyle::Color(String::new()),
    };
    state.fill_matrix_inverse = matrix.as_ref().and_then(|matrix| {
        let mut inverse = matrix.clone();
        return inverse_matrix(&mut inverse, matrix).then_some(inverse);
    });
    state.fill_matrix = matrix;
    state.bitmap_src = texture.and_then(|t| resolve_canvas_texture_window_source(resolvers, t));
    let mut view = create_vector2(0.0, 0.0);
    if let Some(texture) = texture {
        flight_texture::get_texture_view_size(&mut view, &*texture.read().unwrap());
    }
    state.bitmap_w = view.x;
    state.bitmap_h = view.y;
}

fn draw_canvas_circle(
    context: &dyn Canvas2DContext,
    state: &mut CanvasShapeDrawState,
    buf: &[ShapeCommandToken],
    i: usize,
    _resolvers: &CanvasTextureResolvers,
) {
    let center_x = read_canvas_shape_number(buf, i);
    let center_y = read_canvas_shape_number(buf, i + 1);
    let radius = read_canvas_shape_number(buf, i + 2);
    context.move_to(center_x + radius, center_y);
    context.arc(center_x, center_y, radius, 0.0, PI * 2.0, true);
    start_canvas_shape_subpath(state, center_x + radius, center_y);
}

fn draw_canvas_cubic_curve_to(
    context: &dyn Canvas2DContext,
    state: &mut CanvasShapeDrawState,
    buf: &[ShapeCommandToken],
    i: usize,
    _resolvers: &CanvasTextureResolvers,
) {
    let [cx1, cy1, cx2, cy2, x, y] = std::array::from_fn(|k| read_canvas_shape_number(buf, i + k));
    ensure_canvas_shape_current_point(context, state);
    context.bezier_curve_to(cx1, cy1, cx2, cy2, x, y);
    advance_canvas_shape_pen(state, x, y);
}

fn draw_canvas_ellipse(
    context: &dyn Canvas2DContext,
    state: &mut CanvasShapeDrawState,
    buf: &[ShapeCommandToken],
    i: usize,
    _resolvers: &CanvasTextureResolvers,
) {
    let center_x = read_canvas_shape_number(buf, i);
    let center_y = read_canvas_shape_number(buf, i + 1);
    let radius_x = read_canvas_shape_number(buf, i + 2).abs();
    let radius_y = read_canvas_shape_number(buf, i + 3).abs();
    context.move_to(center_x + radius_x, center_y);
    context.ellipse(
        center_x,
        center_y,
        radius_x,
        radius_y,
        0.0,
        0.0,
        PI * 2.0,
        false,
    );
    start_canvas_shape_subpath(state, center_x + radius_x, center_y);
}

// `endFill()`: flushes the pending path and stops filling.
fn draw_canvas_end_fill(
    context: &dyn Canvas2DContext,
    state: &mut CanvasShapeDrawState,
    _buf: &[ShapeCommandToken],
    _i: usize,
    _resolvers: &CanvasTextureResolvers,
) {
    if state.has_pending_path {
        flush_canvas_shape_path(context, state);
    }
    state.has_fill = false;
    state.fill_matrix = None;
    state.fill_matrix_inverse = None;
    state.bitmap_src = None;
}

// `lineGradientStyle(...)`: strokes with the gradient when it can be made; otherwise the stroke
// keeps its style.
fn draw_canvas_line_gradient_style(
    context: &dyn Canvas2DContext,
    state: &mut CanvasShapeDrawState,
    buf: &[ShapeCommandToken],
    i: usize,
    resolvers: &CanvasTextureResolvers,
) {
    let thickness = normalize_shape_stroke_width(read_canvas_shape_number(buf, i));
    let scale_mode = read_canvas_shape_string(buf, i + 9);
    let caps = read_canvas_shape_string(buf, i + 10);
    let joints = read_canvas_shape_string(buf, i + 11);
    let miter_limit = normalize_shape_stroke_miter_limit(read_canvas_shape_number(buf, i + 12));
    flush_canvas_shape_pending_path(context, state);
    state.has_stroke = thickness > 0.0;
    if state.has_stroke {
        state.stroke_width = thickness;
        state.line_scale_mode = match scale_mode {
            "horizontal" => LineScaleMode::Horizontal,
            "none" => LineScaleMode::None,
            "vertical" => LineScaleMode::Vertical,
            _ => LineScaleMode::Normal,
        };
        if let Some(style) = create_canvas_shape_gradient_style(context, buf, i + 1, resolvers) {
            state.stroke_style = style;
        } else {
            state.has_stroke = false;
        }
        context.set_line_cap(if caps == "none" { "butt" } else { caps });
        context.set_line_join(joints);
        context.set_miter_limit(miter_limit);
    }
}

// `lineStyle(thickness, color, pixelHinting, scaleMode, caps, joints, miterLimit)`. Nonpositive
// widths stroke at 1 and invalid miter limits take
// the canvas default 10, so one shape never inherits another's style from the context.
fn draw_canvas_line_style(
    context: &dyn Canvas2DContext,
    state: &mut CanvasShapeDrawState,
    buf: &[ShapeCommandToken],
    i: usize,
    _resolvers: &CanvasTextureResolvers,
) {
    let thickness = normalize_shape_stroke_width(read_canvas_shape_number(buf, i));
    let color = read_canvas_shape_number(buf, i + 1) as u32;
    let scale_mode = read_canvas_shape_string(buf, i + 3);
    let caps = read_canvas_shape_string(buf, i + 4);
    let joints = read_canvas_shape_string(buf, i + 5);
    let miter_limit = normalize_shape_stroke_miter_limit(read_canvas_shape_number(buf, i + 6));
    flush_canvas_shape_pending_path(context, state);
    state.has_stroke = thickness > 0.0;
    if state.has_stroke {
        state.stroke_width = thickness;
        state.line_scale_mode = match scale_mode {
            "horizontal" => LineScaleMode::Horizontal,
            "none" => LineScaleMode::None,
            "vertical" => LineScaleMode::Vertical,
            _ => LineScaleMode::Normal,
        };
        state.stroke_style = CanvasShapeStyle::Color(get_canvas_shape_rgba_string(color));
        context.set_line_cap(if caps == "none" { "butt" } else { caps });
        context.set_line_join(joints);
        context.set_miter_limit(miter_limit);
    }
}

// `lineTextureStyle(texture, matrix)`: strokes with a pattern over the texture's window when it
// resolves; otherwise the stroke keeps its style.
fn draw_canvas_line_texture_style(
    context: &dyn Canvas2DContext,
    state: &mut CanvasShapeDrawState,
    buf: &[ShapeCommandToken],
    i: usize,
    resolvers: &CanvasTextureResolvers,
) {
    let Some(texture) = read_canvas_shape_texture(buf, i) else {
        return;
    };
    if let Some(pattern) =
        create_canvas_bitmap_pattern(context, texture, resolvers, state.allow_smoothing)
    {
        state.stroke_style = CanvasShapeStyle::Pattern(pattern);
        state.has_stroke = true;
    }
}

pub(crate) fn draw_canvas_line_to(
    context: &dyn Canvas2DContext,
    state: &mut CanvasShapeDrawState,
    buf: &[ShapeCommandToken],
    i: usize,
    _resolvers: &CanvasTextureResolvers,
) {
    let x = read_canvas_shape_number(buf, i);
    let y = read_canvas_shape_number(buf, i + 1);
    ensure_canvas_shape_current_point(context, state);
    context.line_to(x, y);
    advance_canvas_shape_pen(state, x, y);
}

pub(crate) fn draw_canvas_move_to(
    context: &dyn Canvas2DContext,
    state: &mut CanvasShapeDrawState,
    buf: &[ShapeCommandToken],
    i: usize,
    _resolvers: &CanvasTextureResolvers,
) {
    let x = read_canvas_shape_number(buf, i);
    let y = read_canvas_shape_number(buf, i + 1);
    context.move_to(x, y);
    start_canvas_shape_subpath(state, x, y);
}

// `drawPath(commands, data, winding)`: the path verbs NO_OP 0, MOVE_TO 1, LINE_TO 2,
// QUADRATIC_CURVE_TO 3, WIDE_MOVE_TO 4, WIDE_LINE_TO 5, CUBIC_CURVE_TO 6 and CLOSE 7 over the data.
// The winding sets the fill rule for the rest of the stream. An unknown verb consumes nothing.
fn draw_canvas_path(
    context: &dyn Canvas2DContext,
    state: &mut CanvasShapeDrawState,
    buf: &[ShapeCommandToken],
    i: usize,
    _resolvers: &CanvasTextureResolvers,
) {
    let verbs = read_canvas_shape_numbers(buf, i);
    let data = read_canvas_shape_numbers(buf, i + 1);
    state.winding_rule = match read_canvas_shape_string(buf, i + 2) {
        "nonZero" => "nonzero".to_string(),
        _ => "evenodd".to_string(),
    };
    let at = |index: usize| -> f64 { data.get(index).copied().unwrap_or(f64::NAN) };
    let mut d = 0;
    for verb in verbs {
        match *verb as i64 {
            1 => {
                context.move_to(at(d), at(d + 1));
                start_canvas_shape_subpath(state, at(d), at(d + 1));
                d += 2;
            }
            2 => {
                ensure_canvas_shape_current_point(context, state);
                context.line_to(at(d), at(d + 1));
                advance_canvas_shape_pen(state, at(d), at(d + 1));
                d += 2;
            }
            3 => {
                ensure_canvas_shape_current_point(context, state);
                context.quadratic_curve_to(at(d), at(d + 1), at(d + 2), at(d + 3));
                advance_canvas_shape_pen(state, at(d + 2), at(d + 3));
                d += 4;
            }
            4 => {
                context.move_to(at(d + 2), at(d + 3));
                start_canvas_shape_subpath(state, at(d + 2), at(d + 3));
                d += 4;
            }
            5 => {
                ensure_canvas_shape_current_point(context, state);
                context.line_to(at(d + 2), at(d + 3));
                advance_canvas_shape_pen(state, at(d + 2), at(d + 3));
                d += 4;
            }
            6 => {
                ensure_canvas_shape_current_point(context, state);
                let [x1, y1, x2, y2, x, y] = std::array::from_fn(|k| at(d + k));
                context.bezier_curve_to(x1, y1, x2, y2, x, y);
                advance_canvas_shape_pen(state, x, y);
                d += 6;
            }
            7 => {
                // CLOSE consumes no operands. Without it a closed stroke loses its closing segment.
                context.close_path();
                state.current_x = state.subpath_start_x;
                state.current_y = state.subpath_start_y;
            }
            _ => {}
        }
    }
}

fn draw_canvas_quadratic_curve_to(
    context: &dyn Canvas2DContext,
    state: &mut CanvasShapeDrawState,
    buf: &[ShapeCommandToken],
    i: usize,
    _resolvers: &CanvasTextureResolvers,
) {
    let [control_x, control_y, x, y] =
        std::array::from_fn(|k| read_canvas_shape_number(buf, i + k));
    ensure_canvas_shape_current_point(context, state);
    context.quadratic_curve_to(control_x, control_y, x, y);
    advance_canvas_shape_pen(state, x, y);
}

// Under a texture fill whose matrix only scales and moves, a rectangle that maps inside the
// texture's view copies the texture with one `drawImage` instead of filling a path.
fn draw_canvas_rectangle(
    context: &dyn Canvas2DContext,
    state: &mut CanvasShapeDrawState,
    buf: &[ShapeCommandToken],
    i: usize,
    _resolvers: &CanvasTextureResolvers,
) {
    let [x, y, width, height] = std::array::from_fn(|k| read_canvas_shape_number(buf, i + k));
    if let Some(source) = state.bitmap_src.clone() {
        let mut window = Some([x, y, x + width, y + height]);
        if let (Some(m), Some(inv)) = (&state.fill_matrix, &state.fill_matrix_inverse) {
            window = match m.b == 0.0 && m.c == 0.0 {
                true => Some([
                    inv.a * x + inv.c * y + inv.tx,
                    inv.b * x + inv.d * y + inv.ty,
                    inv.a * (x + width) + inv.c * (y + height) + inv.tx,
                    inv.b * (x + width) + inv.d * (y + height) + inv.ty,
                ]),
                false => None,
            };
        }
        // A negative drawImage extent grows the crop backward without mirroring its pixels.
        // The pattern path applies the authored transform for mirrored fills.
        if let Some([left, top, right, bottom]) = window
            && left >= 0.0
            && top >= 0.0
            && right > left
            && bottom > top
            && right <= state.bitmap_w
            && bottom <= state.bitmap_h
        {
            flush_canvas_shape_pending_path(context, state);
            let (sw, sh) = (right - left, bottom - top);
            context.draw_image_region(&source, left, top, sw, sh, x, y, width, height);
            return;
        }
    }
    context.rect(x, y, width, height);
    start_canvas_shape_subpath(state, x, y);
}

// A canvas takes signed rectangle extents but only a non-negative radius, so the authored radius
// clamps to half of each absolute edge.
fn draw_canvas_rounded_rectangle(
    context: &dyn Canvas2DContext,
    state: &mut CanvasShapeDrawState,
    buf: &[ShapeCommandToken],
    i: usize,
    _resolvers: &CanvasTextureResolvers,
) {
    let [x, y, width, height, authored] =
        std::array::from_fn(|k| read_canvas_shape_number(buf, i + k));
    let radius = authored
        .min(width.abs() / 2.0)
        .min(height.abs() / 2.0)
        .max(0.0);
    context.round_rect(x, y, width, height, radius);
    start_canvas_shape_subpath(state, x + radius, y);
}

// A segment with no current point starts from the origin, as Flash's pen does.
fn ensure_canvas_shape_current_point(
    context: &dyn Canvas2DContext,
    state: &mut CanvasShapeDrawState,
) {
    if !state.has_current_point {
        context.move_to(0.0, 0.0);
        state.has_current_point = true;
    }
}

// A style change paints the path built so far with the previous styles.
fn flush_canvas_shape_pending_path(
    context: &dyn Canvas2DContext,
    state: &mut CanvasShapeDrawState,
) {
    if state.has_pending_path && (state.has_fill || state.has_stroke) {
        flush_canvas_shape_path(context, state);
    }
}

// True when the matrix maps every circle to a circle: its columns are orthogonal and equally long,
// as under uniform scale, rotation and reflection. The tolerance is relative to the squared scale.
fn is_matrix_conformal(m: &Matrix) -> bool {
    let ab = m.a * m.a + m.b * m.b;
    let cd = m.c * m.c + m.d * m.d;
    let tolerance = 1e-9 * ab.max(cd);
    return (ab - cd).abs() <= tolerance && (m.a * m.c + m.b * m.d).abs() <= tolerance;
}

fn read_canvas_shape_matrix(buf: &[ShapeCommandToken], index: usize) -> Option<&Matrix> {
    return match buf.get(index) {
        Some(ShapeCommandToken::Matrix(matrix)) => Some(matrix),
        _ => None,
    };
}

// A numeric argument; any other token reads as NaN, which the canvas then ignores.
fn read_canvas_shape_number(buf: &[ShapeCommandToken], index: usize) -> f64 {
    return match buf.get(index) {
        Some(ShapeCommandToken::Number(value)) => *value,
        _ => f64::NAN,
    };
}

fn read_canvas_shape_numbers(buf: &[ShapeCommandToken], index: usize) -> &[f64] {
    return match buf.get(index) {
        Some(ShapeCommandToken::Numbers(numbers)) => &numbers.values,
        _ => &[],
    };
}

fn read_canvas_shape_string(buf: &[ShapeCommandToken], index: usize) -> &str {
    return match buf.get(index) {
        Some(ShapeCommandToken::String(value)) => value,
        _ => "",
    };
}

fn read_canvas_shape_texture(
    buf: &[ShapeCommandToken],
    index: usize,
) -> Option<&Ref<flight_texture::Texture>> {
    return match buf.get(index) {
        Some(ShapeCommandToken::Texture(texture)) => Some(texture),
        _ => None,
    };
}

fn start_canvas_shape_subpath(state: &mut CanvasShapeDrawState, x: f64, y: f64) {
    state.current_x = x;
    state.current_y = y;
    state.subpath_start_x = x;
    state.subpath_start_y = y;
    state.has_pending_path = true;
    state.has_current_point = true;
}
