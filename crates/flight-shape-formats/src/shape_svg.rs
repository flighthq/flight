//! flight-compiler: target-native

//! Whole-shape SVG markup (TS `shapeSvg.ts`).

// flight-lint: allow-file(f64) D1: shape command coordinates and SVG numbers are the TS Number lane the command stream carries

use flight_path::{Path, PathCommand, PathWinding, create_path};
use flight_path_formats::{SvgPathDataFormatOptions, format_svg_number, format_svg_path_data};
use flight_shape::contract::{
    Shape, ShapeCommandToken, ShapeGeometryEnd, append_shape_geometry_command,
    normalize_shape_stroke_width, write_shape_geometry_command_end,
};

use crate::types::{ShapeSvgExplanation, ShapeSvgFormatOptions};

struct SvgSpan {
    paint: String,
    path: Path,
}

struct SvgWriter {
    defs: Vec<String>,
    elements: Vec<String>,
    gradient_count: u32,
    id_prefix: String,
    max_x: f64,
    max_y: f64,
    min_x: f64,
    min_y: f64,
    precision: Option<f64>,
    stroke_padding: f64,
}

fn create_span(paint: String) -> SvgSpan {
    return SvgSpan {
        paint,
        path: create_path(Some(PathWinding::NonZero)),
    };
}

/// The commands of `shape` that `format_shape_svg` leaves out, because SVG markup cannot carry them
/// without embedding image data: texture fills and strokes, and `drawTriangles` (TS
/// `explainShapeSvg`). Each name is listed once, in order of first use.
pub fn explain_shape_svg(shape: &Shape) -> ShapeSvgExplanation {
    let mut unsupported: Vec<String> = Vec::new();
    let commands = &shape.data.commands;
    let mut index = 0;
    while index < commands.len() {
        let name = commands[index].as_str().unwrap_or("");
        if UNSUPPORTED_COMMANDS.contains(&name) && !unsupported.iter().any(|seen| seen == name) {
            unsupported.push(name.to_string());
        }
        index += 2 + commands[index + 1].as_number().unwrap_or(0.0) as usize;
    }
    return ShapeSvgExplanation { unsupported };
}

fn flush_span(writer: &mut SvgWriter, span: Option<SvgSpan>) {
    let Some(span) = span else {
        return;
    };
    if span.path.commands.is_empty() {
        return;
    }
    for point in span.path.data.chunks_exact(2) {
        writer.min_x = writer.min_x.min(point[0]);
        writer.max_x = writer.max_x.max(point[0]);
        writer.min_y = writer.min_y.min(point[1]);
        writer.max_y = writer.max_y.max(point[1]);
    }
    let d = format_svg_path_data(
        &span.path,
        Some(&SvgPathDataFormatOptions {
            precision: writer.precision,
        }),
    );
    let rule = if span.path.winding == PathWinding::EvenOdd {
        " fill-rule=\"evenodd\""
    } else {
        ""
    };
    writer
        .elements
        .push(format!("<path d=\"{}\"{}{}/>", d, span.paint, rule));
}

fn format_color(color: u32) -> String {
    return format!("#{:06x}", (color >> 8) & 0xffffff);
}

// Alpha as an opacity, to four decimals: one byte step is about 0.0039, so four keep every step
// distinct.
fn format_opacity(color: u32) -> String {
    return format_svg_number(f64::from(color & 0xff) / 255.0, Some(4.0));
}

