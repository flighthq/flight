//! flight-compiler: target-native

//! Clip support: installs the scene walk's clip hooks, realizing rectangle and contour clips with
//! the native context clip.

// flight-lint: allow-file(contract-vocabulary) D17 clip hooks are backend-typed dispatch tables over the canvas state

use flight_clip::ClipRegion;
use flight_entity::Ref;
use flight_node::NodeRef;
use flight_render::{RenderProxy2D, Scene2DClipHooks, resolve_render_proxy_clip_transform};

use crate::canvas_clip_rectangle::{
    pop_canvas_clip_rectangle, push_canvas_clip_contours, push_canvas_clip_rectangle,
};
use crate::types::CanvasRenderState;

/// Installs the canvas clip hooks (TS `enableCanvasClip`). Masks are retired: a former mask is a
/// path clip region. Both clip forms are a context save/restore bracket, so the depth-driven
/// unwind pops without per-form dispatch.
pub fn enable_canvas_clip(state: &mut CanvasRenderState) {
    state.registries.clip_hooks = Some(&CANVAS_CLIP_HOOKS);
}

fn finalize_canvas_clip(state: &mut CanvasRenderState) {
    while state.render.current_clip_depth > 0 {
        pop_canvas_clip_rectangle(state);
        state.render.current_clip_depth -= 1;
    }
}

fn get_canvas_node_clip(source: &NodeRef) -> Option<Ref<ClipRegion>> {
    return source
        .read()
        .unwrap()
        .as_clip_node()
        .and_then(|node| node.clip_view().clip.clone());
}

fn pop_canvas_clip(
    state: &mut CanvasRenderState,
    data: &RenderProxy2D<CanvasRenderState>,
    source: &NodeRef,
) {
    let own = u32::from(get_canvas_node_clip(source).is_some());
    let target = data.clip_depth.saturating_sub(own);
    while state.render.current_clip_depth > target {
        pop_canvas_clip_rectangle(state);
        state.render.current_clip_depth -= 1;
    }
}

fn push_canvas_clip(
    state: &mut CanvasRenderState,
    data: &RenderProxy2D<CanvasRenderState>,
    source: &NodeRef,
) {
    let Some(clip) = get_canvas_node_clip(source) else {
        return;
    };
    let clip = clip.read().unwrap();
    let transform = resolve_render_proxy_clip_transform(state, data, source);
    match &clip.contours {
        None => push_canvas_clip_rectangle(state, &clip.rect, &transform),
        Some(contours) => {
            push_canvas_clip_contours(state, contours, clip.winding, &transform);
        }
    }
    state.render.current_clip_depth += 1;
}

static CANVAS_CLIP_HOOKS: Scene2DClipHooks<CanvasRenderState> = Scene2DClipHooks {
    finalize: finalize_canvas_clip,
    pop_clip: pop_canvas_clip,
    push_clip: push_canvas_clip,
};
