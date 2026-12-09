//! flight-compiler: target-native

//! The opt-in QuadBatch renderer that also draws CustomShaderMaterial batches (TS
//! `glCustomShaderQuadBatch.ts`): a custom-shaded batch expands to triangles and draws through the
//! program TriangleBatch uses.

// flight-lint: allow-file(contract-vocabulary) D17 node renderers are backend-typed dispatch tables over thread-bound render-gl state

use flight_materials::{CUSTOM_SHADER_MATERIAL_KIND, CustomShaderMaterial};
use flight_quadbatch::{QuadBatch, create_quad_batch_triangles, expand_quad_batch_triangles};
use flight_render::{
    BatchFormat, NodeRenderer, RenderProxy2D, RenderTriangleCulling, RenderTrianglesLike,
    SCENE2D_WORKING_COLOR_SPACE, noop_renderer_data,
};
use flight_render_gl::{GlRenderState, GlTextureRealization, resolve_gl_texture};
use flight_texture::has_texture_source;

use crate::gl_custom_shader_batch::draw_gl_custom_shader_triangles;
use crate::gl_quad_batch::GL_QUAD_BATCH_RENDERER;
use crate::gl_quad_batch_common::current_gl_straight_alpha;
use crate::gl_render_proxy_2d_draw::{
    get_gl_render_proxy_2d_color_matrix, write_gl_render_proxy_2d_clip_matrix,
};

/// The opt-in QuadBatch renderer that also draws CustomShaderMaterial batches (TS
/// `glCustomShaderQuadBatchRenderer`): register it in place of `GL_QUAD_BATCH_RENDERER`.
pub static GL_CUSTOM_SHADER_QUAD_BATCH_RENDERER: NodeRenderer<GlRenderState> = NodeRenderer {
    format: Some(BatchFormat::Quad),
    create_data: noop_renderer_data::<GlRenderState>,
    destroy_data: None,
    is_dirty: None,
    submit: draw_gl_custom_shader_quad_batch,
};

/// Draws a QuadBatch whose material is a CustomShaderMaterial, expanded to triangles with its per-quad
/// streams on each quad's four vertices, through the batch hook source its key holds; any other batch
/// draws exactly as the stock quad renderer (TS `drawGlCustomShaderQuadBatch`).
pub fn draw_gl_custom_shader_quad_batch(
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
        (GL_QUAD_BATCH_RENDERER.submit)(state, render_proxy);
        return;
    };
    let source = render_proxy.source.read().unwrap();
    let Some(batch) = source.as_any().downcast_ref::<QuadBatch>() else {
        return;
    };
    let Some(atlas) = batch.data.atlas.clone() else {
        return;
    };
    let Some(texture) = atlas.read().unwrap().texture.clone() else {
        return;
    };
    let texture = texture.read().unwrap();
    if !has_texture_source(&*texture) {
        return;
    }
    let mut triangles = create_quad_batch_triangles();
    expand_quad_batch_triangles(&mut triangles, batch);
    if triangles.index_count == 0 {
        return;
    }
    let flush = state.gl_runtime.borrow().flush_pending_draws;
    if let Some(flush) = flush {
        flush(state);
    }
    let Some(handle) = resolve_gl_texture(
        state,
        &*texture,
        Some(true),
        Some(SCENE2D_WORKING_COLOR_SPACE),
    ) else {
        return;
    };
    let realization = GlTextureRealization {
        straight_alpha: current_gl_straight_alpha(state),
        texture: handle,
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
        &RenderTrianglesLike {
            colors: None,
            culling: RenderTriangleCulling::None,
            index_count: triangles.index_count,
            indices: &triangles.indices,
            positions: &triangles.positions,
            uvs: &triangles.uvs,
            vertex_count: triangles.vertex_count,
        },
        triangles.attributes.as_deref(),
        material,
        Some(realization),
        &matrix,
        render_proxy.alpha,
        color_matrix.as_ref(),
    );
}
