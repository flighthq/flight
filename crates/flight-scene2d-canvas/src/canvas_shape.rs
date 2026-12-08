//! flight-compiler: target-native

//! Replaying a shape's command stream into a Canvas 2D context.

// flight-lint: allow-file(contract-vocabulary) D17 canvas renderers are backend-typed dispatch over the host Canvas 2D API trait object and the generic render state they draw for

// flight-lint: allow-file(f64) D1: stroke widths and transform components are the TS Number lane the command stream and DOMMatrix carry

use flight_host::Canvas2DContext;
use flight_node::Node;
use flight_render::{
    NodeRenderer, RenderProxy2D, RenderRegistryTable, RenderState, emit_render_registry_miss,
    noop_renderer_data,
};
use flight_shape::{LineScaleMode, MorphShape, Scale9Shape, Shape, ShapeCommandToken};

use crate::canvas_node2d::draw_canvas_scene2d;
use crate::canvas_render_state::set_canvas_global_alpha;
use crate::canvas_shape_registry::get_canvas_shape_command;
use crate::canvas_transform::set_canvas_transform;
use crate::types::{
    CanvasRenderState, CanvasShapeDrawState, CanvasShapeStyle, CanvasTextureResolvers,
};

/// The shape renderer (TS `canvasShapeRenderer`): it replays the shape's command stream each draw
/// and keeps no data of its own.
pub static CANVAS_SHAPE_RENDERER: NodeRenderer<CanvasRenderState> = NodeRenderer {
    format: None,
    create_data: noop_renderer_data::<CanvasRenderState>,
    destroy_data: None,
    is_dirty: None,
    submit: draw_canvas_shape,
};

/// The morph shape renderer (TS `canvasMorphShapeRenderer`): a morph shape keeps the same retained
/// command stream as a shape, so it draws the same way.
pub static CANVAS_MORPH_SHAPE_RENDERER: &NodeRenderer<CanvasRenderState> = &CANVAS_SHAPE_RENDERER;

fn create_canvas_shape_draw_state(allow_smoothing: bool) -> CanvasShapeDrawState {
    return CanvasShapeDrawState {
        allow_smoothing,
        bitmap_h: 0.0,
        bitmap_src: None,
        bitmap_w: 0.0,
        current_x: 0.0,
        current_y: 0.0,
        fill_matrix: None,
        fill_matrix_inverse: None,
        fill_style: CanvasShapeStyle::Color(String::new()),
        has_current_point: false,
        has_fill: false,
        has_pending_path: false,
        has_stroke: false,
        line_scale_mode: LineScaleMode::Normal,
        stroke_style: CanvasShapeStyle::Color(String::new()),
        stroke_width: 1.0,
        subpath_start_x: 0.0,
        subpath_start_y: 0.0,
        winding_rule: "evenodd".to_string(),
    };
}

/// Draws a shape-family node (TS `drawCanvasShape`): its command stream replayed under the proxy's
/// transform, alpha and blend mode, through the state's command set and resolver set. An empty
/// stream draws nothing.
pub fn draw_canvas_shape(
    state: &mut CanvasRenderState,
    render_proxy: &RenderProxy2D<CanvasRenderState>,
) {
    draw_canvas_scene2d(state, render_proxy);
    let source = render_proxy.proxy.source.read().unwrap();
    let Some(commands) = get_canvas_shape_node_commands(&*source) else {
        return;
    };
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
    set_canvas_transform(state, &*context.handle, &render_proxy.transform_2d);
    let resolvers = state.canvas_runtime.canvas_texture_resolvers.clone();
    render_canvas_shape_commands(&*context.handle, state, commands, &resolvers);
}

