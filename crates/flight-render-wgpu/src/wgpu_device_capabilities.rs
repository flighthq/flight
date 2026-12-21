//! flight-compiler: rust-only
//! Queries the native wgpu device behind a host handle.
//! Read-only snapshots for choosing a path before allocating render resources.

use flight_host::WgpuDevice;

use crate::types::WgpuNativeDevice;

/// Limits enabled on the requested device. Buffer capacities and binding sizes are in bytes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct WgpuDeviceLimits {
    pub max_texture_dimension_1d: u32,
    pub max_texture_dimension_2d: u32,
    pub max_texture_dimension_3d: u32,
    pub max_texture_array_layers: u32,
    pub max_bind_groups: u32,
    pub max_bind_groups_plus_vertex_buffers: u32,
    pub max_bindings_per_bind_group: u32,
    pub max_dynamic_uniform_buffers_per_pipeline_layout: u32,
    pub max_dynamic_storage_buffers_per_pipeline_layout: u32,
    pub max_sampled_textures_per_shader_stage: u32,
    pub max_samplers_per_shader_stage: u32,
    pub max_storage_buffers_per_shader_stage: u32,
    pub max_storage_textures_per_shader_stage: u32,
    pub max_uniform_buffers_per_shader_stage: u32,
    pub max_binding_array_elements_per_shader_stage: u32,
    pub max_binding_array_acceleration_structure_elements_per_shader_stage: u32,
    pub max_binding_array_sampler_elements_per_shader_stage: u32,
    pub max_uniform_buffer_binding_size: u64,
    pub max_storage_buffer_binding_size: u64,
    pub max_vertex_buffers: u32,
    pub max_buffer_size: u64,
    pub max_vertex_attributes: u32,
    pub max_vertex_buffer_array_stride: u32,
    pub max_inter_stage_shader_variables: u32,
    pub min_uniform_buffer_offset_alignment: u32,
    pub min_storage_buffer_offset_alignment: u32,
    pub max_color_attachments: u32,
    pub max_color_attachment_bytes_per_sample: u32,
    pub max_compute_workgroup_storage_size: u32,
    pub max_compute_invocations_per_workgroup: u32,
    pub max_compute_workgroup_size_x: u32,
    pub max_compute_workgroup_size_y: u32,
    pub max_compute_workgroup_size_z: u32,
    pub max_compute_workgroups_per_dimension: u32,
    pub max_immediate_size: u32,
    pub max_non_sampler_bindings: u32,
    pub max_task_workgroup_total_count: u32,
    pub max_task_workgroups_per_dimension: u32,
    pub max_mesh_workgroup_total_count: u32,
    pub max_mesh_workgroups_per_dimension: u32,
    pub max_task_invocations_per_workgroup: u32,
    pub max_task_invocations_per_dimension: u32,
    pub max_mesh_invocations_per_workgroup: u32,
    pub max_mesh_invocations_per_dimension: u32,
    pub max_task_payload_size: u32,
    pub max_mesh_output_vertices: u32,
    pub max_mesh_output_primitives: u32,
    pub max_mesh_output_layers: u32,
    pub max_mesh_multiview_view_count: u32,
    pub max_blas_primitive_count: u32,
    pub max_blas_geometry_count: u32,
    pub max_tlas_instance_count: u32,
    pub max_acceleration_structures_per_shader_stage: u32,
    pub max_buffers_and_acceleration_structures_per_shader_stage: u32,
    pub max_multiview_view_count: u32,
    pub max_ray_dispatch_count: u32,
    pub max_ray_recursion_depth: u32,
}

/// Named capabilities of the adapter behind this device. A true flag indicates support.
/// Shader model is 2, 4 or 5. Compliance also takes the shader model and downlevel limits into account.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct WgpuDeviceDownlevelFlags {
    pub webgpu_compliant: bool,
    pub shader_model: u32,
    pub compute_shaders: bool,
    pub fragment_writable_storage: bool,
    pub indirect_execution: bool,
    pub base_vertex: bool,
    pub read_only_depth_stencil: bool,
    pub non_power_of_two_mipmapped_textures: bool,
    pub cube_array_textures: bool,
    pub comparison_samplers: bool,
    pub independent_blend: bool,
    pub vertex_storage: bool,
    pub anisotropic_filtering: bool,
    pub fragment_storage: bool,
    pub multisampled_shading: bool,
    pub depth_texture_and_buffer_copies: bool,
    pub webgpu_texture_format_support: bool,
    pub buffer_bindings_not_16_byte_aligned: bool,
    pub unrestricted_index_buffer: bool,
    pub full_draw_index_uint32: bool,
    pub depth_bias_clamp: bool,
    pub view_formats: bool,
    pub unrestricted_external_texture_copies: bool,
    pub surface_view_formats: bool,
    pub nonblocking_query_resolve: bool,
    pub shader_f16_in_f32: bool,
    pub msl2_1: bool,
    pub texture_compression: bool,
}

