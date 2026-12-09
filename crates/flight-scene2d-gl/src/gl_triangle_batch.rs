//! flight-compiler: target-native

//! The opt-in TriangleBatch renderer for GL (TS `glTriangleBatch.ts`): one indexed draw per batch
//! through render-gl's shared triangle draw.

// flight-lint: allow-file(contract-vocabulary) D17 node renderers are backend-typed dispatch tables over thread-bound render-gl state

use flight_render::{
    NodeRenderer, RenderProxy2D, RenderTriangleCulling, RenderTrianglesLike,
    SCENE2D_WORKING_COLOR_SPACE, noop_renderer_data,
};
use flight_render_gl::contract::draw_gl_triangles;
use flight_render_gl::{GlRenderState, GlTextureRealization, resolve_gl_texture};
use flight_texture::has_texture_source;
use flight_trianglebatch::{TriangleBatch, TriangleBatchCulling, TriangleBatchData};

use crate::gl_quad_batch_common::current_gl_straight_alpha;
use crate::gl_render_proxy_2d_draw::{
    get_gl_render_proxy_2d_color_matrix, reject_gl_render_proxy_2d_custom_shader_material,
    write_gl_render_proxy_2d_clip_matrix,
};

/// The opt-in TriangleBatch renderer (TS `glTriangleBatchRenderer`): register it against
/// `TRIANGLE_BATCH_KIND` on a state that draws triangle batches. It keeps no per-node data.
pub static GL_TRIANGLE_BATCH_RENDERER: NodeRenderer<GlRenderState> = NodeRenderer {
    format: None,
    create_data: noop_renderer_data::<GlRenderState>,
    destroy_data: None,
    is_dirty: None,
    submit: draw_gl_triangle_batch,
};

/// Draws a TriangleBatch in one indexed GL draw through `draw_gl_triangles` (TS
/// `drawGlTriangleBatch`): node transform, alpha, blend mode and color adjustment applied, the
/// texture (when set) sampled with its own sampler. A batch whose texture has no source yet draws
/// nothing rather than drawing untextured, and a batch carrying a CustomShaderMaterial draws nothing
/// (register `GL_CUSTOM_SHADER_TRIANGLE_BATCH_RENDERER` to run it).
pub fn draw_gl_triangle_batch(
    state: &mut GlRenderState,
    render_proxy: &RenderProxy2D<GlRenderState>,
) {
    let source = render_proxy.source.read().unwrap();
    let Some(batch) = source.as_any().downcast_ref::<TriangleBatch>() else {
        return;
    };
    let data = &batch.data;
    if data.index_count < 3 || data.vertex_count == 0 {
        return;
    }
    if reject_gl_render_proxy_2d_custom_shader_material(state, render_proxy) {
        return;
    }
    // Pending batched quads draw first, under the blend and texture binding they were recorded with.
    let flush = state.gl_runtime.borrow().flush_pending_draws;
    if let Some(flush) = flush {
        flush(state);
    }
    let Some(texture) = resolve_gl_triangle_batch_texture(state, data) else {
        return;
    };
    if let Some(apply_blend_mode) = state.apply_blend_mode {
        apply_blend_mode(state, render_proxy.blend_mode.as_ref());
    }
    let matrix = write_gl_render_proxy_2d_clip_matrix(state, render_proxy);
    let color_matrix = get_gl_render_proxy_2d_color_matrix(render_proxy);
    draw_gl_triangles(
        state,
        &get_gl_triangle_batch_render_triangles(data),
        texture,
        &matrix,
        render_proxy.alpha,
        color_matrix.as_ref(),
    );
}

// The batch payload as the shared triangle list, borrowing its arrays.
pub(crate) fn get_gl_triangle_batch_render_triangles(
    data: &TriangleBatchData,
) -> RenderTrianglesLike<'_> {
    return RenderTrianglesLike {
        colors: data.colors.as_deref(),
        culling: match data.culling {
            TriangleBatchCulling::Negative => RenderTriangleCulling::Negative,
            TriangleBatchCulling::None => RenderTriangleCulling::None,
            TriangleBatchCulling::Positive => RenderTriangleCulling::Positive,
        },
        index_count: data.index_count,
        indices: &data.indices,
        positions: &data.positions,
        uvs: &data.uvs,
        vertex_count: data.vertex_count,
    };
}

// The batch texture's realization, `Some(None)` for an untextured batch, or `None` while the texture
// has no source or realization yet, which skips the draw.
pub(crate) fn resolve_gl_triangle_batch_texture(
    state: &mut GlRenderState,
    data: &TriangleBatchData,
) -> Option<Option<GlTextureRealization>> {
    let Some(texture) = &data.texture else {
        return Some(None);
    };
    let texture = texture.read().unwrap();
    if !has_texture_source(&*texture) {
        return None;
    }
    let handle = resolve_gl_texture(
        state,
        &*texture,
        Some(true),
        Some(SCENE2D_WORKING_COLOR_SPACE),
    )?;
    return Some(Some(GlTextureRealization {
        straight_alpha: current_gl_straight_alpha(state),
        texture: handle,
    }));
}
