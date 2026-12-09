//! flight-compiler: target-native

//! The opt-in TriangleBatch renderer that also draws CustomShaderMaterial batches (TS
//! `wgpuCustomShaderTriangleBatch.ts`).

// flight-lint: allow-file(contract-vocabulary) D17 node renderers are backend-typed dispatch tables over the wgpu render state

use std::sync::{Arc, PoisonError, RwLock};

use flight_entity::allocate_entity;
use flight_materials::{CUSTOM_SHADER_MATERIAL_KIND, CustomShaderMaterial};
use flight_node::{NodeRef, RendererDataRef};
use flight_render::{NodeRenderer, RenderProxy2D};
use flight_render_wgpu::WgpuRenderState;
use flight_render_wgpu::contract::{dispose_wgpu_triangles_buffers, draw_wgpu_triangles};
use flight_trianglebatch::TriangleBatch;

use crate::types::WgpuCustomShaderTriangleBatchRendererData;
use crate::wgpu_custom_shader_batch::{
    dispose_wgpu_custom_shader_batch_buffers, draw_wgpu_custom_shader_triangles,
};
use crate::wgpu_render_proxy_2d_draw::{
    get_wgpu_render_proxy_2d_color_matrix, write_wgpu_render_proxy_2d_clip_matrix,
};
use crate::wgpu_triangle_batch::{
    get_wgpu_triangle_batch_render_triangles, resolve_wgpu_triangle_batch_texture,
};

/// The opt-in TriangleBatch renderer that also draws CustomShaderMaterial batches (TS
/// `wgpuCustomShaderTriangleBatchRenderer`): register it in place of `WGPU_TRIANGLE_BATCH_RENDERER`.
pub static WGPU_CUSTOM_SHADER_TRIANGLE_BATCH_RENDERER: NodeRenderer<WgpuRenderState> =
    NodeRenderer {
        format: None,
        create_data: create_wgpu_custom_shader_triangle_batch_data,
        destroy_data: Some(destroy_wgpu_custom_shader_triangle_batch_data),
        is_dirty: None,
        submit: draw_wgpu_custom_shader_triangle_batch,
    };

/// A TriangleBatch's per-node GPU buffers under the custom-shader renderer, both sets empty (TS
/// `createWgpuCustomShaderTriangleBatchData`).
pub fn create_wgpu_custom_shader_triangle_batch_data(
    _state: &mut WgpuRenderState,
    _source: &NodeRef,
) -> Option<RendererDataRef> {
    let out: WgpuCustomShaderTriangleBatchRendererData = allocate_entity();
    return Some(Arc::new(RwLock::new(out)));
}

/// Retires both buffer sets (TS `destroyWgpuCustomShaderTriangleBatchData`).
pub fn destroy_wgpu_custom_shader_triangle_batch_data(
    state: &mut WgpuRenderState,
    data: RendererDataRef,
) {
    let mut guard = data.write().unwrap_or_else(PoisonError::into_inner);
    if let Some(batch_data) = guard
        .as_any_mut()
        .downcast_mut::<WgpuCustomShaderTriangleBatchRendererData>()
    {
        dispose_wgpu_triangles_buffers(state, &mut batch_data.stock);
        dispose_wgpu_custom_shader_batch_buffers(state, &mut batch_data.custom);
    }
}

/// Draws a TriangleBatch whose material is a CustomShaderMaterial through the batch hook source its
/// key holds, with its named per-vertex streams; any other batch draws exactly as the stock renderer
/// (TS `drawWgpuCustomShaderTriangleBatch`). A custom-shaded batch that cannot draw draws nothing.
pub fn draw_wgpu_custom_shader_triangle_batch(
    state: &mut WgpuRenderState,
    render_proxy: &RenderProxy2D<WgpuRenderState>,
) {
    let Some(renderer_data) = render_proxy.renderer_data.clone() else {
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
    if let Some(flush) =
        flight_render_wgpu::get_wgpu_render_state_runtime(state).flush_pending_draws
    {
        flush(state);
    }
    let Some((texture_bind_group, straight_alpha)) =
        resolve_wgpu_triangle_batch_texture(state, data)
    else {
        return;
    };
    let matrix = write_wgpu_render_proxy_2d_clip_matrix(state, render_proxy);
    let color_matrix = get_wgpu_render_proxy_2d_color_matrix(render_proxy);
    let mut guard = renderer_data
        .write()
        .unwrap_or_else(PoisonError::into_inner);
    let Some(batch_data) = guard
        .as_any_mut()
        .downcast_mut::<WgpuCustomShaderTriangleBatchRendererData>()
    else {
        return;
    };
    let triangles = get_wgpu_triangle_batch_render_triangles(data);
    let material = render_proxy.material.as_ref().filter(|material| {
        material.read().unwrap().material_fields().kind == CUSTOM_SHADER_MATERIAL_KIND
    });
    let Some(material) = material else {
        draw_wgpu_triangles(
            state,
            &triangles,
            &mut batch_data.stock,
            texture_bind_group.as_ref(),
            straight_alpha,
            &matrix,
            render_proxy.alpha,
            color_matrix.as_ref(),
            render_proxy.blend_mode.as_ref(),
        );
        return;
    };
    let material = material.read().unwrap();
    let Some(material) = material.as_any().downcast_ref::<CustomShaderMaterial>() else {
        return;
    };
    draw_wgpu_custom_shader_triangles(
        state,
        &triangles,
        data.attributes.as_deref(),
        material,
        &mut batch_data.custom,
        texture_bind_group.as_ref(),
        straight_alpha,
        &matrix,
        render_proxy.alpha,
        color_matrix.as_ref(),
        render_proxy.blend_mode.as_ref(),
    );
}
