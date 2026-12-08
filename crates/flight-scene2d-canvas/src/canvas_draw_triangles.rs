//! flight-compiler: target-native

//! The canvas read path for the condensed `drawTriangles` command (TS `canvasDrawTriangles.ts`),
//! opt-in: register it beside the vector commands on any state whose shapes carry triangles. That one
//! registration also draws them on GL and WebGPU, which rasterize shapes through the canvas command
//! set lent to them. Each surviving triangle is a separate fill in draw order (see
//! `expand_shape_draw_triangles` for the antialiasing cracks and doubled strokes that follow from
//! that); the expansion replays through the standard fill and path handlers.

// flight-lint: allow-file(contract-vocabulary) D17 the command replays into the host Canvas 2D context trait object

use flight_host::Canvas2DContext;
use flight_shape::ShapeCommandToken;
use flight_shape::contract::expand_shape_draw_triangles;

use crate::canvas_shape_commands::{
    draw_canvas_begin_fill, draw_canvas_begin_gradient_fill, draw_canvas_begin_texture_fill,
    draw_canvas_line_to, draw_canvas_move_to,
};
use crate::types::{
    CanvasShapeCommand, CanvasShapeDrawState, CanvasShapeHandler, CanvasTextureResolvers,
};

/// The `drawTriangles` canvas command (TS `canvasDrawTriangles`). Its bounds contribution is
/// registered separately, through `register_shape_draw_triangles`.
// flight-lint: allow(conform-extra) TS exports a frozen const command record; the native command carries an owned key, so it is built on demand
pub fn canvas_draw_triangles() -> CanvasShapeCommand {
    return CanvasShapeCommand {
        draw: draw_canvas_triangles,
        key: "drawTriangles".to_string(),
    };
}

fn draw_canvas_triangles(
    context: &dyn Canvas2DContext,
    state: &mut CanvasShapeDrawState,
    buf: &[ShapeCommandToken],
    i: usize,
    resolvers: &CanvasTextureResolvers,
) {
    let mut expanded = Vec::new();
    expand_shape_draw_triangles(&mut expanded, buf, i);
    let mut index = 0;
    while index + 1 < expanded.len() {
        let handler: Option<CanvasShapeHandler> = match expanded[index].as_str() {
            Some("beginFill") => Some(draw_canvas_begin_fill),
            Some("beginGradientFill") => Some(draw_canvas_begin_gradient_fill),
            Some("beginTextureFill") => Some(draw_canvas_begin_texture_fill),
            Some("lineTo") => Some(draw_canvas_line_to),
            Some("moveTo") => Some(draw_canvas_move_to),
            _ => None,
        };
        if let Some(handler) = handler {
            handler(context, state, &expanded, index + 2, resolvers);
        }
        index += 2 + expanded[index + 1].as_number().unwrap_or(0.0) as usize;
    }
}
