//! flight-compiler: target-native

//! Drawing nine-slice shapes: the command stream remapped so the border keeps its authored size.

// flight-lint: allow-file(contract-vocabulary) D17 node renderers are backend-typed dispatch tables over the canvas state

use flight_render::{NodeRenderer, RenderProxy2D, noop_renderer_data};
use flight_shape::{Scale9Shape, map_scale9_shape_commands};

use crate::canvas_node2d::draw_canvas_scene2d;
use crate::canvas_render_state::set_canvas_global_alpha;
use crate::canvas_scale9_mapper::build_canvas_scale9_mapper;
use crate::canvas_shape::render_canvas_shape_commands;
use crate::canvas_transform::{set_canvas_scale9_transform, set_canvas_transform};
use crate::types::CanvasRenderState;

/// The nine-slice shape renderer (TS `canvasScale9ShapeRenderer`); it keeps no per-node data.
pub static CANVAS_SCALE9_SHAPE_RENDERER: NodeRenderer<CanvasRenderState> = NodeRenderer {
    format: None,
    create_data: noop_renderer_data::<CanvasRenderState>,
    destroy_data: None,
    is_dirty: None,
    submit: draw_canvas_scale9_shape,
};

/// Draws a nine-slice shape (TS `drawCanvasScale9Shape`): its commands remapped through the grid
/// at the node's scale, under the proxy's transform with that scale removed. A grid that cannot
/// apply draws the commands unsliced under the full transform rather than drawing nothing.
pub fn draw_canvas_scale9_shape(
    state: &mut CanvasRenderState,
    render_proxy: &RenderProxy2D<CanvasRenderState>,
) {
    draw_canvas_scene2d(state, render_proxy);
    let source = render_proxy.proxy.source.read().unwrap();
    let Some(shape) = source.as_any().downcast_ref::<Scale9Shape>() else {
        return;
    };
    let commands = &shape.data.commands;
    if commands.is_empty() {
        return;
    }
    let Some(context) = state.context.clone() else {
        return;
    };
    if let Some(apply) = state.apply_blend_mode {
        apply(state, render_proxy.proxy.blend_mode.as_deref());
    }
    set_canvas_global_alpha(state, render_proxy.proxy.alpha);
    let (scale_x, scale_y) = (shape.scale_x, shape.scale_y);
    let resolvers = state.canvas_runtime.canvas_texture_resolvers.clone();
    let handle = &*context.handle;
    let Some(mapper) =
        build_canvas_scale9_mapper(commands, &shape.data.scale9_grid, scale_x, scale_y)
    else {
        set_canvas_transform(state, handle, &render_proxy.transform_2d);
        render_canvas_shape_commands(handle, state, commands, &resolvers);
        return;
    };
    set_canvas_scale9_transform(state, handle, &render_proxy.transform_2d, scale_x, scale_y);
    let mut remapped = Vec::with_capacity(commands.len());
    map_scale9_shape_commands(
        &mut remapped,
        commands,
        &mapper,
        Some(&shape.data.bounds_state),
    );
    render_canvas_shape_commands(handle, state, &remapped, &resolvers);
}
