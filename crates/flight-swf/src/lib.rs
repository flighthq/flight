//! flight-compiler: target-native

pub mod contract;
mod enable_swf_guards;
mod expand_swf_tag_handler_dispatch;
mod merge_swf_parse_options;
mod swf_all_tag_handlers;
mod swf_appearance;
mod swf_bitmap;
mod swf_bitmap_tag_family;
mod swf_bounded_definition;
mod swf_content_capabilities;
mod swf_control_handler;
mod swf_control_tag_family;
mod swf_define_morph_shape_handler;
mod swf_define_shape_handler;
mod swf_document;
mod swf_edit_text;
mod swf_edit_text_handler;
mod swf_filter;
mod swf_font_handler;
mod swf_font_tag_family;
mod swf_frame_action;
mod swf_frame_action_test_helper;
mod swf_header;
mod swf_header_reader;
mod swf_image_decoder;
mod swf_image_mime_type;
mod swf_image_texture;
mod swf_jpeg_bitmap_handler;
mod swf_known_tags;
mod swf_lossless_bitmap_handler;
mod swf_morph_shape;
mod swf_node;
mod swf_node_kinds;
mod swf_place_object3_handler;
mod swf_place_object_handler;
mod swf_placement_tag_family;
mod swf_primitive;
mod swf_reader;
mod swf_requirements;
mod swf_script_handler;
mod swf_script_tag_family;
mod swf_shape;
mod swf_shape_tag_family;
mod swf_sound_handler;
mod swf_sound_tag_family;
mod swf_sprite_handler;
mod swf_sprite_tag_family;
mod swf_static_text_handler;
mod swf_tag_census;
mod swf_tag_stream_test_helper;
mod swf_tag_vocabulary;
mod swf_text;
mod swf_text_tag_family;
mod swf_timeline_parse;
mod swf_video_handler;
mod swf_video_tag_family;
mod types;

pub(crate) use contract::*;

pub use crate::enable_swf_guards::*;
pub use crate::merge_swf_parse_options::*;
pub use crate::swf_all_tag_handlers::*;
pub use crate::swf_bitmap::*;
pub use crate::swf_bitmap_tag_family::*;
pub use crate::swf_content_capabilities::*;
pub use crate::swf_control_handler::*;
pub use crate::swf_control_tag_family::*;
pub use crate::swf_define_morph_shape_handler::*;
pub use crate::swf_define_shape_handler::*;
pub use crate::swf_document::{
    create_glyph_outline_sources_from_swf, create_scene2d_from_swf, create_scene2d_import_from_swf,
    create_scene2d_symbol_from_swf, read_swf_exported_symbol_names,
    register_swf_scene2d_document_importer, uncompress_swf_source,
};
pub use crate::swf_edit_text::*;
pub use crate::swf_edit_text_handler::*;
pub use crate::swf_filter::read_swf_filter_list;
pub use crate::swf_font_handler::*;
pub use crate::swf_font_tag_family::*;
pub use crate::swf_frame_action::*;
pub use crate::swf_header::*;
pub use crate::swf_image_decoder::*;
pub use crate::swf_image_mime_type::*;
pub use crate::swf_jpeg_bitmap_handler::*;
pub use crate::swf_known_tags::*;
pub use crate::swf_lossless_bitmap_handler::*;
pub use crate::swf_morph_shape::*;
pub use crate::swf_place_object_handler::*;
pub use crate::swf_place_object3_handler::*;
pub use crate::swf_placement_tag_family::*;
pub use crate::swf_script_handler::*;
pub use crate::swf_script_tag_family::*;
pub use crate::swf_shape::*;
pub use crate::swf_shape_tag_family::*;
pub use crate::swf_sound_handler::SWF_SOUND_HANDLER;
pub use crate::swf_sound_tag_family::*;
pub use crate::swf_sprite_handler::*;
pub use crate::swf_sprite_tag_family::*;
pub use crate::swf_static_text_handler::*;
pub use crate::swf_tag_vocabulary::*;
pub use crate::swf_text::*;
pub use crate::swf_text_tag_family::*;
pub use crate::swf_video_handler::*;
pub use crate::swf_video_tag_family::*;
pub use crate::types::{
    SwfContentCapabilities, SwfDocumentImport, SwfFilterListGuard, SwfHeader, SwfJpegAlphaPayload,
    SwfMorphShapePaths, SwfNodeAppearance, SwfParseOptions, SwfTagHandler, SwfTagHandlerDispatch,
    SwfTagHandlerInstantiation, SwfTagHandlerRef, SwfTagHandlerResources, SwfTagMatrix,
    SwfTagParseResult, SwfTagParseState, SwfTagPlacement, SwfTagRectangle, SwfTagTimelineState,
    SwfTimeline,
};
