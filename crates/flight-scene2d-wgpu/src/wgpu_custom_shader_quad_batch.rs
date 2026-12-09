//! flight-compiler: target-native

//! The opt-in QuadBatch renderer that also draws CustomShaderMaterial batches (TS
//! `wgpuCustomShaderQuadBatch.ts`): a custom-shaded batch expands to triangles and draws through the
//! program TriangleBatch uses.

// flight-lint: allow-file(contract-vocabulary) D17 node renderers are backend-typed dispatch tables over the wgpu render state

use std::sync::{Arc, PoisonError, RwLock};

use flight_entity::allocate_entity;
use flight_materials::{CUSTOM_SHADER_MATERIAL_KIND, CustomShaderMaterial};
use flight_node::{NodeRef, RendererDataRef};
use flight_quadbatch::{QuadBatch, create_quad_batch_triangles, expand_quad_batch_triangles};
use flight_render::{
    BatchFormat, NodeRenderer, RenderProxy2D, RenderTriangleCulling, RenderTrianglesLike,
    SCENE2D_WORKING_COLOR_SPACE,
};
use flight_render_wgpu::contract::resolve_wgpu_texture_sampler_bind_group;
use flight_render_wgpu::{WgpuRenderState, get_wgpu_render_state_runtime, resolve_wgpu_texture};
use flight_texture::{TextureUvTransform, has_texture_source};

use crate::types::WgpuCustomShaderQuadBatchRendererData;
use crate::wgpu_custom_shader_batch::{
    dispose_wgpu_custom_shader_batch_buffers, draw_wgpu_custom_shader_triangles,
};
use crate::wgpu_quad_batch::WGPU_QUAD_BATCH_RENDERER;
use crate::wgpu_render_proxy_2d_draw::{
    get_wgpu_render_proxy_2d_color_matrix, write_wgpu_render_proxy_2d_clip_matrix,
};

/// The opt-in QuadBatch renderer that also draws CustomShaderMaterial batches (TS
/// `wgpuCustomShaderQuadBatchRenderer`): register it in place of `WGPU_QUAD_BATCH_RENDERER`.
pub static WGPU_CUSTOM_SHADER_QUAD_BATCH_RENDERER: NodeRenderer<WgpuRenderState> = NodeRenderer {
    format: Some(BatchFormat::Quad),
    create_data: create_wgpu_custom_shader_quad_batch_data,
    destroy_data: Some(destroy_wgpu_custom_shader_quad_batch_data),
    is_dirty: None,
    submit: draw_wgpu_custom_shader_quad_batch,
};

/// A QuadBatch's per-node custom-shaded buffers, empty (TS `createWgpuCustomShaderQuadBatchData`).
pub fn create_wgpu_custom_shader_quad_batch_data(
    _state: &mut WgpuRenderState,
    _source: &NodeRef,
) -> Option<RendererDataRef> {
    let out: WgpuCustomShaderQuadBatchRendererData = allocate_entity();
    return Some(Arc::new(RwLock::new(out)));
}

/// Retires a QuadBatch's custom-shaded buffers (TS `destroyWgpuCustomShaderQuadBatchData`).
pub fn destroy_wgpu_custom_shader_quad_batch_data(
    state: &mut WgpuRenderState,
    data: RendererDataRef,
) {
    let mut guard = data.write().unwrap_or_else(PoisonError::into_inner);
    if let Some(batch_data) = guard
        .as_any_mut()
        .downcast_mut::<WgpuCustomShaderQuadBatchRendererData>()
    {
        dispose_wgpu_custom_shader_batch_buffers(state, &mut batch_data.buffers);
    }
}

/// Draws a QuadBatch whose material is a CustomShaderMaterial, expanded to triangles with its per-quad
/// streams on each quad's four vertices, through the batch hook source its key holds; any other batch
/// draws exactly as the stock quad renderer (TS `drawWgpuCustomShaderQuadBatch`).
pub fn draw_wgpu_custom_shader_quad_batch(
    state: &mut WgpuRenderState,
    render_proxy: &RenderProxy2D<WgpuRenderState>,
) {
    let custom = render_proxy
        .material
        .as_ref()
        .filter(|material| {
            material.read().unwrap().material_fields().kind == CUSTOM_SHADER_MATERIAL_KIND
        })
        .cloned();
    let Some(material) = custom else {
        (WGPU_QUAD_BATCH_RENDERER.submit)(state, render_proxy);
        return;
    };
    let Some(renderer_data) = render_proxy.renderer_data.clone() else {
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
    if let Some(flush) = get_wgpu_render_state_runtime(state).flush_pending_draws {
        flush(state);
    }
    let Some(entry) = resolve_wgpu_texture(
        state,
        &*texture,
        Some(true),
        Some(SCENE2D_WORKING_COLOR_SPACE),
    ) else {
        return;
    };
    let straight_alpha = entry.read().unwrap().straight_alpha.unwrap_or(false);
    let bind_group =
        resolve_wgpu_texture_sampler_bind_group(state, &entry, &texture.texture_fields().sampler);
    let matrix = write_wgpu_render_proxy_2d_clip_matrix(state, render_proxy);
    let color_matrix = get_wgpu_render_proxy_2d_color_matrix(render_proxy);
    let material = material.read().unwrap();
    let Some(material) = material.as_any().downcast_ref::<CustomShaderMaterial>() else {
        return;
    };
    let mut guard = renderer_data
        .write()
        .unwrap_or_else(PoisonError::into_inner);
    let Some(batch_data) = guard
        .as_any_mut()
        .downcast_mut::<WgpuCustomShaderQuadBatchRendererData>()
    else {
        return;
    };
    draw_wgpu_custom_shader_triangles(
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
        &mut batch_data.buffers,
        Some(&bind_group),
        straight_alpha,
        &matrix,
        render_proxy.alpha,
        color_matrix.as_ref(),
        render_proxy.blend_mode.as_ref(),
    );
}
