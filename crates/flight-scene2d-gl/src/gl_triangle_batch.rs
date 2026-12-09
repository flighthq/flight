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
use crate::gl_quad_batch_writer::get_gl_viewport_size;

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
/// nothing rather than drawing untextured.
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
    // Pending batched quads draw first, under the blend and texture binding they were recorded with.
    let flush = state.gl_runtime.borrow().flush_pending_draws;
    if let Some(flush) = flush {
        flush(state);
    }
    let texture = match &data.texture {
        None => None,
        Some(texture) => {
            let texture = texture.read().unwrap();
            if !has_texture_source(&*texture) {
                return;
            }
            let Some(handle) = resolve_gl_texture(
                state,
                &*texture,
                Some(true),
                Some(SCENE2D_WORKING_COLOR_SPACE),
            ) else {
                return;
            };
            Some(GlTextureRealization {
                straight_alpha: current_gl_straight_alpha(state),
                texture: handle,
            })
        }
    };
    if let Some(apply_blend_mode) = state.apply_blend_mode {
        apply_blend_mode(state, render_proxy.blend_mode.as_ref());
    }
    let matrix = get_gl_triangle_batch_matrix(state, render_proxy);
    let color_matrix = get_gl_triangle_batch_color_matrix(render_proxy);
    draw_gl_triangles(
        state,
        &get_gl_triangle_batch_render_triangles(data),
        texture,
        &matrix,
        render_proxy.alpha,
        color_matrix.as_ref(),
    );
}

// The node's color adjustment as the 4x5 row-major matrix the triangle draw takes: the full matrix
// when the node carries one, else its scale/bias as a diagonal, else none.
fn get_gl_triangle_batch_color_matrix(
    render_proxy: &RenderProxy2D<GlRenderState>,
) -> Option<[f32; 20]> {
    if let Some(matrix) = render_proxy.color_matrix {
        return Some(matrix);
    }
    let scale_bias = render_proxy.color_scale_bias.as_ref()?;
    let mut out = [0.0_f32; 20];
    out[0] = scale_bias.red_scale;
    out[4] = scale_bias.red_bias;
    out[6] = scale_bias.green_scale;
    out[9] = scale_bias.green_bias;
    out[12] = scale_bias.blue_scale;
    out[14] = scale_bias.blue_bias;
    out[18] = scale_bias.alpha_scale;
    out[19] = scale_bias.alpha_bias;
    return Some(out);
}

// Column-major mat3 = projection · world transform, mapping batch-local points to clip space exactly
// as the shape mesh and quad-batch paths build it.
// flight-lint: allow(f64) 2D geometry and viewport sizes are f64 CPU values (Task Q); they narrow once into the f32 matrix uniform
fn get_gl_triangle_batch_matrix(
    state: &GlRenderState,
    render_proxy: &RenderProxy2D<GlRenderState>,
) -> [f32; 9] {
    let (width, height) = get_gl_viewport_size(state);
    let iw = 2.0 / if width == 0.0 { 1.0 } else { width };
    let ih = 2.0 / if height == 0.0 { 1.0 } else { height };
    let t = &render_proxy.transform_2d;
    return [
        (t.a * iw) as f32,
        (-t.b * ih) as f32,
        0.0,
        (t.c * iw) as f32,
        (-t.d * ih) as f32,
        0.0,
        (t.tx * iw - 1.0) as f32,
        (-t.ty * ih + 1.0) as f32,
        1.0,
    ];
}

// The batch payload as the shared triangle list, borrowing its arrays.
fn get_gl_triangle_batch_render_triangles(data: &TriangleBatchData) -> RenderTrianglesLike<'_> {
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
