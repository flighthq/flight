//! flight-compiler: target-native

//! Per-node draw parameters shared by the triangle-list renderers (TS `wgpuRenderProxy2DDraw.ts`):
//! the node's clip matrix and its color adjustment as a 4x5 matrix.

// flight-lint: allow-file(contract-vocabulary) D17 helpers read the backend-typed render proxy and wgpu render state

use flight_materials::CUSTOM_SHADER_MATERIAL_KIND;
use flight_render::{RenderProxy2D, RenderRegistryTable, emit_render_registry_miss};
use flight_render_wgpu::{WgpuRenderState, get_wgpu_render_pass_viewport};

/// The node's color adjustment as the 4x5 row-major matrix the triangle draws take (TS
/// `getWgpuRenderProxy2DColorMatrix`): the full matrix when the node carries one, else its scale/bias
/// as a diagonal, else none.
pub fn get_wgpu_render_proxy_2d_color_matrix(
    render_proxy: &RenderProxy2D<WgpuRenderState>,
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

/// Whether a stock renderer must leave this node undrawn because it carries a CustomShaderMaterial:
/// that material names a program only the custom-shader batch renderer composes, so the stock path
/// neither runs it nor substitutes its own shading. Reports the miss like any unresolved material.
pub(crate) fn reject_wgpu_render_proxy_2d_custom_shader_material(
    state: &mut WgpuRenderState,
    render_proxy: &RenderProxy2D<WgpuRenderState>,
) -> bool {
    let custom = render_proxy.material.as_ref().is_some_and(|material| {
        return material.read().unwrap().material_fields().kind == CUSTOM_SHADER_MATERIAL_KIND;
    });
    if custom {
        emit_render_registry_miss(
            state,
            RenderRegistryTable::MaterialRenderer,
            CUSTOM_SHADER_MATERIAL_KIND.to_string(),
        );
    }
    return custom;
}

/// The column-major mat3 = projection · world transform over the open pass's viewport (TS
/// `writeWgpuRenderProxy2DClipMatrix`), mapping node-local points to the clip space the shape mesh and
/// quad paths build.
// flight-lint: allow(f64) 2D geometry is f64 CPU values (Task Q); it narrows once into the f32 matrix uniform
pub fn write_wgpu_render_proxy_2d_clip_matrix(
    state: &WgpuRenderState,
    render_proxy: &RenderProxy2D<WgpuRenderState>,
) -> [f32; 9] {
    let viewport = get_wgpu_render_pass_viewport(state);
    let iw = 2.0
        / if viewport.width != 0.0 {
            f64::from(viewport.width)
        } else {
            1.0
        };
    let ih = 2.0
        / if viewport.height != 0.0 {
            f64::from(viewport.height)
        } else {
            1.0
        };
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
