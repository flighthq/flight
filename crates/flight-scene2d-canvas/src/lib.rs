//! flight-compiler: target-native

//! Canvas 2D rendering for Flight scenes: replays scene graph content into a host Canvas 2D
//! context. Shapes come first: their command streams replay through a per-render-state command
//! set, and `create_canvas_shape_rasterizer` lends that replay to the GL and WGPU backends for the
//! fills they cannot tessellate.

mod canvas_atlas_region;
mod canvas_bitmap_text;
mod canvas_bitmap_texture_resolver;
mod canvas_cache;
mod canvas_clip;
mod canvas_clip_rectangle;
mod canvas_fill_pattern;
mod canvas_image_texture_resolver;
mod canvas_materials;
mod canvas_node2d;
mod canvas_particle_emitter2d;
mod canvas_quad_batch;
mod canvas_quad_material_registry;
mod canvas_render_pass;
mod canvas_render_state;
mod canvas_render_surface;
mod canvas_render_target;
mod canvas_render_texture;
mod canvas_render_texture_pool;
mod canvas_render_texture_resolver;
mod canvas_rich_text;
mod canvas_scale9_mapper;
mod canvas_scale9_shape;
mod canvas_scale9_sprite;
mod canvas_scale9_sprite_slices;
mod canvas_shape;
mod canvas_shape_command_table;
mod canvas_shape_commands;
mod canvas_shape_rasterizer;
mod canvas_shape_registry;
mod canvas_sprite;
mod canvas_text_input;
mod canvas_text_label;
mod canvas_text_measure;
mod canvas_texture_resolver;
mod canvas_texture_view;
mod canvas_texture_window_source;
mod canvas_tilemap;
mod canvas_transform;
mod types;

pub use crate::canvas_atlas_region::*;
pub use crate::canvas_bitmap_text::*;
pub use crate::canvas_bitmap_texture_resolver::*;
pub use crate::canvas_cache::*;
pub use crate::canvas_clip::*;
pub use crate::canvas_clip_rectangle::*;
pub use crate::canvas_fill_pattern::*;
pub use crate::canvas_image_texture_resolver::*;
pub use crate::canvas_materials::*;
pub use crate::canvas_node2d::*;
pub use crate::canvas_particle_emitter2d::*;
pub use crate::canvas_quad_batch::*;
pub use crate::canvas_quad_material_registry::*;
pub use crate::canvas_render_pass::*;
pub use crate::canvas_render_state::*;
pub use crate::canvas_render_surface::*;
pub use crate::canvas_render_target::*;
pub use crate::canvas_render_texture::*;
pub use crate::canvas_render_texture_pool::*;
pub use crate::canvas_render_texture_resolver::*;
pub use crate::canvas_rich_text::*;
pub use crate::canvas_scale9_mapper::*;
pub use crate::canvas_scale9_shape::*;
pub use crate::canvas_scale9_sprite::*;
pub use crate::canvas_scale9_sprite_slices::*;
pub use crate::canvas_shape::*;
pub use crate::canvas_shape_command_table::*;
pub use crate::canvas_shape_commands::*;
pub use crate::canvas_shape_rasterizer::*;
pub use crate::canvas_shape_registry::*;
pub use crate::canvas_sprite::*;
pub use crate::canvas_text_input::*;
pub use crate::canvas_text_label::*;
pub use crate::canvas_text_measure::*;
pub use crate::canvas_texture_resolver::*;
pub use crate::canvas_texture_view::*;
pub use crate::canvas_texture_window_source::*;
pub use crate::canvas_tilemap::*;
pub use crate::canvas_transform::*;
pub use crate::types::*;
