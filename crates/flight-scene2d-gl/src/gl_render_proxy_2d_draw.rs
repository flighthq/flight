//! flight-compiler: target-native

//! Per-node draw parameters shared by the triangle-list renderers (TS `glRenderProxy2DDraw.ts`): the
//! node's clip matrix and its color adjustment as a 4x5 matrix.

// flight-lint: allow-file(contract-vocabulary) D17 helpers read the backend-typed render proxy and thread-bound render-gl state

use flight_render::RenderProxy2D;
use flight_render_gl::GlRenderState;

use crate::gl_quad_batch_writer::get_gl_viewport_size;

/// The node's color adjustment as the 4x5 row-major matrix the triangle draws take (TS
/// `getGlRenderProxy2DColorMatrix`): the full matrix when the node carries one, else its scale/bias as
/// a diagonal, else none.
pub fn get_gl_render_proxy_2d_color_matrix(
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

/// The column-major mat3 = projection · world transform (TS `writeGlRenderProxy2DClipMatrix`), mapping
/// node-local points to clip space exactly as the shape mesh and quad-batch paths build it.
// flight-lint: allow(f64) 2D geometry and viewport sizes are f64 CPU values (Task Q); they narrow once into the f32 matrix uniform
pub fn write_gl_render_proxy_2d_clip_matrix(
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
