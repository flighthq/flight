//! flight-compiler: target-native

//! The opt-in TriangleBatch renderer that also draws CustomShaderMaterial batches (TS
//! `glCustomShaderTriangleBatch.ts`).

// flight-lint: allow-file(contract-vocabulary) D17 node renderers are backend-typed dispatch tables over thread-bound render-gl state

use flight_materials::{CUSTOM_SHADER_MATERIAL_KIND, CustomShaderMaterial};
use flight_render::{NodeRenderer, RenderProxy2D, noop_renderer_data};
use flight_render_gl::GlRenderState;
use flight_trianglebatch::TriangleBatch;

use crate::gl_custom_shader_batch::draw_gl_custom_shader_triangles;
use crate::gl_render_proxy_2d_draw::{
    get_gl_render_proxy_2d_color_matrix, write_gl_render_proxy_2d_clip_matrix,
};
use crate::gl_triangle_batch::{
    draw_gl_triangle_batch, get_gl_triangle_batch_render_triangles,
    resolve_gl_triangle_batch_texture,
};

/// The opt-in TriangleBatch renderer that also draws CustomShaderMaterial batches (TS
/// `glCustomShaderTriangleBatchRenderer`): register it in place of `GL_TRIANGLE_BATCH_RENDERER`. It
/// keeps no per-node data.
pub static GL_CUSTOM_SHADER_TRIANGLE_BATCH_RENDERER: NodeRenderer<GlRenderState> = NodeRenderer {
    format: None,
    create_data: noop_renderer_data::<GlRenderState>,
    destroy_data: None,
    is_dirty: None,
    submit: draw_gl_custom_shader_triangle_batch,
};

/// Draws a TriangleBatch whose material is a CustomShaderMaterial through the batch hook source its
/// key holds, with its named per-vertex streams; any other batch draws exactly as
/// `draw_gl_triangle_batch` (TS `drawGlCustomShaderTriangleBatch`). A custom-shaded batch that cannot
/// draw draws nothing.
pub fn draw_gl_custom_shader_triangle_batch(
    state: &mut GlRenderState,
    render_proxy: &RenderProxy2D<GlRenderState>,
) {
    let custom = render_proxy
        .material
        .as_ref()
        .filter(|material| {
            return material.read().unwrap().material_fields().kind == CUSTOM_SHADER_MATERIAL_KIND;
        })
        .cloned();
    let Some(material) = custom else {
        draw_gl_triangle_batch(state, render_proxy);
        return;
    };
    let source = render_proxy.source.read().unwrap();
    let Some(batch) = source.as_any().downcast_ref::<TriangleBatch>() else {
        return;
    };
    let data = &batch.data;
    if data.index_count < 3 || data.vertex_count == 0 {
        return;
    }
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
    let material = material.read().unwrap();
    let Some(material) = material.as_any().downcast_ref::<CustomShaderMaterial>() else {
        return;
    };
    draw_gl_custom_shader_triangles(
        state,
        &get_gl_triangle_batch_render_triangles(data),
        data.attributes.as_deref(),
        material,
        texture,
        &matrix,
        render_proxy.alpha,
        color_matrix.as_ref(),
    );
}
