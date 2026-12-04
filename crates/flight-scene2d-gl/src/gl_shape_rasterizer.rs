//! flight-compiler: target-native

use flight_render_gl::GlRenderState;

use crate::types::GlShapeRasterizer;

pub fn get_gl_shape_rasterizer(state: &GlRenderState) -> Option<GlShapeRasterizer> {
    return state.gl_registries.shape_rasterizer.clone();
}

// Installs the fallback that draws fills the mesh path cannot express. Registration is the opt-in: a
// state without one draws its solid shapes and reports the rest as a registry miss, and nothing here
// reaches for a rasterizer the caller did not name. Pass None to remove one.
pub fn register_gl_shape_rasterizer(
    state: &mut GlRenderState,
    rasterizer: Option<GlShapeRasterizer>,
) {
    state.gl_registries.shape_rasterizer = rasterizer;
}
