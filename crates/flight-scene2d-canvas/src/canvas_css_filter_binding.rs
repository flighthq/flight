//! flight-compiler: target-native

//! Per-state CSS filter bindings: a filter string drawn around one node's own draw.

// flight-lint: allow-file(contract-vocabulary) D17 the resolver is a backend-typed hook over the canvas state

use flight_entity::get_entity_id;
use flight_node::NodeRef;
use flight_render::RenderProxy2D;

use crate::types::CanvasRenderState;

/// Installs the resolver the scene walk consults for CSS filters (TS `enableCanvasCssFilter`).
/// Bindings made with `set_canvas_css_filter` apply only once this is called; a state that never
/// calls it walks without filters and never reaches the binding table.
pub fn enable_canvas_css_filter(state: &mut CanvasRenderState) {
    state.css_filter_resolver = Some(resolve_canvas_css_filter);
}

/// The CSS filter bound to `render_proxy`'s node on `state`, if any (TS `getCanvasCssFilter`).
pub fn get_canvas_css_filter<'a>(
    state: &'a CanvasRenderState,
    render_proxy: &RenderProxy2D<CanvasRenderState>,
) -> Option<&'a str> {
    let id = get_entity_id(&*render_proxy.source.read().unwrap());
    return state
        .canvas_runtime
        .css_filters
        .get(&id)
        .map(String::as_str);
}

/// The CSS filter to draw `render_proxy` with, or `None` when none is bound (TS
/// `resolveCanvasCssFilter`); `enable_canvas_css_filter` installs it as the state's resolver.
pub fn resolve_canvas_css_filter(
    state: &CanvasRenderState,
    render_proxy: &RenderProxy2D<CanvasRenderState>,
) -> Option<String> {
    return get_canvas_css_filter(state, render_proxy).map(str::to_string);
}

/// Binds a CSS filter string such as `blur(4px)` to `node` for `state`, or clears it with `None`
/// (TS `setCanvasCssFilter`). The binding lives on the state, not the scene graph, so one node can
/// carry different filters, or none, in different states. The walk sets the context `filter`
/// around the node's own draw only; its children draw unfiltered.
pub fn set_canvas_css_filter(state: &mut CanvasRenderState, node: &NodeRef, filter: Option<&str>) {
    let id = get_entity_id(&*node.read().unwrap());
    match filter {
        Some(filter) => {
            state
                .canvas_runtime
                .css_filters
                .insert(id, filter.to_string());
        }
        None => {
            state.canvas_runtime.css_filters.remove(&id);
        }
    }
}
