//! flight-compiler: rust-only

//! Private access to the command stream of the shape-family kinds the shape renderers accept (TS
//! reads `(renderProxy.source as Shape).data.commands` for Shape, MorphShape and Scale9Shape alike).

use flight_node::Node;
use flight_scene2d::RasterScaleMode;
use flight_shape::{MorphShape, Scale9Shape, Shape, ShapeCommandToken};

pub(crate) fn get_gl_shape_commands(node: &dyn Node) -> Option<&[ShapeCommandToken]> {
    let any = node.as_any();
    if let Some(shape) = any.downcast_ref::<Shape>() {
        return Some(&shape.data.commands);
    }
    if let Some(shape) = any.downcast_ref::<MorphShape>() {
        return Some(&shape.data.commands);
    }
    if let Some(shape) = any.downcast_ref::<Scale9Shape>() {
        return Some(&shape.data.commands);
    }
    return None;
}

/// The raster scale a shape-family node asks to be rasterized at. A plain Shape carries its own; morph
/// and scale9 shapes follow the display.
// flight-lint: allow(f64) the raster scale is an f64 CPU value (Task Q)
pub(crate) fn get_gl_shape_raster_scale(node: &dyn Node) -> (RasterScaleMode, f64) {
    if let Some(shape) = node.as_any().downcast_ref::<Shape>() {
        return (shape.data.raster_scale_mode, shape.data.raster_scale);
    }
    return (RasterScaleMode::Display, 1.0);
}
