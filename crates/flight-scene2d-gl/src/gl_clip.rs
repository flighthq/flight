//! flight-compiler: target-native

// flight-lint: allow-file(contract-vocabulary) D17 clip hooks are backend-typed dispatch tables over thread-bound render-gl state

use flight_geometry::{Matrix, create_matrix, create_rectangle, inverse_matrix, multiply_matrix};
use flight_node::NodeRef;
use flight_render::{RENDER_CACHE_KIND, RenderProxy2D, Scene2DClipHooks, get_render_proxy_cache};
use flight_render_gl::{GlClipForm, GlRenderState};
use glow::HasContext;

use crate::gl_clip_contours::{pop_gl_clip_contours, push_gl_clip_contours};
use crate::gl_clip_rectangle::{pop_gl_clip_rectangle, push_gl_clip_rectangle};

static WEBGL_CLIP_HOOKS: Scene2DClipHooks<GlRenderState> = Scene2DClipHooks {
    finalize: finalize_gl_clip,
    pop_clip: pop_gl_clip,
    push_clip: push_gl_clip,
};

// Clip support installs the unified clip hooks. Masks are retired — a former mask is now a path
// ClipRegion, realized by the contour stencil.
pub fn enable_gl_clip_support(state: &mut GlRenderState) {
    state.registries.clip_hooks = Some(&WEBGL_CLIP_HOOKS);
}

/// Reports why the currently bound draw framebuffer cannot realize a vector clip.
pub fn explain_gl_vector_clip(state: &GlRenderState) -> Option<String> {
    if has_gl_vector_clip_stencil(state) {
        return None;
    }
    return Some("GL vector clipping requires a stencil attachment".to_string());
}

fn has_gl_vector_clip_stencil(state: &GlRenderState) -> bool {
    let gl = &state.gl;
    // SAFETY: the framebuffer queries run on the GL context's owning thread. The default
    // framebuffer and user framebuffers use different attachment names.
    unsafe {
        let attachment = if gl.get_parameter_i32(glow::DRAW_FRAMEBUFFER_BINDING) == 0 {
            glow::STENCIL
        } else {
            glow::STENCIL_ATTACHMENT
        };
        return gl.get_framebuffer_attachment_parameter_i32(
            glow::DRAW_FRAMEBUFFER,
            attachment,
            glow::FRAMEBUFFER_ATTACHMENT_OBJECT_TYPE,
        ) != glow::NONE as i32;
    }
}

fn finalize_gl_clip(state: &mut GlRenderState) {
    while !state.gl_runtime.borrow().clip_forms.is_empty() {
        pop_one_gl_clip(state);
    }
}

fn node_clip(source: &NodeRef) -> Option<flight_entity::Ref<flight_clip::ClipRegion>> {
    return source
        .read()
        .unwrap()
        .as_clip_node()
        .and_then(|node| node.clip_view().clip.clone());
}

fn pop_gl_clip(state: &mut GlRenderState, data: &RenderProxy2D<GlRenderState>, source: &NodeRef) {
    let has_clip = node_clip(source).is_some();
    let target = (data.clip_depth as usize).saturating_sub(usize::from(has_clip));
    while state.gl_runtime.borrow().clip_forms.len() > target {
        pop_one_gl_clip(state);
    }
}

// A clip is realized as a scissor (rect form) or stencil-then-cover (contour form). These are
// independent hardware gates that AND together when nested. `clip_forms` records each pushed clip's
// form so the depth-driven unwind un-installs the right gate.
fn pop_one_gl_clip(state: &mut GlRenderState) {
    let form = state.gl_runtime.borrow_mut().clip_forms.pop();
    if form == Some(GlClipForm::Contour) {
        pop_gl_clip_contours(state);
    } else {
        pop_gl_clip_rectangle(state);
    }
}

fn push_gl_clip(state: &mut GlRenderState, data: &RenderProxy2D<GlRenderState>, source: &NodeRef) {
    let Some(clip) = node_clip(source) else {
        return;
    };
    let clip = clip.read().unwrap();
    let transform = resolve_gl_clip_transform(state, data, source);
    match &clip.contours {
        None => {
            push_gl_clip_rectangle(state, &clip.rect, &transform);
            state
                .gl_runtime
                .borrow_mut()
                .clip_forms
                .push(GlClipForm::Rect);
        }
        Some(contours) if has_gl_vector_clip_stencil(state) => {
            push_gl_clip_contours(state, contours, clip.winding, &transform);
            state
                .gl_runtime
                .borrow_mut()
                .clip_forms
                .push(GlClipForm::Contour);
        }
        Some(_) => {
            // Keep the same depth and unwind as the authored clip while suppressing its subtree.
            let empty = create_rectangle(0.0, 0.0, 0.0, 0.0);
            let identity = create_matrix(1.0, 0.0, 0.0, 1.0, 0.0, 0.0);
            push_gl_clip_rectangle(state, &empty, &identity);
            state
                .gl_runtime
                .borrow_mut()
                .clip_forms
                .push(GlClipForm::Rect);
        }
    }
}

// A cached node's transform carries its cache placement (the bake origin, folded in by the cache
// adapter so the composite lands in place), but its clip is authored in the node's own space. Undo
// the placement before mapping the clip, or a nonzero cache origin shifts the clip by that origin
// mapped through the node's world transform.
fn resolve_gl_clip_transform(
    state: &GlRenderState,
    data: &RenderProxy2D<GlRenderState>,
    source: &NodeRef,
) -> Matrix {
    if data.kind != RENDER_CACHE_KIND {
        return data.transform_2d.clone();
    }
    let Some(cache) = get_render_proxy_cache(state, source) else {
        return data.transform_2d.clone();
    };
    let mut inverse = create_matrix(1.0, 0.0, 0.0, 1.0, 0.0, 0.0);
    inverse_matrix(&mut inverse, &cache.read().unwrap().transform);
    let mut out = create_matrix(1.0, 0.0, 0.0, 1.0, 0.0, 0.0);
    multiply_matrix(&mut out, &data.transform_2d, &inverse);
    return out;
}
