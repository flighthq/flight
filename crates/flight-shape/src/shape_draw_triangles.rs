//! flight-compiler: target-native

//! The opt-in read path for the condensed `drawTriangles` command (TS `shapeDrawTriangles.ts`). The
//! command stays stored as recorded; nothing in the standard pipeline reads it. A caller that wants
//! triangles drawn registers this module's pieces with the registries every reader already consults:
//! `register_shape_draw_triangles` covers bounds and nine-slice, the canvas command
//! `canvas_draw_triangles` covers Canvas and, through the shape rasterizer, GL and WebGPU, and
//! `register_shape_draw_triangles_hit_test` covers precise hit testing. The GPU mesh lane never
//! tessellates triangles: `has_non_solid_shape_fill` routes any shape carrying them to the rasterizer.
//!
//! Reading expands the entry into ordinary commands. Each surviving triangle is a distinct fill in draw
//! order — the active fill opened again, then a closed three-point path — so overlapping triangles
//! composite one over another (alpha accumulates) and opposite windings never cancel. A textured
//! triangle (UV data under an active texture fill) opens a texture fill of the same texture whose
//! matrix maps its UVs affinely onto its corners; the third component of uvt triples is ignored, so
//! there is no perspective correction. The caller's fill is opened again after the list.
//!
//! A triangle is dropped when it has no area, a non-finite corner, or an index that is not an integer
//! naming a vertex; a trailing partial triple is ignored. `Positive` culling drops triangles whose
//! signed area in y-down local space is positive (clockwise as drawn) and `Negative` drops the rest.
//!
//! Separate fills make overlap and winding exact, at two visible costs: each triangle is antialiased
//! on its own, so edges shared by adjacent triangles can show hairline cracks, and an active line style
//! strokes every triangle, so shared edges are stroked twice. A dense or per-frame mesh draws faster,
//! and seamlessly, as a quad batch, a 2D mesh, or through the renderer's custom-draw bracket.

// flight-lint: allow-file(contract-vocabulary) D16 open shape family: the bounds contribution draws into the ShapeBoundsContext trait object, as every shape bounds handler does
// flight-lint: allow-file(f64) D1: vertices, indices and UVs are JS numbers in the f64 command lane

use std::sync::Arc;

use flight_entity::Ref;
use flight_geometry::{Matrix, Vector2, create_matrix, create_vector2};
use flight_texture::contract::{Texture, get_texture_view_size};

use crate::scale9_shape_commands::register_scale9_shape_command;
use crate::shape_bounds_registry::register_shape_bounds_command;
use crate::types::*;

/// Appends the ordinary commands one condensed `drawTriangles` entry reads as (TS
/// `expandShapeDrawTriangles`). `argument_index` is the entry's first argument (the vertices) in
/// `commands`; the fill active there is read from the commands before it.
pub fn expand_shape_draw_triangles(
    out: &mut Vec<ShapeCommandToken>,
    commands: &[ShapeCommandToken],
    argument_index: usize,
) {
    let fill: Vec<ShapeCommandToken> =
        match find_active_shape_fill(commands, argument_index.saturating_sub(2)) {
            Some(at) => get_shape_command_tokens(commands, at).to_vec(),
            None => Vec::new(),
        };
    let texture = match fill.first().and_then(ShapeCommandToken::as_str) {
        Some("beginTextureFill") => match fill.get(2) {
            Some(ShapeCommandToken::Texture(texture)) => Some(texture.clone()),
            _ => None,
        },
        _ => None,
    };
    for_each_shape_draw_triangle(
        commands,
        argument_index,
        texture.as_ref(),
        &mut |corners, matrix| {
            match (matrix, &texture) {
                (Some(matrix), Some(texture)) => {
                    out.push(string("beginTextureFill"));
                    out.push(number(2.0));
                    out.push(ShapeCommandToken::Texture(texture.clone()));
                    out.push(ShapeCommandToken::Matrix(matrix));
                }
                _ => out.extend_from_slice(&fill),
            }
            let [x0, y0, x1, y1, x2, y2] = corners;
            for (key, x, y) in [
                ("moveTo", x0, y0),
                ("lineTo", x1, y1),
                ("lineTo", x2, y2),
                ("lineTo", x0, y0),
            ] {
                out.push(string(key));
                out.push(number(2.0));
                out.push(number(x));
                out.push(number(y));
            }
        },
    );
    out.extend_from_slice(&fill);
}

