//! flight-compiler: target-native

//! Backend-neutral render contracts: generic state/renderer dispatch, caller-owned proxy stores,
//! render queues and targets, diagnostics, and 2D/3D scene preparation.

mod enable_color_adjustment_guards;
mod enable_color_adjustments;
mod enable_scene_render_guards;
mod explain_scene2d_coverage;
mod explain_scene2d_pipeline_coverage;
mod explain_scene2d_render;
mod explain_scene3d_pipeline_coverage;
mod image_surface;
mod merge_render_options;
mod render_appearance;
mod render_cache;
mod render_material;
mod render_proxy;
mod render_proxy_adapter;
mod render_queue;
mod render_registry_guards;
mod render_registry_signals;
mod render_state;
mod render_target;
mod render_texture;
mod render_transform2d;
mod render_triangles;
mod render_view;
mod render_viewport;
mod renderer;
mod scene2d_working_color_space;
mod scene_render;
mod types;

pub mod contract;

// Public lane: the pinned TS contract. The empty descriptor constructor is a native carrier seam
// and stays under `contract`, where the FFI generator can expose it without widening this lane.
pub use contract::{RenderCacheAdapterSignals, RenderRegistrySignals};
pub use enable_color_adjustment_guards::*;
pub use enable_color_adjustments::*;
pub use enable_scene_render_guards::*;
pub use explain_scene2d_coverage::*;
pub use explain_scene2d_pipeline_coverage::*;
pub use explain_scene2d_render::*;
pub use explain_scene3d_pipeline_coverage::*;
pub use image_surface::*;
pub use merge_render_options::*;
pub use render_appearance::*;
pub use render_cache::*;
pub use render_material::*;
pub use render_proxy::*;
pub use render_proxy_adapter::*;
pub use render_queue::*;
pub use render_registry_guards::*;
pub use render_registry_signals::*;
pub use render_state::*;
pub use render_target::{
    compute_render_cache_transform, compute_render_target_size,
    compute_scene_2d_render_target_transform, explain_render_target_axes,
    resolve_render_target_descriptor,
};
pub use render_texture::*;
pub use render_transform2d::*;
pub use render_view::{RenderView, RenderViewTarget, create_render_view, resize_render_view};
pub use render_viewport::*;
pub use renderer::*;
pub use scene_render::*;
pub use scene2d_working_color_space::*;
pub use types::*;