/// Reads the granted device limits, which may be lower than the adapter maxima.
/// No render state, shader or pipeline is created. A foreign payload returns None.
// flight-lint: allow(conform-extra) D17: snapshots the opaque native wgpu device; TS reads GPUDevice.limits directly
pub fn get_wgpu_device_limits(device: &WgpuDevice) -> Option<WgpuDeviceLimits> {
    let native = device.handle.downcast_ref::<WgpuNativeDevice>()?;
    let limits = native.device.limits();
    Some(WgpuDeviceLimits {
        max_texture_dimension_1d: limits.max_texture_dimension_1d,
        max_texture_dimension_2d: limits.max_texture_dimension_2d,
        max_texture_dimension_3d: limits.max_texture_dimension_3d,
        max_texture_array_layers: limits.max_texture_array_layers,
        max_bind_groups: limits.max_bind_groups,
        max_bind_groups_plus_vertex_buffers: limits.max_bind_groups_plus_vertex_buffers,
        max_bindings_per_bind_group: limits.max_bindings_per_bind_group,
        max_dynamic_uniform_buffers_per_pipeline_layout: limits
            .max_dynamic_uniform_buffers_per_pipeline_layout,
        max_dynamic_storage_buffers_per_pipeline_layout: limits
            .max_dynamic_storage_buffers_per_pipeline_layout,
        max_sampled_textures_per_shader_stage: limits.max_sampled_textures_per_shader_stage,
        max_samplers_per_shader_stage: limits.max_samplers_per_shader_stage,
        max_storage_buffers_per_shader_stage: limits.max_storage_buffers_per_shader_stage,
        max_storage_textures_per_shader_stage: limits.max_storage_textures_per_shader_stage,
        max_uniform_buffers_per_shader_stage: limits.max_uniform_buffers_per_shader_stage,
        max_binding_array_elements_per_shader_stage: limits
            .max_binding_array_elements_per_shader_stage,
        max_binding_array_acceleration_structure_elements_per_shader_stage: limits
            .max_binding_array_acceleration_structure_elements_per_shader_stage,
        max_binding_array_sampler_elements_per_shader_stage: limits
            .max_binding_array_sampler_elements_per_shader_stage,
        max_uniform_buffer_binding_size: limits.max_uniform_buffer_binding_size,
        max_storage_buffer_binding_size: limits.max_storage_buffer_binding_size,
        max_vertex_buffers: limits.max_vertex_buffers,
        max_buffer_size: limits.max_buffer_size,
        max_vertex_attributes: limits.max_vertex_attributes,
        max_vertex_buffer_array_stride: limits.max_vertex_buffer_array_stride,
        max_inter_stage_shader_variables: limits.max_inter_stage_shader_variables,
        min_uniform_buffer_offset_alignment: limits.min_uniform_buffer_offset_alignment,
        min_storage_buffer_offset_alignment: limits.min_storage_buffer_offset_alignment,
        max_color_attachments: limits.max_color_attachments,
        max_color_attachment_bytes_per_sample: limits.max_color_attachment_bytes_per_sample,
        max_compute_workgroup_storage_size: limits.max_compute_workgroup_storage_size,
        max_compute_invocations_per_workgroup: limits.max_compute_invocations_per_workgroup,
        max_compute_workgroup_size_x: limits.max_compute_workgroup_size_x,
        max_compute_workgroup_size_y: limits.max_compute_workgroup_size_y,
        max_compute_workgroup_size_z: limits.max_compute_workgroup_size_z,
        max_compute_workgroups_per_dimension: limits.max_compute_workgroups_per_dimension,
        max_immediate_size: limits.max_immediate_size,
        max_non_sampler_bindings: limits.max_non_sampler_bindings,
        max_task_workgroup_total_count: limits.max_task_workgroup_total_count,
        max_task_workgroups_per_dimension: limits.max_task_workgroups_per_dimension,
        max_mesh_workgroup_total_count: limits.max_mesh_workgroup_total_count,
        max_mesh_workgroups_per_dimension: limits.max_mesh_workgroups_per_dimension,
        max_task_invocations_per_workgroup: limits.max_task_invocations_per_workgroup,
        max_task_invocations_per_dimension: limits.max_task_invocations_per_dimension,
        max_mesh_invocations_per_workgroup: limits.max_mesh_invocations_per_workgroup,
        max_mesh_invocations_per_dimension: limits.max_mesh_invocations_per_dimension,
        max_task_payload_size: limits.max_task_payload_size,
        max_mesh_output_vertices: limits.max_mesh_output_vertices,
        max_mesh_output_primitives: limits.max_mesh_output_primitives,
        max_mesh_output_layers: limits.max_mesh_output_layers,
        max_mesh_multiview_view_count: limits.max_mesh_multiview_view_count,
        max_blas_primitive_count: limits.max_blas_primitive_count,
        max_blas_geometry_count: limits.max_blas_geometry_count,
        max_tlas_instance_count: limits.max_tlas_instance_count,
        max_acceleration_structures_per_shader_stage: limits
            .max_acceleration_structures_per_shader_stage,
        max_buffers_and_acceleration_structures_per_shader_stage: limits
            .max_buffers_and_acceleration_structures_per_shader_stage,
        max_multiview_view_count: limits.max_multiview_view_count,
        max_ray_dispatch_count: limits.max_ray_dispatch_count,
        max_ray_recursion_depth: limits.max_ray_recursion_depth,
    })
}