/// Rewrites every condensed `drawTriangles` entry in `source` into the ordinary commands it reads as
/// (TS `expandShapeDrawTrianglesCommands`), for readers that take a whole stream such as
/// fill-region resolution behind a precise hit test.
pub fn expand_shape_draw_triangles_commands(
    out: &mut Vec<ShapeCommandToken>,
    source: &[ShapeCommandToken],
) {
    let mut expanded = Vec::with_capacity(source.len());
    let mut index = 0;
    while index + 1 < source.len() {
        let end = index + 2 + source[index + 1].as_number().unwrap_or(0.0) as usize;
        if source[index].as_str() == Some("drawTriangles") {
            expand_shape_draw_triangles(&mut expanded, source, index + 2);
        } else {
            expanded.extend_from_slice(&source[index..end.min(source.len())]);
        }
        index = end;
    }
    *out = expanded;
}

// The position of the fill command active at `before`, or `None` when no fill is open.
fn find_active_shape_fill(commands: &[ShapeCommandToken], before: usize) -> Option<usize> {
    let mut at = None;
    let mut index = 0;
    while index < before && index + 1 < commands.len() {
        match commands[index].as_str() {
            Some("beginFill" | "beginGradientFill" | "beginTextureFill") => at = Some(index),
            Some("endFill") => at = None,
            _ => {}
        }
        index += 2 + commands[index + 1].as_number().unwrap_or(0.0) as usize;
    }
    return at;
}

// Calls `visit` for each surviving triangle of the entry whose first argument is at
// `argument_index`, with its corners in clockwise order and, when `texture` is given and the entry
// carries UVs, the matrix mapping its UVs onto those corners. A textured triangle whose UVs or texture
// view have no area is skipped.
fn for_each_shape_draw_triangle(
    commands: &[ShapeCommandToken],
    argument_index: usize,
    texture: Option<&Ref<Texture>>,
    visit: &mut dyn FnMut([f64; 6], Option<Matrix>),
) {
    let empty = Vec::new();
    let vertices = commands
        .get(argument_index)
        .and_then(ShapeCommandToken::as_numbers)
        .unwrap_or(&empty);
    let indices = commands
        .get(argument_index + 1)
        .and_then(ShapeCommandToken::as_numbers);
    let uvt_data = commands
        .get(argument_index + 2)
        .and_then(ShapeCommandToken::as_numbers);
    let culling = commands
        .get(argument_index + 3)
        .and_then(ShapeCommandToken::as_str);
    let vertex_count = vertices.len() / 2;
    let triangle_count = indices.map_or(vertex_count, Vec::len) / 3;
    let uv_stride = match uvt_data {
        Some(uvt) if vertex_count > 0 && uvt.len() >= vertex_count * 3 => 3,
        _ => 2,
    };
    let mut view_size = create_vector2(0.0, 0.0);
    let textured = match (texture, uvt_data) {
        (Some(texture), Some(_)) => {
            get_texture_view_size(&mut view_size, &*texture.read().unwrap());
            true
        }
        _ => false,
    };

    for triangle in 0..triangle_count {
        let corner = |offset: usize| match indices {
            Some(values) => get_triangle_vertex_index(values[triangle * 3 + offset], vertex_count),
            None => Some(triangle * 3 + offset),
        };
        let (Some(i0), Some(mut i1), Some(mut i2)) = (corner(0), corner(1), corner(2)) else {
            continue;
        };
        let area = (vertices[i1 * 2] - vertices[i0 * 2])
            * (vertices[i2 * 2 + 1] - vertices[i0 * 2 + 1])
            - (vertices[i2 * 2] - vertices[i0 * 2]) * (vertices[i1 * 2 + 1] - vertices[i0 * 2 + 1]);
        // A non-finite corner makes the area non-finite, so it is dropped with the flat triangles.
        if area == 0.0 || !area.is_finite() {
            continue;
        }
        let culled = match culling {
            Some("positive") => area > 0.0,
            Some("negative") => area < 0.0,
            _ => false,
        };
        if culled {
            continue;
        }
        if area < 0.0 {
            std::mem::swap(&mut i1, &mut i2);
        }
        let mut matrix = None;
        if textured {
            matrix = solve_triangle_texture_matrix(
                vertices,
                uvt_data.unwrap(),
                uv_stride,
                [i0, i1, i2],
                &view_size,
            );
            if matrix.is_none() {
                continue;
            }
        }
        visit(
            [
                vertices[i0 * 2],
                vertices[i0 * 2 + 1],
                vertices[i1 * 2],
                vertices[i1 * 2 + 1],
                vertices[i2 * 2],
                vertices[i2 * 2 + 1],
            ],
            matrix,
        );
    }
}

fn get_shape_command_tokens(commands: &[ShapeCommandToken], at: usize) -> &[ShapeCommandToken] {
    let end = at + 2 + commands[at + 1].as_number().unwrap_or(0.0) as usize;
    return &commands[at..end.min(commands.len())];
}

// An index naming a vertex: an integer in `0..vertex_count`, or `None`.
fn get_triangle_vertex_index(index: f64, vertex_count: usize) -> Option<usize> {
    if index.fract() != 0.0 || index < 0.0 || index >= vertex_count as f64 {
        return None;
    }
    return Some(index as usize);
}

