//! flight-compiler: target-native

// flight-lint: conform-skip(acquireTestCanvasSurface, createCanvasRenderState, createCanvasRenderStateWithoutPass, createCanvasTextureRenderTarget) canvasEffectTestSupport.ts is the TS tests' DOM canvas fixture; the Rust tests' native canvas fixture is tests/support.rs

//! Canvas 2D recipes for Flight render effects: the CSS-filter, draw-op and image-data
//! compositing pipeline over a host Canvas 2D context, and the per-state registry its runners
//! dispatch through.

mod canvas_bevel_effect;
mod canvas_blend_effect;
mod canvas_bloom_effect;
mod canvas_blur_effect;
mod canvas_color_lut_pass;
mod canvas_color_matrix_pass;
mod canvas_composite_effect;
mod canvas_drop_shadow_effect;
mod canvas_effect_compositing;
mod canvas_effect_drop_shadow_css;
mod canvas_effect_registry;
mod canvas_effect_state;
mod canvas_film_grain_effect;
mod canvas_gradient_bevel_effect;
mod canvas_gradient_glow_effect;
mod canvas_gradient_ramp;
mod canvas_inner_glow_effect;
mod canvas_inner_shadow_effect;
mod canvas_lens_distortion_effect;
mod canvas_outer_glow_effect;
mod canvas_pixelate_effect;
mod canvas_posterize_effect;
mod canvas_render_texture_effect;
mod canvas_scanlines_effect;
mod canvas_source_mode_compositing;
mod canvas_tilt_shift_effect;
mod canvas_vignette_effect;
mod types;

pub use crate::canvas_bevel_effect::*;
pub use crate::canvas_blend_effect::*;
pub use crate::canvas_bloom_effect::*;
pub use crate::canvas_blur_effect::*;
pub use crate::canvas_color_lut_pass::*;
pub use crate::canvas_color_matrix_pass::*;
pub use crate::canvas_composite_effect::*;
pub use crate::canvas_drop_shadow_effect::*;
pub use crate::canvas_effect_compositing::*;
pub use crate::canvas_effect_drop_shadow_css::*;
pub use crate::canvas_effect_registry::*;
pub use crate::canvas_effect_state::*;
pub use crate::canvas_film_grain_effect::*;
pub use crate::canvas_gradient_bevel_effect::*;
pub use crate::canvas_gradient_glow_effect::*;
pub use crate::canvas_gradient_ramp::*;
pub use crate::canvas_inner_glow_effect::*;
pub use crate::canvas_inner_shadow_effect::*;
pub use crate::canvas_lens_distortion_effect::*;
pub use crate::canvas_outer_glow_effect::*;
pub use crate::canvas_pixelate_effect::*;
pub use crate::canvas_posterize_effect::*;
pub use crate::canvas_render_texture_effect::*;
pub use crate::canvas_scanlines_effect::*;
pub use crate::canvas_source_mode_compositing::*;
pub use crate::canvas_tilt_shift_effect::*;
pub use crate::canvas_vignette_effect::*;
pub use crate::types::*;
