//! flight-compiler: target-native

//! The opt-in TriangleBatch renderer for WebGPU (TS `wgpuTriangleBatch.ts`): one indexed draw per
//! batch through render-wgpu's shared triangle draw, with one buffer set per node.

// flight-lint: allow-file(contract-vocabulary) D17 node renderers are backend-typed dispatch tables over the wgpu render state

use std::sync::{Arc, PoisonError, RwLock};

use flight_entity::allocate_entity;
use flight_node::{NodeRef, RendererDataRef};
use flight_render::{
    NodeRenderer, RenderProxy2D, RenderTriangleCulling, RenderTrianglesLike,
    SCENE2D_WORKING_COLOR_SPACE,
};
use flight_render_wgpu::contract::{
    dispose_wgpu_triangles_buffers, draw_wgpu_triangles, resolve_wgpu_texture_sampler_bind_group,
};
use flight_render_wgpu::{WgpuRenderState, get_wgpu_render_state_runtime, resolve_wgpu_texture};
use flight_texture::{TextureUvTransform, has_texture_source};
use flight_trianglebatch::{TriangleBatch, TriangleBatchCulling, TriangleBatchData};

use crate::types::WgpuTriangleBatchRendererData;
use crate::wgpu_render_proxy_2d_draw::{
    reject_wgpu_render_proxy_2d_custom_shader_material,
    get_wgpu_render_proxy_2d_color_matrix, write_wgpu_render_proxy_2d_clip_matrix,
};

/// The opt-in TriangleBatch renderer (TS `wgpuTriangleBatchRenderer`): register it against
/// `TRIANGLE_BATCH_KIND`. It keeps one buffer set per node, so batches drawn in one pass never
/// share a stream.
pub static WGPU_TRIANGLE_BATCH_RENDERER: NodeRenderer<WgpuRenderState> = NodeRenderer {
    format: None,
    create_data: create_wgpu_triangle_batch_data,
    destroy_data: Some(destroy_wgpu_triangle_batch_data),
    is_dirty: None,
    submit: draw_wgpu_triangle_batch,
};

/// A TriangleBatch's per-node GPU buffers, allocated empty and filled by its first draw (TS
/// `createWgpuTriangleBatchData`).
pub fn create_wgpu_triangle_batch_data(
    _state: &mut WgpuRenderState,
    _source: &NodeRef,
) -> Option<RendererDataRef> {
    let out: WgpuTriangleBatchRendererData = allocate_entity();
    return Some(Arc::new(RwLock::new(out)));
}

/// Retires a TriangleBatch's per-node GPU buffers (TS `destroyWgpuTriangleBatchData`).
pub fn destroy_wgpu_triangle_batch_data(state: &mut WgpuRenderState, data: RendererDataRef) {
    let mut guard = data.write().unwrap_or_else(PoisonError::into_inner);
    if let Some(batch_data) = guard
        .as_any_mut()
        .downcast_mut::<WgpuTriangleBatchRendererData>()
    {
        dispose_wgpu_triangles_buffers(state, &mut batch_data.buffers);
    }
}

/// Draws a TriangleBatch in one indexed WebGPU draw through `draw_wgpu_triangles` (TS
/// `drawWgpuTriangleBatch`): node transform, alpha, blend mode and color adjustment applied, the
/// texture (when set) sampled with its own sampler. A batch whose texture has no source yet draws
/// nothing rather than drawing untextured, and a batch carrying a CustomShaderMaterial draws nothing
/// (register `WGPU_CUSTOM_SHADER_TRIANGLE_BATCH_RENDERER` to run it).
pub fn draw_wgpu_triangle_batch(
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
    if reject_wgpu_render_proxy_2d_custom_shader_material(state, render_proxy) {
        return;
    }
    // Pending batched quads draw first, under the state they were recorded with.
    if let Some(flush) = get_wgpu_render_state_runtime(state).flush_pending_draws {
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
        .downcast_mut::<WgpuTriangleBatchRendererData>()
    else {
        return;
    };
    draw_wgpu_triangles(
        state,
        &get_wgpu_triangle_batch_render_triangles(data),
        &mut batch_data.buffers,
        texture_bind_group.as_ref(),
        straight_alpha,
        &matrix,
        render_proxy.alpha,
        color_matrix.as_ref(),
        render_proxy.blend_mode.as_ref(),
    );
}

// The batch payload as the shared triangle list, borrowing its arrays.
pub(crate) fn get_wgpu_triangle_batch_render_triangles(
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

// The batch texture's sampler bind group and alpha interpretation, `(None, false)` for an untextured
// batch, or `None` while the texture has no source or realization yet, which skips the draw.
pub(crate) fn resolve_wgpu_triangle_batch_texture(
    state: &mut WgpuRenderState,
    data: &TriangleBatchData,
) -> Option<(Option<wgpu::BindGroup>, bool)> {
    let Some(texture) = &data.texture else {
        return Some((None, false));
    };
    let texture = texture.read().unwrap();
    if !has_texture_source(&*texture) {
        return None;
    }
    let entry = resolve_wgpu_texture(
        state,
        &*texture,
        Some(true),
        Some(SCENE2D_WORKING_COLOR_SPACE),
    )?;
    let straight_alpha = entry.read().unwrap().straight_alpha.unwrap_or(false);
    let bind_group =
        resolve_wgpu_texture_sampler_bind_group(state, &entry, &texture.texture_fields().sampler);
    return Some((Some(bind_group), straight_alpha));
}