/// Reads the opening adapter's capabilities without requesting another adapter.
/// Returns None for a foreign payload or a host that supplied no adapter information.
// flight-lint: allow(conform-extra) D17: wgpu-native downlevel capabilities have no WebGPU counterpart
pub fn get_wgpu_device_downlevel_flags(device: &WgpuDevice) -> Option<WgpuDeviceDownlevelFlags> {
    let native = device.handle.downcast_ref::<WgpuNativeDevice>()?;
    let caps = native.downlevel.as_ref()?;
    let flags = caps.flags;
    Some(WgpuDeviceDownlevelFlags {
        webgpu_compliant: caps.is_webgpu_compliant(),
        shader_model: match caps.shader_model {
            wgpu::ShaderModel::Sm2 => 2,
            wgpu::ShaderModel::Sm4 => 4,
            wgpu::ShaderModel::Sm5 => 5,
        },
        compute_shaders: flags.contains(wgpu::DownlevelFlags::COMPUTE_SHADERS),
        fragment_writable_storage: flags.contains(wgpu::DownlevelFlags::FRAGMENT_WRITABLE_STORAGE),
        indirect_execution: flags.contains(wgpu::DownlevelFlags::INDIRECT_EXECUTION),
        base_vertex: flags.contains(wgpu::DownlevelFlags::BASE_VERTEX),
        read_only_depth_stencil: flags.contains(wgpu::DownlevelFlags::READ_ONLY_DEPTH_STENCIL),
        non_power_of_two_mipmapped_textures: flags
            .contains(wgpu::DownlevelFlags::NON_POWER_OF_TWO_MIPMAPPED_TEXTURES),
        cube_array_textures: flags.contains(wgpu::DownlevelFlags::CUBE_ARRAY_TEXTURES),
        comparison_samplers: flags.contains(wgpu::DownlevelFlags::COMPARISON_SAMPLERS),
        independent_blend: flags.contains(wgpu::DownlevelFlags::INDEPENDENT_BLEND),
        vertex_storage: flags.contains(wgpu::DownlevelFlags::VERTEX_STORAGE),
        anisotropic_filtering: flags.contains(wgpu::DownlevelFlags::ANISOTROPIC_FILTERING),
        fragment_storage: flags.contains(wgpu::DownlevelFlags::FRAGMENT_STORAGE),
        multisampled_shading: flags.contains(wgpu::DownlevelFlags::MULTISAMPLED_SHADING),
        depth_texture_and_buffer_copies: flags
            .contains(wgpu::DownlevelFlags::DEPTH_TEXTURE_AND_BUFFER_COPIES),
        webgpu_texture_format_support: flags
            .contains(wgpu::DownlevelFlags::WEBGPU_TEXTURE_FORMAT_SUPPORT),
        buffer_bindings_not_16_byte_aligned: flags
            .contains(wgpu::DownlevelFlags::BUFFER_BINDINGS_NOT_16_BYTE_ALIGNED),
        unrestricted_index_buffer: flags.contains(wgpu::DownlevelFlags::UNRESTRICTED_INDEX_BUFFER),
        full_draw_index_uint32: flags.contains(wgpu::DownlevelFlags::FULL_DRAW_INDEX_UINT32),
        depth_bias_clamp: flags.contains(wgpu::DownlevelFlags::DEPTH_BIAS_CLAMP),
        view_formats: flags.contains(wgpu::DownlevelFlags::VIEW_FORMATS),
        unrestricted_external_texture_copies: flags
            .contains(wgpu::DownlevelFlags::UNRESTRICTED_EXTERNAL_TEXTURE_COPIES),
        surface_view_formats: flags.contains(wgpu::DownlevelFlags::SURFACE_VIEW_FORMATS),
        nonblocking_query_resolve: flags.contains(wgpu::DownlevelFlags::NONBLOCKING_QUERY_RESOLVE),
        shader_f16_in_f32: flags.contains(wgpu::DownlevelFlags::SHADER_F16_IN_F32),
        msl2_1: flags.contains(wgpu::DownlevelFlags::MSL2_1),
        texture_compression: flags.contains(wgpu::DownlevelFlags::TEXTURE_COMPRESSION),
    })
}
