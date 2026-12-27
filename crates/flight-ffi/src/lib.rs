#![allow(clippy::missing_safety_doc)]
// Async wrappers convert a settled value through the synchronous return body in place.
#![allow(clippy::redundant_closure_call)]

pub mod addon;
mod async_callback;
#[macro_use]
mod enum_conversion;
mod import_diagnostic_list;
mod owned_carrier;
#[cfg(feature = "stand-in-wgpu-host")]
mod stand_in_wgpu_host;
#[cfg(all(test, feature = "stand-in-wgpu-host"))]
mod wgpu_texture_resolver_table_runtime_test;

#[cfg(test)]
mod animation_carrier_runtime_test;
#[cfg(test)]
mod animation_clip_runtime_test;
#[cfg(test)]
mod animation_state_machine_runtime_test;
#[cfg(test)]
mod async_lent_record_runtime_test;
#[cfg(test)]
mod blob_loader_release_runtime_test;
#[cfg(test)]
mod blob_runtime_test;
#[cfg(test)]
mod by_value_ownership_test;
#[cfg(test)]
mod byte_chunk_stream_runtime_test;
#[cfg(all(test, feature = "caller-wgpu"))]
mod caller_android_window_test;
#[cfg(test)]
mod clip_guards_runtime_test;
#[cfg(test)]
mod constant_value_projection_runtime_test;
#[cfg(test)]
mod declared_instantiation_test;
#[cfg(test)]
mod effect_field_roles_runtime_test;
#[cfg(test)]
mod enum_parameter_test;
#[cfg(test)]
mod file_dialog_operations_runtime_test;
#[cfg(test)]
mod font_formats_carrier_runtime_test;
#[cfg(all(test, feature = "host-net", feature = "host-text"))]
mod font_url_fetch_runtime_test;
#[cfg(test)]
mod generic_carrier_test;
#[cfg(test)]
mod gizmo_camera_identity_runtime_test;
#[cfg(test)]
mod glyph_rasterizer_backend_runtime_test;
#[cfg(test)]
mod hit_test_claim_runtime_test;
#[cfg(test)]
mod host_loan_test_support;
#[cfg(all(test, feature = "host-sdl"))]
mod host_sdl_gl_seam_test;
#[cfg(all(test, feature = "host-headless"))]
mod host_seam_runtime_test;
#[cfg(test)]
mod interaction_reentry_runtime_test;
#[cfg(test)]
mod interaction_signal_runtime_test;
#[cfg(test)]
mod log_serializer_runtime_test;
#[cfg(test)]
mod material_of_kind_runtime_test;
#[cfg(test)]
mod media_carrier_runtime_test;
#[cfg(test)]
mod midi_carrier_runtime_test;
#[cfg(test)]
mod movieclip_carrier_runtime_test;
#[cfg(test)]
mod node_handle_runtime_test;
#[cfg(test)]
mod notification_identity_runtime_test;
#[cfg(test)]
mod owned_list_runtime_test;
#[cfg(test)]
mod physics_3d_borrowed_state_runtime_test;
#[cfg(test)]
mod physics_3d_joint_solver_runtime_test;
#[cfg(test)]
mod physics_joint_field_view_runtime_test;
#[cfg(test)]
mod record_list_element_runtime_test;
#[cfg(test)]
mod render_pass_bracket_runtime_test;
#[cfg(test)]
mod renderer_handles_runtime_test;
#[cfg(test)]
mod rive_core_object_handler_runtime_test;
#[cfg(test)]
mod scene2d_formats_carrier_runtime_test;
#[cfg(test)]
mod scene2d_resources_carrier_runtime_test;
#[cfg(test)]
mod scene3d_formats_carrier_runtime_test;
#[cfg(test)]
mod scene3d_resource_loading_runtime_test;
#[cfg(test)]
mod scene3d_resources_carrier_runtime_test;
#[cfg(test)]
mod scene_document_carrier_runtime_test;
#[cfg(test)]
mod shape_bounds_context_test;
#[cfg(test)]
mod signal_connection_runtime_test;
#[cfg(test)]
mod skeleton2d_carrier_runtime_test;
#[cfg(test)]
mod skeleton2d_json_analyzer_runtime_test;
#[cfg(test)]
mod skeleton3d_carrier_runtime_test;
#[cfg(test)]
mod skeleton3d_joint_cloner_runtime_test;
#[cfg(test)]
mod spine_binary_parser_runtime_test;
#[cfg(test)]
mod statechart_guard_state_runtime_test;
#[cfg(test)]
mod storage_migration_runtime_test;
#[cfg(test)]
mod swf_carrier_runtime_test;
#[cfg(test)]
mod task_k_runtime_test;
#[cfg(test)]
mod task_m_runtime_test;
#[cfg(test)]
mod text_measure_function_runtime_test;
#[cfg(test)]
mod tile_format_entry_runtime_test;
#[cfg(test)]
mod tiled_tileset_layout_runtime_test;
#[cfg(test)]
mod union_all_paths_runtime_test;
#[cfg(all(test, feature = "host-headless"))]
mod wgpu_texture_handle_runtime_test;
#[cfg(all(test, feature = "host-headless", feature = "host-winit"))]
mod winit_lent_carriers_test;

include!(concat!(env!("OUT_DIR"), "/ffi_generated.rs"));