/// Remaps a condensed `drawTriangles` entry's vertices through a nine-slice mapper (TS
/// `mapScale9ShapeDrawTriangles`); indices and UVs keep their values.
pub fn map_scale9_shape_draw_triangles(
    out: &mut [ShapeCommandToken],
    argument_index: usize,
    mapper: &ShapeScale9Mapper,
) {
    let Some(vertices) = out
        .get(argument_index)
        .and_then(ShapeCommandToken::as_numbers)
    else {
        return;
    };
    let mut mapped = vertices.clone();
    for pair in mapped.chunks_exact_mut(2) {
        pair[0] = (mapper.map_x)(pair[0]);
        pair[1] = (mapper.map_y)(pair[1]);
    }
    out[argument_index] = ShapeCommandToken::Numbers(ShapeCommandNumbers { values: mapped });
}

/// Registers the triangle read path with the backend-neutral registries of `state`: bounds, and
/// nine-slice remapping (TS `registerShapeDrawTriangles`).
// flight-lint: allow(conform-params) D5: the caller-owned registry is an explicit parameter
pub fn register_shape_draw_triangles(state: &ShapeBoundsStateRef) {
    register_shape_bounds_command(state, shape_draw_triangles_bounds_command());
    register_scale9_shape_command(
        state,
        "drawTriangles",
        Arc::new(map_scale9_shape_draw_triangles),
    );
}

/// The triangle read path's bounds contribution in both modes (TS `shapeBoundsDrawTriangles`): each
/// surviving triangle traced as its own closed path.
pub fn shape_bounds_draw_triangles(
    context: &mut dyn ShapeBoundsContext,
    command: &dyn ShapeCommandArgumentCursor,
) {
    let mut args = vec![string("drawTriangles"), number(4.0)];
    for index in 0..4 {
        args.push(
            command
                .get_argument(index)
                .cloned()
                .unwrap_or(ShapeCommandToken::Null),
        );
    }
    for_each_shape_draw_triangle(&args, 2, None, &mut |corners, _| {
        let [x0, y0, x1, y1, x2, y2] = corners;
        context.move_to(x0, y0);
        context.line_to(x1, y1);
        context.line_to(x2, y2);
        context.close_path();
        context.flush_path();
    });
}

/// The bounds contribution of the triangle read path: the surviving triangles' outlines (TS
/// `shapeDrawTrianglesBoundsCommand`).
// flight-lint: allow(conform-extra) TS exports a frozen const record; the native handlers are shared Arcs, so the record is built on demand
pub fn shape_draw_triangles_bounds_command() -> ShapeBoundsCommand {
    let handler: ShapeBoundsCommandHandler = Arc::new(shape_bounds_draw_triangles);
    return ShapeBoundsCommand {
        fill_bounds: Some(handler.clone()),
        key: "drawTriangles".to_string(),
        stroke_bounds: Some(handler),
    };
}

// The affine matrix taking each corner's texture-view pixel `(u * width, v * height)` to the corner,
// or `None` when those three pixels have no area. Adding zero folds a negative zero into zero, so an
// exact mapping reads as the plain matrix it is.
fn solve_triangle_texture_matrix(
    vertices: &[f64],
    uvt: &[f64],
    uv_stride: usize,
    corners: [usize; 3],
    view_size: &Vector2,
) -> Option<Matrix> {
    let [i0, i1, i2] = corners;
    let pixel = |vertex: usize| {
        let u = uvt.get(vertex * uv_stride).copied().unwrap_or(f64::NAN);
        let v = uvt.get(vertex * uv_stride + 1).copied().unwrap_or(f64::NAN);
        return (u * view_size.x, v * view_size.y);
    };
    let (px, py) = pixel(i0);
    let (p1x, p1y) = (pixel(i1).0 - px, pixel(i1).1 - py);
    let (p2x, p2y) = (pixel(i2).0 - px, pixel(i2).1 - py);
    let det = p1x * p2y - p2x * p1y;
    if det == 0.0 || !det.is_finite() {
        return None;
    }
    let (qx, qy) = (vertices[i0 * 2], vertices[i0 * 2 + 1]);
    let (q1x, q1y) = (vertices[i1 * 2] - qx, vertices[i1 * 2 + 1] - qy);
    let (q2x, q2y) = (vertices[i2 * 2] - qx, vertices[i2 * 2 + 1] - qy);
    let a = (q1x * p2y - q2x * p1y) / det;
    let c = (q2x * p1x - q1x * p2x) / det;
    let b = (q1y * p2y - q2y * p1y) / det;
    let d = (q2y * p1x - q1y * p2x) / det;
    return Some(create_matrix(
        a + 0.0,
        b + 0.0,
        c + 0.0,
        d + 0.0,
        qx - (a * px + c * py) + 0.0,
        qy - (b * px + d * py) + 0.0,
    ));
}