/// Formats a whole shape as standalone SVG markup (TS `formatShapeSvg`): one `<path>` per fill
/// span and per stroke span in the order they complete, with solid and gradient paints. Colours
/// are packed `0xRRGGBBAA`, written as a `#rrggbb` colour plus an opacity when alpha is below
/// `0xff`. Gradients become `userSpaceOnUse` definitions over the same ±819.2 gradient box the
/// renderers use, transformed by the command's matrix. The root's viewBox (and width and height)
/// encloses every path point and control point, padded by half the widest stroke. Texture paints
/// and `drawTriangles` are left out; `explain_shape_svg` names them.
pub fn format_shape_svg(shape: &Shape, options: Option<&ShapeSvgFormatOptions>) -> String {
    let mut writer = SvgWriter {
        defs: Vec::new(),
        elements: Vec::new(),
        gradient_count: 0,
        id_prefix: options
            .and_then(|options| options.id_prefix.clone())
            .unwrap_or_else(|| "shape-gradient-".to_string()),
        max_x: f64::NEG_INFINITY,
        max_y: f64::NEG_INFINITY,
        min_x: f64::INFINITY,
        min_y: f64::INFINITY,
        precision: options.and_then(|options| options.precision),
        stroke_padding: 0.0,
    };
    let commands = &shape.data.commands;
    let mut fill: Option<SvgSpan> = None;
    let mut stroke: Option<SvgSpan> = None;
    let mut pen = ShapeGeometryEnd { x: 0.0, y: 0.0 };
    let mut end = ShapeGeometryEnd { x: 0.0, y: 0.0 };
    let mut index = 0;
    while index < commands.len() {
        let name = commands[index].as_str().unwrap_or("");
        let a = index + 2;
        index = a + commands[index + 1].as_number().unwrap_or(0.0) as usize;
        match name {
            "beginFill" => {
                flush_span(&mut writer, fill.take());
                fill = Some(create_span(write_solid_paint(number(commands, a), "fill")));
            }
            "beginGradientFill" => {
                flush_span(&mut writer, fill.take());
                fill = Some(create_span(write_gradient_paint(
                    &mut writer,
                    commands,
                    a,
                    "fill",
                )));
            }
            "beginTextureFill" | "endFill" => flush_span(&mut writer, fill.take()),
            "lineStyle" => {
                flush_span(&mut writer, stroke.take());
                let paint = write_solid_paint(number(commands, a + 1), "stroke")
                    + &write_stroke_attributes(&mut writer, commands, a, a + 2);
                stroke = Some(create_span(paint));
            }
            "lineGradientStyle" => {
                flush_span(&mut writer, stroke.take());
                let paint = write_gradient_paint(&mut writer, commands, a + 1, "stroke")
                    + &write_stroke_attributes(&mut writer, commands, a, a + 8);
                stroke = Some(create_span(paint));
            }
            "lineTextureStyle" | "endStroke" => flush_span(&mut writer, stroke.take()),
            _ => {
                if let Some(span) = fill.as_mut() {
                    // SVG path data starts with a move; a fill span opened by a line or curve starts
                    // from the pen.
                    if span.path.commands.is_empty() && PEN_RELATIVE_COMMANDS.contains(&name) {
                        span.path.commands.push(PathCommand::MOVE_TO as u8);
                        span.path.data.extend_from_slice(&[pen.x, pen.y]);
                    }
                    append_shape_geometry_command(&mut span.path, name, commands, a);
                }
                if let Some(span) = stroke.as_mut() {
                    if GEOMETRY_COMMANDS.contains(&name) {
                        // A stroke span whose first geometry is not a moveTo starts from the pen, as
                        // on Canvas.
                        if span.path.commands.is_empty() && name != "moveTo" {
                            span.path.commands.push(PathCommand::MOVE_TO as u8);
                            span.path.data.extend_from_slice(&[pen.x, pen.y]);
                        }
                        append_shape_geometry_command(&mut span.path, name, commands, a);
                    }
                }
                if write_shape_geometry_command_end(&mut end, pen.x, pen.y, name, commands, a) {
                    pen.x = end.x;
                    pen.y = end.y;
                }
            }
        }
    }
    flush_span(&mut writer, fill.take());
    flush_span(&mut writer, stroke.take());

    let pad = writer.stroke_padding;
    let empty = writer.min_x > writer.max_x;
    let (x, y, width, height) = if empty {
        (0.0, 0.0, 0.0, 0.0)
    } else {
        (
            writer.min_x - pad,
            writer.min_y - pad,
            writer.max_x - writer.min_x + 2.0 * pad,
            writer.max_y - writer.min_y + 2.0 * pad,
        )
    };
    let p = writer.precision;
    let mut out = format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"{} {} {} {}\" width=\"{}\" height=\"{}\">",
        format_svg_number(x, p),
        format_svg_number(y, p),
        format_svg_number(width, p),
        format_svg_number(height, p),
        format_svg_number(width, p),
        format_svg_number(height, p)
    );
    if !writer.defs.is_empty() {
        out += &format!("<defs>{}</defs>", writer.defs.join(""));
    }
    return out + &writer.elements.join("") + "</svg>";
}

fn number(commands: &[ShapeCommandToken], index: usize) -> u32 {
    return commands
        .get(index)
        .and_then(|token| token.as_number())
        .unwrap_or(0.0) as u32;
}

