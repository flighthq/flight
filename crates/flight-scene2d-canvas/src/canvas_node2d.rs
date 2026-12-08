//! flight-compiler: target-native

//! Walking a 2D scene into a canvas pass, and the renderer for plain display objects.

// flight-lint: allow-file(contract-vocabulary) D17 the render walk is generic dispatch over the canvas state and caller-owned proxies

use flight_entity::get_entity_id;
use flight_geometry::{Matrix, create_matrix, multiply_matrix};
use flight_node::NodeRef;
use flight_render::{
    NodeRenderer, RenderProxies2D, RenderProxy2D, is_render_proxy_visible, noop_renderer_data,
};

use crate::types::{CanvasRenderPass, CanvasRenderState};

/// The renderer for plain display objects, which draw nothing of their own (TS
/// `canvasScene2DRenderer`).
pub static CANVAS_SCENE2D_RENDERER: NodeRenderer<CanvasRenderState> = NodeRenderer {
    format: None,
    create_data: noop_renderer_data::<CanvasRenderState>,
    destroy_data: None,
    is_dirty: None,
    submit: draw_canvas_scene2d,
};

/// Draws a plain display object (TS `drawCanvasScene2D`): nothing, since it has no geometry.
pub fn draw_canvas_scene2d(
    _state: &mut CanvasRenderState,
    _render_proxy: &RenderProxy2D<CanvasRenderState>,
) {
}

// A transform with no area draws nothing a canvas can show.
fn is_canvas_transform_degenerate(transform: &Matrix) -> bool {
    return transform.a * transform.d - transform.b * transform.c == 0.0;
}

/// Draws `source`'s subtree into the pass (TS `renderCanvasScene2D`), submitting each enabled,
/// visible node with an invertible transform to its renderer, parents before children. A
/// `render_transform` (camera, DPI, offscreen projection) composes with each proxy's scene-space
/// transform during the walk without being baked into the prepare pass.
// flight-lint: allow(conform-params) D17 the render state and caller-owned proxy store are explicit arguments; a native pass handle does not carry its state
pub fn render_canvas_scene2d(
    state: &mut CanvasRenderState,
    proxies: &mut RenderProxies2D<CanvasRenderState>,
    _pass: &CanvasRenderPass,
    source: &NodeRef,
    render_transform: Option<&Matrix>,
) {
    let mut temp_stack = std::mem::take(&mut proxies.temp_stack);
    temp_stack.clear();
    let clip_hooks = state.registries.clip_hooks;
    let mut scratch = render_transform.map(|_| create_matrix(1.0, 0.0, 0.0, 1.0, 0.0, 0.0));
    temp_stack.push(source.clone());

    while let Some(current) = temp_stack.pop() {
        if !current.read().unwrap().node_fields().enabled {
            continue;
        }
        let id = get_entity_id(&*current.read().unwrap());
        let Some(index) = proxies.by_uid.get(&id).copied() else {
            continue;
        };
        let Some(data) = proxies
            .entries
            .get_mut(index)
            .and_then(|entry| entry.as_mut())
        else {
            continue;
        };

        let saved_transform = data.transform_2d.clone();
        if let (Some(render_transform), Some(scratch)) = (render_transform, scratch.as_mut()) {
            multiply_matrix(scratch, render_transform, &saved_transform);
            data.transform_2d = scratch.clone();
        }
        if let Some(hooks) = clip_hooks {
            (hooks.pop_clip)(state, data, &current);
        }
        if !is_render_proxy_visible(data) || is_canvas_transform_degenerate(&data.transform_2d) {
            if render_transform.is_some() {
                data.transform_2d = saved_transform;
            }
            continue;
        }
        if let Some(hooks) = clip_hooks {
            (hooks.push_clip)(state, data, &current);
        }

        let filter = state
            .css_filter_resolver
            .and_then(|resolve| resolve(state, data));
        let filter_context = filter.as_ref().and_then(|_| state.context.clone());
        if let (Some(filter), Some(context)) = (&filter, &filter_context) {
            context.handle.set_filter(filter);
        }
        if let Some(renderer) = data.renderer {
            (renderer.submit)(state, data);
        }
        if let Some(context) = &filter_context {
            context.handle.set_filter("none");
        }
        if data.traverse_children {
            let children = current.read().unwrap().node_runtime().children.clone();
            if let Some(children) = children {
                for child in children.iter().rev() {
                    temp_stack.push(child.clone());
                }
            }
        }
        if render_transform.is_some() {
            data.transform_2d = saved_transform;
        }
    }

    proxies.temp_stack = temp_stack;
    if let Some(hooks) = clip_hooks {
        (hooks.finalize)(state);
    }
}
