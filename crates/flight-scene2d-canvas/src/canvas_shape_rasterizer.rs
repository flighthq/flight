//! flight-compiler: target-native

//! The shape rasterizer a GPU or DOM backend registers to draw the fills it has no tessellated
//! form for.

// flight-lint: allow-file(contract-vocabulary) D17 canvas renderers are backend-typed dispatch over the host Canvas 2D API trait object and the generic render state they draw for

use std::sync::Arc;

use flight_render::{RenderState, ShapeRasterizer};

use crate::canvas_shape::render_canvas_shape_commands;
use crate::types::CanvasTextureResolvers;

/// A shape rasterizer that replays shape commands into the context the backend hands it (TS
/// `createCanvasShapeRasterizer`). The command set and the smoothing policy come from the backend's
/// state, so registering canvas shape commands onto that state is what makes them reachable;
/// `resolvers` lends the surfaces fills need. Share the set a canvas renderer uses to share its
/// surfaces, or pass a fresh one to keep them apart.
pub fn create_canvas_shape_rasterizer<S: RenderState>(
    resolvers: Arc<CanvasTextureResolvers>,
) -> ShapeRasterizer<S> {
    return Arc::new(move |context, commands, state| {
        render_canvas_shape_commands(&*context.handle, state, commands, &resolvers);
    });
}