// Writes a gradient definition from the command arguments starting at its gradient type, and
// returns the attribute that paints with it.
fn write_gradient_paint(
    writer: &mut SvgWriter,
    commands: &[ShapeCommandToken],
    a: usize,
    attribute: &str,
) -> String {
    let text = |index: usize| {
        commands
            .get(index)
            .and_then(|token| token.as_str())
            .unwrap_or("")
    };
    let radial = text(a) == "radial";
    let empty: Vec<f64> = Vec::new();
    let colors = commands[a + 1].as_numbers().unwrap_or(&empty);
    let ratios = commands[a + 2].as_numbers().unwrap_or(&empty);
    let matrix = commands[a + 3].as_matrix();
    let spread = text(a + 4);
    let interpolation = text(a + 5);
    let focal = commands[a + 6].as_number().unwrap_or(0.0).clamp(-1.0, 1.0);
    let p = writer.precision;
    let id = format!("{}{}", writer.id_prefix, writer.gradient_count);
    writer.gradient_count += 1;
    let mut element = if radial {
        format!(
            "<radialGradient id=\"{}\" gradientUnits=\"userSpaceOnUse\" cx=\"0\" cy=\"0\" r=\"{}\" fx=\"{}\" fy=\"0\"",
            id,
            format_svg_number(GRADIENT_HALF, None),
            format_svg_number(focal * GRADIENT_HALF, p)
        )
    } else {
        format!(
            "<linearGradient id=\"{}\" gradientUnits=\"userSpaceOnUse\" x1=\"{}\" y1=\"0\" x2=\"{}\" y2=\"0\"",
            id,
            format_svg_number(-GRADIENT_HALF, None),
            format_svg_number(GRADIENT_HALF, None)
        )
    };
    if let Some(m) = matrix {
        let values: Vec<String> = [m.a, m.b, m.c, m.d, m.tx, m.ty]
            .iter()
            .map(|value| format_svg_number(*value, p))
            .collect();
        element += &format!(" gradientTransform=\"matrix({})\"", values.join(" "));
    }
    if spread == "reflect" || spread == "repeat" {
        element += &format!(" spreadMethod=\"{}\"", spread);
    }
    if interpolation == "linearRGB" {
        element += " color-interpolation=\"linearRGB\"";
    }
    element += ">";
    for (index, color) in colors.iter().enumerate() {
        let color = *color as u32;
        let ratio = ratios.get(index).copied().unwrap_or(0.0);
        let offset = (ratio / 255.0).clamp(0.0, 1.0);
        element += &format!(
            "<stop offset=\"{}\" stop-color=\"{}\"",
            format_svg_number(offset, p),
            format_color(color)
        );
        if color & 0xff != 0xff {
            element += &format!(" stop-opacity=\"{}\"", format_opacity(color));
        }
        element += "/>";
    }
    element += if radial {
        "</radialGradient>"
    } else {
        "</linearGradient>"
    };
    writer.defs.push(element);
    let fill = if attribute == "stroke" {
        " fill=\"none\""
    } else {
        ""
    };
    return format!(" {}=\"url(#{})\"{}", attribute, id, fill);
}

fn write_solid_paint(color: u32, attribute: &str) -> String {
    let mut out = format!(" {}=\"{}\"", attribute, format_color(color));
    if color & 0xff != 0xff {
        out += &format!(" {}-opacity=\"{}\"", attribute, format_opacity(color));
    }
    if attribute == "stroke" {
        out += " fill=\"none\"";
    }
    return out;
}

// Stroke width from the thickness at `thickness`, and the line options (pixel hinting, scale mode,
// caps, joints, miter limit) from `options` on.
fn write_stroke_attributes(
    writer: &mut SvgWriter,
    commands: &[ShapeCommandToken],
    thickness: usize,
    options: usize,
) -> String {
    let text = |index: usize| {
        commands
            .get(index)
            .and_then(|token| token.as_str())
            .unwrap_or("")
    };
    let width = normalize_shape_stroke_width(commands[thickness].as_number().unwrap_or(0.0));
    writer.stroke_padding = writer.stroke_padding.max(width / 2.0);
    let caps = text(options + 2);
    let joints = text(options + 3);
    let miter_limit = commands[options + 4].as_number().unwrap_or(3.0);
    let mut out = format!(
        " stroke-width=\"{}\" stroke-linecap=\"{}\" stroke-linejoin=\"{}\"",
        format_svg_number(width, writer.precision),
        if caps == "none" { "butt" } else { caps },
        joints
    );
    if joints == "miter" {
        out += &format!(
            " stroke-miterlimit=\"{}\"",
            format_svg_number(miter_limit, writer.precision)
        );
    }
    if text(options + 1) == "none" {
        out += " vector-effect=\"non-scaling-stroke\"";
    }
    return out;
}

const GEOMETRY_COMMANDS: [&str; 9] = [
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

// The gradient box the renderers map a gradient matrix onto, ±819.2 units each way.
const GRADIENT_HALF: f64 = 819.2;

const PEN_RELATIVE_COMMANDS: [&str; 3] = ["cubicCurveTo", "lineTo", "quadraticCurveTo"];

const UNSUPPORTED_COMMANDS: [&str; 3] = ["beginTextureFill", "drawTriangles", "lineTextureStyle"];