/// Fills and strokes the path the stream has built so far with the current styles, then starts a
/// new path (TS `state.flush()`). A fill matrix wraps the fill, so the fill style paints in the
/// fill's space while the path stays where it was built. A stroke's width follows the line scale
/// mode: `normal` as authored, `none` divided by the transform's geometric-mean scale so it keeps
/// its device width, `horizontal` and `vertical` by one axis's scale.
pub fn flush_canvas_shape_path(context: &dyn Canvas2DContext, state: &mut CanvasShapeDrawState) {
    if state.has_fill {
        set_canvas_shape_fill_style(context, &state.fill_style);
        match (&state.fill_matrix, &state.fill_matrix_inverse) {
            (Some(m), Some(inverse)) => {
                context.transform(m.a, m.b, m.c, m.d, m.tx, m.ty);
                context.fill(&state.winding_rule);
                let i = inverse;
                context.transform(i.a, i.b, i.c, i.d, i.tx, i.ty);
            }
            _ => context.fill(&state.winding_rule),
        }
    }
    if state.has_stroke {
        set_canvas_shape_stroke_style(context, &state.stroke_style);
        let width =
            resolve_canvas_shape_stroke_width(context, state.stroke_width, state.line_scale_mode);
        context.set_line_width(width);
        context.stroke();
    }
    state.has_pending_path = false;
    state.has_current_point = false;
    state.current_x = 0.0;
    state.current_y = 0.0;
    state.subpath_start_x = 0.0;
    state.subpath_start_y = 0.0;
    context.begin_path();
}

// The command stream of the shape-family kinds the shape renderer draws (TS reads
// `(renderProxy.source as Shape).data.commands` for each of them).
fn get_canvas_shape_node_commands(node: &dyn Node) -> Option<&[ShapeCommandToken]> {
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

/// Replays `commands` into `context` (TS `renderCanvasShapeCommands`): each command's handler comes
/// from `state`'s canvas shape command set, and a key with no handler is reported through
/// `state`'s registry-miss signal and skipped. A stream that ends with a pending path flushes it.
/// `state` also gives the smoothing policy; `resolvers` lends the offscreen surfaces fills need.
pub fn render_canvas_shape_commands<S: RenderState>(
    context: &dyn Canvas2DContext,
    state: &mut S,
    commands: &[ShapeCommandToken],
    resolvers: &CanvasTextureResolvers,
) {
    let mut draw_state = create_canvas_shape_draw_state(state.render_state().allow_smoothing);
    context.begin_path();
    let mut index = 0;
    while index + 1 < commands.len() {
        let (ShapeCommandToken::String(key), ShapeCommandToken::Number(count)) =
            (&commands[index], &commands[index + 1])
        else {
            break;
        };
        let count = *count as usize;
        match get_canvas_shape_command(state, key) {
            Some(command) => {
                (command.draw)(context, &mut draw_state, commands, index + 2, resolvers)
            }
            None => emit_render_registry_miss(
                state,
                RenderRegistryTable::ShapeCommandHandler,
                key.clone(),
            ),
        }
        index += count + 2;
    }
    if draw_state.has_pending_path && (draw_state.has_fill || draw_state.has_stroke) {
        flush_canvas_shape_path(context, &mut draw_state);
    }
}

fn resolve_canvas_shape_stroke_width(
    context: &dyn Canvas2DContext,
    width: f64,
    mode: LineScaleMode,
) -> f64 {
    if mode == LineScaleMode::Normal {
        return width;
    }
    let t = context.get_transform();
    let scale_x = (t.a * t.a + t.b * t.b).sqrt();
    let scale_y = (t.c * t.c + t.d * t.d).sqrt();
    let scale = match mode {
        LineScaleMode::Horizontal => scale_x,
        LineScaleMode::Vertical => scale_y,
        _ => (scale_x * scale_y).sqrt(),
    };
    return if scale > 0.0 { width / scale } else { width };
}

fn set_canvas_shape_fill_style(context: &dyn Canvas2DContext, style: &CanvasShapeStyle) {
    match style {
        CanvasShapeStyle::Color(color) => context.set_fill_style(color),
        CanvasShapeStyle::Gradient(gradient) => context.set_fill_style_gradient(gradient),
        CanvasShapeStyle::Pattern(pattern) => context.set_fill_style_pattern(pattern),
    }
}

fn set_canvas_shape_stroke_style(context: &dyn Canvas2DContext, style: &CanvasShapeStyle) {
    match style {
        CanvasShapeStyle::Color(color) => context.set_stroke_style(color),
        CanvasShapeStyle::Gradient(gradient) => context.set_stroke_style_gradient(gradient),
        CanvasShapeStyle::Pattern(pattern) => context.set_stroke_style_pattern(pattern),
    }
}
