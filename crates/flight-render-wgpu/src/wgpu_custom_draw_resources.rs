//! flight-compiler: target-native

// flight-lint: allow-file(contract-vocabulary) D17: caller resources are native wgpu values, and descriptors carry native wgpu enums
//! Caller-owned resources and validated commands for a custom draw (TS
//! `wgpuCustomDrawResources.ts`). Buffers, shader modules, samplers and texture views are native
//! `wgpu` values; bind group layouts, bind groups and render pipelines are native values paired with
//! the shape a draw is checked against. Every creation runs under a device validation scope, so a
//! refused descriptor returns `None` instead of reaching the device's error handler. Every command
//! is checked on the CPU against what the draw has bound before it is recorded, so nothing invalid
//! reaches Flight's shared pass encoder. Recorded commands own clones of the native values they
//! use, so dropping a resource never invalidates recorded work.

use std::sync::Arc;

use flight_entity::{Uint8Array, Uint32Array};

use crate::types::*;
use crate::wgpu_render_pass::{WgpuCustomDraw, get_wgpu_custom_draw_target};
use crate::wgpu_render_state::get_wgpu_render_state_native_device;

/// Creates a texture a caller-owned target attaches (TS `createWgpuAttachmentTexture`): `width` by
/// `height`, one layer and one mip level, in a color or depth-stencil `format`, with `sample_count`
/// 1 or 4. A single-sample texture can also be sampled, and a single-sample color one copied from;
/// a multisampled one is only attached. A zero or over-limit extent, a compressed format, a format
/// this device cannot render or multisample, another sample count, a device validation error or a
/// contained panic returns `None`.
pub fn create_wgpu_attachment_texture(
    state: &WgpuRenderState,
    width: u32,
    height: u32,
    format: wgpu::TextureFormat,
    sample_count: u32,
) -> Option<wgpu::Texture> {
    let native = get_wgpu_render_state_native_device(state);
    let max = native.device.limits().max_texture_dimension_2d;
    if width == 0 || height == 0 || width > max || height > max || format.is_compressed() {
        return None;
    }
    let features = format.guaranteed_format_features(native.device.features());
    let samples_supported = match sample_count {
        1 => true,
        4 => features
            .flags
            .contains(wgpu::TextureFormatFeatureFlags::MULTISAMPLE_X4),
        _ => false,
    };
    if !samples_supported
        || !features
            .allowed_usages
            .contains(wgpu::TextureUsages::RENDER_ATTACHMENT)
    {
        return None;
    }
    let mut usage = wgpu::TextureUsages::RENDER_ATTACHMENT;
    if sample_count == 1 {
        usage |= wgpu::TextureUsages::TEXTURE_BINDING;
        if !format.is_depth_stencil_format() {
            usage |= wgpu::TextureUsages::COPY_SRC;
        }
    }
    return validate_wgpu_device_call(&native.device, || {
        return native.device.create_texture(&wgpu::TextureDescriptor {
            label: None,
            size: wgpu::Extent3d {
                width,
                height,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count,
            dimension: wgpu::TextureDimension::D2,
            format,
            usage,
            view_formats: &[],
        });
    });
}

/// Creates a bind group from `descriptor` on the state's device (TS `createWgpuBindGroup`). Every
/// binding of the descriptor's layout must be supplied once with a matching kind of resource: a
/// buffer created for that binding's use whose bound range fits it, a texture view, a sampler.
/// Device validation refuses a view or sampler the layout does not accept. A layout from another
/// device, a missing, duplicate, extra or mismatched binding, a device validation error or a
/// contained panic returns `None`.
pub fn create_wgpu_bind_group(
    state: &WgpuRenderState,
    descriptor: &WgpuCustomBindGroupDescriptor,
) -> Option<WgpuCustomBindGroup> {
    let layout = &descriptor.layout;
    if !Arc::ptr_eq(&layout.device, &state.device.handle)
        || descriptor.entries.len() != layout.entries.len()
    {
        return None;
    }
    let native = get_wgpu_render_state_native_device(state);
    let limits = native.device.limits();
    let mut entries = Vec::with_capacity(descriptor.entries.len());
    let mut dynamic_bindings = Vec::new();
    let mut sorted = layout.entries.clone();
    sorted.sort_by_key(|entry| entry.binding);
    for entry in &sorted {
        let mut supplied = descriptor
            .entries
            .iter()
            .filter(|(binding, _)| *binding == entry.binding);
        let (Some((_, resource)), None) = (supplied.next(), supplied.next()) else {
            return None;
        };
        let resource = match (entry.kind, resource) {
            (
                WgpuCustomBindingKind::Buffer { storage, dynamic },
                WgpuCustomBindingResource::Buffer {
                    buffer,
                    offset,
                    size,
                },
            ) => {
                let usage = if storage {
                    wgpu::BufferUsages::STORAGE
                } else {
                    wgpu::BufferUsages::UNIFORM
                };
                let alignment = u64::from(if storage {
                    limits.min_storage_buffer_offset_alignment
                } else {
                    limits.min_uniform_buffer_offset_alignment
                });
                let size = if *size == 0 {
                    buffer.size().checked_sub(*offset)?
                } else {
                    *size
                };
                let fits = offset
                    .checked_add(size)
                    .is_some_and(|end| end <= buffer.size());
                if !buffer.usage().contains(usage) || size == 0 || !fits || offset % alignment != 0
                {
                    return None;
                }
                if dynamic {
                    dynamic_bindings.push(WgpuCustomDynamicBinding {
                        alignment,
                        buffer_size: buffer.size(),
                        offset: *offset,
                        size,
                    });
                }
                wgpu::BindingResource::Buffer(wgpu::BufferBinding {
                    buffer,
                    offset: *offset,
                    size: wgpu::BufferSize::new(size),
                })
            }
            (WgpuCustomBindingKind::Texture(_), WgpuCustomBindingResource::TextureView(view)) => {
                wgpu::BindingResource::TextureView(view)
            }
            (
                WgpuCustomBindingKind::Sampler { .. },
                WgpuCustomBindingResource::Sampler(sampler),
            ) => wgpu::BindingResource::Sampler(sampler),
            _ => return None,
        };
        entries.push(wgpu::BindGroupEntry {
            binding: entry.binding,
            resource,
        });
    }
    let group = validate_wgpu_device_call(&native.device, || {
        return native.device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: None,
            layout: &layout.native,
            entries: &entries,
        });
    })?;
    return Some(WgpuCustomBindGroup {
        device: state.device.handle.clone(),
        dynamic_bindings,
        layout: layout.identity.clone(),
        native: group,
    });
}

/// Creates an empty bind group descriptor for `layout` (TS `createWgpuBindGroupDescriptor`).
pub fn create_wgpu_bind_group_descriptor(
    layout: &WgpuCustomBindGroupLayout,
) -> WgpuCustomBindGroupDescriptor {
    return WgpuCustomBindGroupDescriptor {
        entries: Vec::new(),
        layout: layout.clone(),
    };
}

/// Creates a bind group layout from `descriptor` on the state's device (TS
/// `createWgpuBindGroupLayout`). A duplicate binding, more dynamic buffers than the device allows, a
/// device validation error or a contained panic returns `None`.
pub fn create_wgpu_bind_group_layout(
    state: &WgpuRenderState,
    descriptor: &WgpuCustomBindGroupLayoutDescriptor,
) -> Option<WgpuCustomBindGroupLayout> {
    let mut bindings: Vec<u32> = descriptor
        .entries
        .iter()
        .map(|entry| entry.binding)
        .collect();
    bindings.sort_unstable();
    if bindings.windows(2).any(|pair| pair[0] == pair[1]) {
        return None;
    }
    let native = get_wgpu_render_state_native_device(state);
    let entries: Vec<wgpu::BindGroupLayoutEntry> = descriptor
        .entries
        .iter()
        .map(|entry| {
            let ty = match entry.kind {
                WgpuCustomBindingKind::Buffer { storage, dynamic } => wgpu::BindingType::Buffer {
                    ty: if storage {
                        wgpu::BufferBindingType::Storage { read_only: true }
                    } else {
                        wgpu::BufferBindingType::Uniform
                    },
                    has_dynamic_offset: dynamic,
                    min_binding_size: None,
                },
                WgpuCustomBindingKind::Texture(view_dimension) => wgpu::BindingType::Texture {
                    sample_type: wgpu::TextureSampleType::Float { filterable: true },
                    view_dimension,
                    multisampled: false,
                },
                WgpuCustomBindingKind::Sampler { filtering } => {
                    wgpu::BindingType::Sampler(if filtering {
                        wgpu::SamplerBindingType::Filtering
                    } else {
                        wgpu::SamplerBindingType::NonFiltering
                    })
                }
            };
            return wgpu::BindGroupLayoutEntry {
                binding: entry.binding,
                visibility: entry.visibility,
                ty,
                count: None,
            };
        })
        .collect();
    let layout = validate_wgpu_device_call(&native.device, || {
        return native
            .device
            .create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
                label: None,
                entries: &entries,
            });
    })?;
    return Some(WgpuCustomBindGroupLayout {
        device: state.device.handle.clone(),
        entries: descriptor.entries.clone(),
        identity: Arc::new(()),
        native: layout,
    });
}

/// Creates an empty bind group layout descriptor (TS `createWgpuBindGroupLayoutDescriptor`).
pub fn create_wgpu_bind_group_layout_descriptor() -> WgpuCustomBindGroupLayoutDescriptor {
    return WgpuCustomBindGroupLayoutDescriptor::default();
}

/// Creates a buffer of `size` bytes on the state's device (TS `createWgpuBuffer`). `usage` is a bit
/// set of `WGPU_CUSTOM_BUFFER_USAGE` codes; every buffer can also be written with `write_wgpu_buffer`.
/// An empty or unknown usage, a size of 0, not a multiple of 4 or over the device limit, a device
/// validation error or a contained panic returns `None`.
pub fn create_wgpu_buffer(state: &WgpuRenderState, size: u64, usage: u32) -> Option<wgpu::Buffer> {
    if usage == 0 || usage & !0xf != 0 || size == 0 || size % 4 != 0 {
        return None;
    }
    let mut buffer_usage = wgpu::BufferUsages::COPY_DST;
    for (bit, flag) in [
        (1, wgpu::BufferUsages::VERTEX),
        (2, wgpu::BufferUsages::INDEX),
        (4, wgpu::BufferUsages::UNIFORM),
        (8, wgpu::BufferUsages::STORAGE),
    ] {
        if usage & bit != 0 {
            buffer_usage |= flag;
        }
    }
    let native = get_wgpu_render_state_native_device(state);
    if size > native.device.limits().max_buffer_size {
        return None;
    }
    return validate_wgpu_device_call(&native.device, || {
        return native.device.create_buffer(&wgpu::BufferDescriptor {
            label: None,
            size,
            usage: buffer_usage,
            mapped_at_creation: false,
        });
    });
}

/// Creates a detached recorder for the draw's device and target. Commands recorded into it are
/// checked as they are recorded and encoded by `encode_wgpu_custom_draw_recorder`, into this draw or
/// a later one on the same target and clip.
// flight-lint: allow(conform-extra) the C bridge keeps a detached recorder because C cannot hold the draw's borrow between calls
pub fn create_wgpu_custom_draw_recorder(draw: &WgpuCustomDraw<'_>) -> WgpuCustomDrawRecorder {
    let state = crate::wgpu_render_pass::get_wgpu_custom_draw_state(draw);
    let native = get_wgpu_render_state_native_device(state);
    let limits = native.device.limits();
    return WgpuCustomDrawRecorder {
        bind_groups: std::collections::BTreeMap::new(),
        commands: Vec::new(),
        device: native.device.clone(),
        device_identity: state.device.handle.clone(),
        dynamic_groups: std::collections::BTreeMap::new(),
        index_buffer: None,
        max_bind_groups: limits.max_bind_groups,
        max_vertex_buffers: limits.max_vertex_buffers,
        pipeline: None,
        target: get_wgpu_custom_draw_target(draw),
        vertex_buffers: std::collections::BTreeMap::new(),
    };
}

/// Creates a render pipeline from `descriptor` for the recorder's target. The pipeline matches the
/// target's color and depth-stencil formats and sample count, and tests the stencil against the
/// clip the draw sits inside when it is clipped. The module and layouts must come from the
/// recorder's device and the entry points must exist. A layout from another device, invalid entry
/// points or vertex layout, a device validation error or a contained panic returns `None`.
// flight-lint: allow(conform-extra) the C bridge creates pipelines through its detached recorder
pub fn create_wgpu_custom_draw_recorder_render_pipeline(
    recorder: &WgpuCustomDrawRecorder,
    descriptor: &WgpuCustomRenderPipelineDescriptor,
) -> Option<WgpuCustomRenderPipeline> {
    if descriptor
        .bind_group_layouts
        .iter()
        .any(|layout| !Arc::ptr_eq(&layout.device, &recorder.device_identity))
    {
        return None;
    }
    let target = recorder.target;
    let device = &recorder.device;
    if immediate_data_support(device, descriptor.immediate_size) != "available" {
        return None;
    }
    let clipped = target.stencil_reference != 0;
    let stencil = get_clip_stencil_face(clipped);
    // Flight's pass keeps its stencil for the clip; a caller's own test needs a caller-owned target
    // whose depth-stencil format has a stencil aspect.
    let caller_stencil = descriptor.stencil.is_some();
    if caller_stencil && !(target.caller_owned && target.depth_stencil_format.has_stencil_aspect())
    {
        return None;
    }
    let stencil_state = descriptor.stencil.clone().unwrap_or(wgpu::StencilState {
        front: stencil,
        back: stencil,
        read_mask: 0xff,
        write_mask: 0,
    });
    let pipeline = validate_wgpu_device_call(device, || {
        let layout_refs: Vec<Option<&wgpu::BindGroupLayout>> = descriptor
            .bind_group_layouts
            .iter()
            .map(|layout| Some(&layout.native))
            .collect();
        let layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: None,
            bind_group_layouts: &layout_refs,
            immediate_size: descriptor.immediate_size,
        });
        let buffers: Vec<Option<wgpu::VertexBufferLayout<'_>>> = descriptor
            .vertex_buffers
            .iter()
            .map(|buffer| {
                return Some(wgpu::VertexBufferLayout {
                    array_stride: buffer.stride,
                    step_mode: buffer.step_mode,
                    attributes: &buffer.attributes,
                });
            })
            .collect();
        return device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: None,
            layout: Some(&layout),
            vertex: wgpu::VertexState {
                module: &descriptor.module,
                entry_point: Some(&descriptor.vertex_entry),
                compilation_options: wgpu::PipelineCompilationOptions::default(),
                buffers: &buffers,
            },
            fragment: Some(wgpu::FragmentState {
                module: &descriptor.module,
                entry_point: Some(&descriptor.fragment_entry),
                compilation_options: wgpu::PipelineCompilationOptions::default(),
                targets: &[Some(wgpu::ColorTargetState {
                    format: target.color_format,
                    blend: descriptor.blend,
                    write_mask: descriptor.color_write_mask,
                })],
            }),
            primitive: wgpu::PrimitiveState {
                topology: descriptor.topology,
                cull_mode: descriptor.cull_mode,
                front_face: descriptor.front_face,
                ..wgpu::PrimitiveState::default()
            },
            depth_stencil: Some(wgpu::DepthStencilState {
                format: target.depth_stencil_format,
                depth_write_enabled: Some(descriptor.depth_write),
                depth_compare: Some(descriptor.depth_compare),
                stencil: stencil_state,
                bias: wgpu::DepthBiasState::default(),
            }),
            multisample: wgpu::MultisampleState {
                count: target.sample_count,
                ..wgpu::MultisampleState::default()
            },
            multiview_mask: None,
            cache: None,
        });
    })?;
    let shape = WgpuCustomPipelineShape {
        bind_group_layouts: descriptor
            .bind_group_layouts
            .iter()
            .map(|layout| layout.identity.clone())
            .collect(),
        caller_stencil,
        clipped,
        color_format: target.color_format,
        depth_stencil_format: target.depth_stencil_format,
        immediate_size: descriptor.immediate_size,
        sample_count: target.sample_count,
        vertex_buffers: descriptor
            .vertex_buffers
            .iter()
            .map(|buffer| {
                let end = buffer
                    .attributes
                    .iter()
                    .map(|attribute| attribute.offset + attribute.format.size())
                    .max()
                    .unwrap_or(0);
                return (buffer.stride, buffer.step_mode, end);
            })
            .collect(),
    };
    return Some(WgpuCustomRenderPipeline {
        device: recorder.device_identity.clone(),
        native: pipeline,
        shape: Arc::new(shape),
    });
}

/// Creates a render pipeline from `descriptor` for the draw's target (TS
/// `createWgpuCustomDrawRenderPipeline`). See `create_wgpu_custom_draw_recorder_render_pipeline`.
pub fn create_wgpu_custom_draw_render_pipeline(
    draw: &mut WgpuCustomDraw<'_>,
    descriptor: &WgpuCustomRenderPipelineDescriptor,
) -> Option<WgpuCustomRenderPipeline> {
    return create_wgpu_custom_draw_recorder_render_pipeline(
        get_wgpu_custom_draw_recorder(draw),
        descriptor,
    );
}

/// Describes caller-owned attachments for `begin_wgpu_custom_render_target_draw` (TS
/// `createWgpuCustomRenderTarget`): mip 0, layer 0 of each texture. `color` and `depth_stencil` are
/// render attachments of one 2D extent and sample count, in a color format and a depth or
/// depth-stencil format; a multisampled `color` needs `resolve`, a single-sample render attachment
/// of its format and extent, and a single-sample one takes none. Anything else, a device validation
/// error or a contained panic returns `None`.
pub fn create_wgpu_custom_render_target(
    state: &WgpuRenderState,
    color: &wgpu::Texture,
    depth_stencil: &wgpu::Texture,
    resolve: Option<&wgpu::Texture>,
) -> Option<WgpuCustomRenderTarget> {
    let attachable = |texture: &wgpu::Texture| {
        return texture.dimension() == wgpu::TextureDimension::D2
            && texture
                .usage()
                .contains(wgpu::TextureUsages::RENDER_ATTACHMENT)
            && texture.width() == color.width()
            && texture.height() == color.height();
    };
    let format = color.format();
    let samples = color.sample_count();
    let resolves = match resolve {
        Some(resolve) => {
            samples > 1
                && attachable(resolve)
                && resolve.sample_count() == 1
                && resolve.format() == format
        }
        None => samples == 1,
    };
    if !attachable(color)
        || !attachable(depth_stencil)
        || format.is_depth_stencil_format()
        || format.is_compressed()
        || !depth_stencil.format().is_depth_stencil_format()
        || depth_stencil.sample_count() != samples
        || !resolves
    {
        return None;
    }
    let native = get_wgpu_render_state_native_device(state);
    let view = |texture: &wgpu::Texture| {
        return texture.create_view(&wgpu::TextureViewDescriptor {
            dimension: Some(wgpu::TextureViewDimension::D2),
            mip_level_count: Some(1),
            array_layer_count: Some(1),
            ..wgpu::TextureViewDescriptor::default()
        });
    };
    let (color_view, depth_stencil_view, resolve_view) =
        validate_wgpu_device_call(&native.device, || {
            return (view(color), view(depth_stencil), resolve.map(view));
        })?;
    return Some(WgpuCustomRenderTarget {
        color_view,
        depth_stencil_view,
        device_identity: state.device.handle.clone(),
        resolve_view,
        target: WgpuCustomDrawTarget {
            caller_owned: true,
            color_format: format,
            depth_stencil_format: depth_stencil.format(),
            height: color.height(),
            sample_count: samples,
            stencil_reference: 0,
            width: color.width(),
        },
    });
}

/// Creates a detached recorder for draws into `target`, encoded when a caller-owned target draw
/// ends. A target made on another device returns `None`.
// flight-lint: allow(conform-extra) the C bridge records caller target draws before their pass opens
pub fn create_wgpu_custom_render_target_recorder(
    state: &WgpuRenderState,
    target: &WgpuCustomRenderTarget,
) -> Option<WgpuCustomDrawRecorder> {
    if !Arc::ptr_eq(&target.device_identity, &state.device.handle) {
        return None;
    }
    let native = get_wgpu_render_state_native_device(state);
    let limits = native.device.limits();
    return Some(WgpuCustomDrawRecorder {
        bind_groups: std::collections::BTreeMap::new(),
        commands: Vec::new(),
        device: native.device.clone(),
        device_identity: state.device.handle.clone(),
        dynamic_groups: std::collections::BTreeMap::new(),
        index_buffer: None,
        max_bind_groups: limits.max_bind_groups,
        max_vertex_buffers: limits.max_vertex_buffers,
        pipeline: None,
        target: target.target,
        vertex_buffers: std::collections::BTreeMap::new(),
    });
}

/// Creates a render pipeline descriptor that runs `vertex_entry` and `fragment_entry` of `module`
/// (TS `createWgpuRenderPipelineDescriptor`), with no vertex buffers or bind groups, a triangle
/// list, no culling, counter-clockwise front faces, no depth write, an always-passing depth test,
/// no blending and every colour channel written.
pub fn create_wgpu_render_pipeline_descriptor(
    module: &wgpu::ShaderModule,
    vertex_entry: &str,
    fragment_entry: &str,
) -> WgpuCustomRenderPipelineDescriptor {
    return WgpuCustomRenderPipelineDescriptor {
        bind_group_layouts: Vec::new(),
        blend: None,
        color_write_mask: wgpu::ColorWrites::ALL,
        cull_mode: None,
        depth_compare: wgpu::CompareFunction::Always,
        depth_write: false,
        fragment_entry: fragment_entry.to_owned(),
        front_face: wgpu::FrontFace::Ccw,
        immediate_size: 0,
        module: module.clone(),
        stencil: None,
        topology: wgpu::PrimitiveTopology::TriangleList,
        vertex_buffers: Vec::new(),
        vertex_entry: vertex_entry.to_owned(),
    };
}

/// Creates a sampler from `descriptor` on the state's device (TS `createWgpuSampler`). A sampler with
/// a linear filter binds only to filtering sampler bindings. An anisotropy above 1 with any filter
/// not linear, a device validation error or a contained panic returns `None`.
pub fn create_wgpu_sampler(
    state: &WgpuRenderState,
    descriptor: &WgpuCustomSamplerDescriptor,
) -> Option<wgpu::Sampler> {
    let linear = descriptor.mag_filter == wgpu::FilterMode::Linear
        && descriptor.min_filter == wgpu::FilterMode::Linear
        && descriptor.mipmap_filter == wgpu::MipmapFilterMode::Linear;
    if descriptor.max_anisotropy > 1 && !linear {
        return None;
    }
    let native = get_wgpu_render_state_native_device(state);
    return validate_wgpu_device_call(&native.device, || {
        return native.device.create_sampler(&wgpu::SamplerDescriptor {
            address_mode_u: descriptor.address_mode_u,
            address_mode_v: descriptor.address_mode_v,
            address_mode_w: descriptor.address_mode_w,
            mag_filter: descriptor.mag_filter,
            min_filter: descriptor.min_filter,
            mipmap_filter: descriptor.mipmap_filter,
            lod_min_clamp: descriptor.lod_min_clamp,
            lod_max_clamp: descriptor.lod_max_clamp,
            anisotropy_clamp: descriptor.max_anisotropy,
            ..wgpu::SamplerDescriptor::default()
        });
    });
}

/// Creates a sampler descriptor (TS `createWgpuSamplerDescriptor`) filtering with `filter` at every
/// stage and addressing every axis with `address_mode`, without anisotropy and with mip levels 0 to
/// 32 reachable.
pub fn create_wgpu_sampler_descriptor(
    filter: wgpu::FilterMode,
    address_mode: wgpu::AddressMode,
) -> WgpuCustomSamplerDescriptor {
    return WgpuCustomSamplerDescriptor {
        address_mode_u: address_mode,
        address_mode_v: address_mode,
        address_mode_w: address_mode,
        lod_max_clamp: 32.0,
        lod_min_clamp: 0.0,
        mag_filter: filter,
        max_anisotropy: 1,
        min_filter: filter,
        mipmap_filter: match filter {
            wgpu::FilterMode::Nearest => wgpu::MipmapFilterMode::Nearest,
            wgpu::FilterMode::Linear => wgpu::MipmapFilterMode::Linear,
        },
    };
}

/// Compiles WGSL on the state's device (TS `createWgpuShaderModule`). A WGSL error, a device
/// validation error or a contained panic returns `None`.
pub fn create_wgpu_shader_module(
    state: &WgpuRenderState,
    wgsl: &str,
) -> Option<wgpu::ShaderModule> {
    let native = get_wgpu_render_state_native_device(state);
    return validate_wgpu_device_call(&native.device, || {
        return native
            .device
            .create_shader_module(wgpu::ShaderModuleDescriptor {
                label: None,
                source: wgpu::ShaderSource::Wgsl(wgsl.into()),
            });
    });
}

/// Creates a native texture on the state's device from `descriptor` (TS `createWgpuTexture`). 2D,
/// 2D-array and cube textures in a color format support sampling, render attachment and copies; a
/// volume (3D) texture, or one in a block-compressed format, supports sampling and copies. A
/// descriptor `explain_wgpu_texture` does not find creatable, a device validation error or a
/// contained panic returns `None`.
pub fn create_wgpu_texture(
    state: &WgpuRenderState,
    descriptor: &WgpuCustomTextureDescriptor,
) -> Option<wgpu::Texture> {
    if explain_wgpu_texture(state, descriptor).status != WgpuCustomTextureStatus::Creatable {
        return None;
    }
    let WgpuCustomTextureDescriptor {
        depth_or_array_layers: layers,
        dimension,
        format,
        height,
        width,
        ..
    } = *descriptor;
    let format = format.unwrap_or(state.format);
    let volume = dimension == wgpu::TextureViewDimension::D3;
    let mip_level_count = get_wgpu_texture_descriptor_mip_level_count(descriptor);
    let mut usage = wgpu::TextureUsages::COPY_SRC
        | wgpu::TextureUsages::COPY_DST
        | wgpu::TextureUsages::TEXTURE_BINDING;
    if !volume && !format.is_compressed() {
        usage |= wgpu::TextureUsages::RENDER_ATTACHMENT;
    }
    let native = get_wgpu_render_state_native_device(state);
    return validate_wgpu_device_call(&native.device, || {
        return native.device.create_texture(&wgpu::TextureDescriptor {
            label: None,
            size: wgpu::Extent3d {
                width,
                height,
                depth_or_array_layers: layers,
            },
            mip_level_count,
            sample_count: 1,
            dimension: if volume {
                wgpu::TextureDimension::D3
            } else {
                wgpu::TextureDimension::D2
            },
            format,
            usage,
            view_formats: &[],
        });
    });
}

/// Creates a descriptor for a `width` by `height` 2D texture with one layer, one mip level and the
/// render state's format (TS `createWgpuTextureDescriptor`). A zero extent returns `None`.
pub fn create_wgpu_texture_descriptor(
    width: u32,
    height: u32,
) -> Option<WgpuCustomTextureDescriptor> {
    if width == 0 || height == 0 {
        return None;
    }
    return Some(WgpuCustomTextureDescriptor {
        depth_or_array_layers: 1,
        dimension: wgpu::TextureViewDimension::D2,
        format: None,
        height,
        mip_level_count: 1,
        width,
    });
}

/// Creates a view of `texture` (TS `createWgpuTextureView`). The view covers `mip_level_count`
/// levels from `base_mip_level` and `array_layer_count` layers from `base_array_layer`; a count of 0
/// covers the rest. `dimension` must be compatible with the texture and its layer range: 2D takes
/// one layer, a cube six square layers and a cube array a multiple of six. An out-of-range level or
/// layer, an incompatible or 1D dimension, a device validation error or a contained panic returns
/// `None`.
pub fn create_wgpu_texture_view(
    state: &WgpuRenderState,
    texture: &wgpu::Texture,
    dimension: wgpu::TextureViewDimension,
    base_mip_level: u32,
    mip_level_count: u32,
    base_array_layer: u32,
    array_layer_count: u32,
) -> Option<wgpu::TextureView> {
    let volume = texture.dimension() == wgpu::TextureDimension::D3;
    let levels = texture.mip_level_count();
    let layers = if volume {
        1
    } else {
        texture.depth_or_array_layers()
    };
    let mip_level_count = if mip_level_count == 0 {
        levels.saturating_sub(base_mip_level)
    } else {
        mip_level_count
    };
    let array_layer_count = if array_layer_count == 0 {
        layers.saturating_sub(base_array_layer)
    } else {
        array_layer_count
    };
    let fits = |base: u32, count: u32, limit: u32| {
        return count > 0 && base.checked_add(count).is_some_and(|end| end <= limit);
    };
    let square = texture.width() == texture.height();
    let shape_fits = match dimension {
        wgpu::TextureViewDimension::D2 => !volume && array_layer_count == 1,
        wgpu::TextureViewDimension::D2Array => !volume,
        wgpu::TextureViewDimension::Cube => !volume && array_layer_count == 6 && square,
        wgpu::TextureViewDimension::CubeArray => !volume && array_layer_count % 6 == 0 && square,
        wgpu::TextureViewDimension::D3 => volume,
        wgpu::TextureViewDimension::D1 => false,
    };
    if !fits(base_mip_level, mip_level_count, levels)
        || !fits(base_array_layer, array_layer_count, layers)
        || !shape_fits
    {
        return None;
    }
    let native = get_wgpu_render_state_native_device(state);
    return validate_wgpu_device_call(&native.device, || {
        return texture.create_view(&wgpu::TextureViewDescriptor {
            dimension: Some(dimension),
            base_mip_level,
            mip_level_count: Some(mip_level_count),
            base_array_layer,
            array_layer_count: Some(array_layer_count),
            ..wgpu::TextureViewDescriptor::default()
        });
    });
}

fn append_layout_entry(
    descriptor: &mut WgpuCustomBindGroupLayoutDescriptor,
    binding: u32,
    visibility: wgpu::ShaderStages,
    kind: WgpuCustomBindingKind,
) -> bool {
    let stages = wgpu::ShaderStages::VERTEX | wgpu::ShaderStages::FRAGMENT;
    if visibility.is_empty() || !stages.contains(visibility) {
        return false;
    }
    descriptor.entries.push(WgpuCustomBindGroupLayoutEntry {
        binding,
        kind,
        visibility,
    });
    return true;
}

/// Appends a buffer range to a bind group descriptor and returns true (TS
/// `appendWgpuBindGroupBuffer`). A size of 0 binds the rest of the buffer from `offset`.
pub fn append_wgpu_bind_group_buffer(
    descriptor: &mut WgpuCustomBindGroupDescriptor,
    binding: u32,
    buffer: &wgpu::Buffer,
    offset: u64,
    size: u64,
) -> bool {
    descriptor.entries.push((
        binding,
        WgpuCustomBindingResource::Buffer {
            buffer: buffer.clone(),
            offset,
            size,
        },
    ));
    return true;
}

/// Appends a buffer binding to a bind group layout descriptor and returns true (TS
/// `appendWgpuBindGroupLayoutBuffer`). `storage` false binds a uniform buffer, true a read-only
/// storage buffer; `dynamic` takes its offset when the group is set. An empty or non-vertex,
/// non-fragment visibility returns false.
pub fn append_wgpu_bind_group_layout_buffer(
    descriptor: &mut WgpuCustomBindGroupLayoutDescriptor,
    binding: u32,
    visibility: wgpu::ShaderStages,
    storage: bool,
    dynamic: bool,
) -> bool {
    return append_layout_entry(
        descriptor,
        binding,
        visibility,
        WgpuCustomBindingKind::Buffer { storage, dynamic },
    );
}

/// Appends a sampler binding to a bind group layout descriptor and returns true (TS
/// `appendWgpuBindGroupLayoutSampler`). A filtering binding accepts any sampler; a non-filtering
/// one accepts only nearest samplers. An empty or non-vertex, non-fragment visibility returns false.
pub fn append_wgpu_bind_group_layout_sampler(
    descriptor: &mut WgpuCustomBindGroupLayoutDescriptor,
    binding: u32,
    visibility: wgpu::ShaderStages,
    filtering: bool,
) -> bool {
    return append_layout_entry(
        descriptor,
        binding,
        visibility,
        WgpuCustomBindingKind::Sampler { filtering },
    );
}

/// Appends a float texture binding of `view_dimension` to a bind group layout descriptor and
/// returns true (TS `appendWgpuBindGroupLayoutTexture`). A 1D dimension, or an empty or
/// non-vertex, non-fragment visibility, returns false.
pub fn append_wgpu_bind_group_layout_texture(
    descriptor: &mut WgpuCustomBindGroupLayoutDescriptor,
    binding: u32,
    visibility: wgpu::ShaderStages,
    view_dimension: wgpu::TextureViewDimension,
) -> bool {
    if view_dimension == wgpu::TextureViewDimension::D1 {
        return false;
    }
    return append_layout_entry(
        descriptor,
        binding,
        visibility,
        WgpuCustomBindingKind::Texture(view_dimension),
    );
}

/// Appends a sampler to a bind group descriptor and returns true (TS `appendWgpuBindGroupSampler`).
pub fn append_wgpu_bind_group_sampler(
    descriptor: &mut WgpuCustomBindGroupDescriptor,
    binding: u32,
    sampler: &wgpu::Sampler,
) -> bool {
    descriptor
        .entries
        .push((binding, WgpuCustomBindingResource::Sampler(sampler.clone())));
    return true;
}

/// Appends a texture view to a bind group descriptor and returns true (TS
/// `appendWgpuBindGroupTextureView`).
pub fn append_wgpu_bind_group_texture_view(
    descriptor: &mut WgpuCustomBindGroupDescriptor,
    binding: u32,
    view: &wgpu::TextureView,
) -> bool {
    descriptor.entries.push((
        binding,
        WgpuCustomBindingResource::TextureView(view.clone()),
    ));
    return true;
}

/// Appends a bind group layout at the next group index of a render pipeline descriptor and returns
/// true (TS `appendWgpuRenderPipelineBindGroupLayout`).
pub fn append_wgpu_render_pipeline_bind_group_layout(
    descriptor: &mut WgpuCustomRenderPipelineDescriptor,
    layout: &WgpuCustomBindGroupLayout,
) -> bool {
    descriptor.bind_group_layouts.push(layout.clone());
    return true;
}

/// Appends an attribute at `offset` bytes and `shader_location` to the last vertex buffer layout of
/// a render pipeline descriptor and returns true (TS `appendWgpuRenderPipelineVertexAttribute`).
/// An offset is a multiple of the smaller of 4 and the format's size. No vertex buffer layout yet,
/// a misaligned offset, or an attribute past the stride of a strided buffer returns false.
pub fn append_wgpu_render_pipeline_vertex_attribute(
    descriptor: &mut WgpuCustomRenderPipelineDescriptor,
    format: wgpu::VertexFormat,
    offset: u64,
    shader_location: u32,
) -> bool {
    let Some(layout) = descriptor.vertex_buffers.last_mut() else {
        return false;
    };
    if !offset.is_multiple_of(format.size().min(4)) {
        return false;
    }
    let ends_inside = offset
        .checked_add(format.size())
        .is_some_and(|end| end <= layout.stride);
    if layout.stride != 0 && !ends_inside {
        return false;
    }
    layout.attributes.push(wgpu::VertexAttribute {
        format,
        offset,
        shader_location,
    });
    return true;
}

/// Appends a vertex buffer layout at the next slot of a render pipeline descriptor and returns true
/// (TS `appendWgpuRenderPipelineVertexBuffer`). Attributes appended after it belong to it.
pub fn append_wgpu_render_pipeline_vertex_buffer(
    descriptor: &mut WgpuCustomRenderPipelineDescriptor,
    stride: u64,
    step_mode: wgpu::VertexStepMode,
) -> bool {
    descriptor
        .vertex_buffers
        .push(WgpuCustomVertexBufferLayout {
            attributes: Vec::new(),
            step_mode,
            stride,
        });
    return true;
}

// Whether the bound pipeline, bind groups and vertex buffers cover a draw whose per-vertex buffers
// are read up to `vertex_end` (unchecked for indexed draws) and per-instance buffers up to
// `instance_end`.
// Whether `offsets` holds one offset per dynamic binding, each aligned and keeping its binding inside
// its buffer.
fn are_wgpu_dynamic_offsets_valid(bindings: &[WgpuCustomDynamicBinding], offsets: &[u32]) -> bool {
    if offsets.len() != bindings.len() {
        return false;
    }
    return offsets.iter().zip(bindings).all(|(offset, binding)| {
        let offset = u64::from(*offset);
        let in_range = binding
            .offset
            .checked_add(offset)
            .and_then(|start| start.checked_add(binding.size))
            .is_some_and(|end| end <= binding.buffer_size);
        return offset % binding.alignment == 0 && in_range;
    });
}

fn can_draw(recorder: &WgpuCustomDrawRecorder, vertex_end: Option<u32>, instance_end: u32) -> bool {
    let Some(pipeline) = &recorder.pipeline else {
        return false;
    };
    for (index, layout) in pipeline.bind_group_layouts.iter().enumerate() {
        let bound = recorder.bind_groups.get(&(index as u32));
        if !bound.is_some_and(|bound| Arc::ptr_eq(bound, layout)) {
            return false;
        }
    }
    for (slot, (stride, step_mode, attributes_end)) in pipeline.vertex_buffers.iter().enumerate() {
        let Some(available) = recorder.vertex_buffers.get(&(slot as u32)) else {
            return false;
        };
        let end = match step_mode {
            wgpu::VertexStepMode::Vertex => vertex_end,
            wgpu::VertexStepMode::Instance => Some(instance_end),
        };
        let Some(end) = end.filter(|end| *end > 0) else {
            continue;
        };
        if u64::from(end - 1) * stride + attributes_end > *available {
            return false;
        }
    }
    return true;
}

// Whether the recorder accepts a non-indexed draw of `range`: its vertices and instances fit the
// bound vertex buffers under the bound pipeline and bind groups.
fn can_record_wgpu_custom_draw(
    recorder: &WgpuCustomDrawRecorder,
    range: &WgpuCustomDrawRange,
) -> bool {
    let (Some(vertices), Some(instances)) = (
        get_draw_range(range.first_vertex, range.vertex_count),
        get_draw_range(range.first_instance, range.instance_count),
    ) else {
        return false;
    };
    return can_draw(recorder, Some(vertices.end), instances.end);
}

// Whether the recorder accepts an indexed draw of `range`: its index range fits the bound index
// buffer and its instances the bound vertex buffers. The index contents are not known, so
// `base_vertex` and the vertices the indices select are not checked.
fn can_record_wgpu_custom_indexed_draw(
    recorder: &WgpuCustomDrawRecorder,
    range: &WgpuCustomIndexedDrawRange,
) -> bool {
    let (Some(indices), Some(instances)) = (
        get_draw_range(range.first_index, range.index_count),
        get_draw_range(range.first_instance, range.instance_count),
    ) else {
        return false;
    };
    let Some((format, available)) = recorder.index_buffer else {
        return false;
    };
    let index_size = match format {
        wgpu::IndexFormat::Uint16 => 2,
        wgpu::IndexFormat::Uint32 => 4,
    };
    return u64::from(indices.end) * index_size <= available
        && can_draw(recorder, None, instances.end);
}

/// Copies a `width` by `height` by `depth_or_layers` region from `source_mip` of `source` at
/// (`source_x`, `source_y`, `source_z`) to `destination_mip` of `destination` at (`destination_x`,
/// `destination_y`, `destination_z`), submits the copy on the state's queue and returns true (TS
/// `copyWgpuTextureToTexture`). The copy is ordered after work the queue already has and ahead of
/// Flight's open frame. Both textures share one format and are single-sample; the source can be
/// copied from and the destination copied to; both regions lie inside their levels, on block
/// boundaries for a compressed format; and a copy within one texture does not overlap itself. A
/// depth or stencil format, anything else, a device validation error or a contained panic returns
/// false and copies nothing.
pub fn copy_wgpu_texture_to_texture(
    state: &WgpuRenderState,
    source: &wgpu::Texture,
    source_mip: u32,
    source_x: u32,
    source_y: u32,
    source_z: u32,
    destination: &wgpu::Texture,
    destination_mip: u32,
    destination_x: u32,
    destination_y: u32,
    destination_z: u32,
    width: u32,
    height: u32,
    depth_or_layers: u32,
) -> bool {
    let format = source.format();
    let extent = [width, height, depth_or_layers];
    let source_origin = [source_x, source_y, source_z];
    let destination_origin = [destination_x, destination_y, destination_z];
    // Both regions move at the same physical, whole-block size, so a region short of whole blocks
    // must reach the level's edge on both sides.
    let source_physical = get_wgpu_texture_physical_region(
        source,
        source_mip,
        [source_x, source_y],
        [width, height],
    );
    let destination_physical = get_wgpu_texture_physical_region(
        destination,
        destination_mip,
        [destination_x, destination_y],
        [width, height],
    );
    let same_layers = source == destination;
    let overlaps = same_layers
        && source_mip == destination_mip
        && source_z < destination_z + depth_or_layers
        && destination_z < source_z + depth_or_layers;
    if width == 0
        || height == 0
        || depth_or_layers == 0
        || destination.format() != format
        || format.is_depth_stencil_format()
        || source.sample_count() != 1
        || destination.sample_count() != 1
        || !source.usage().contains(wgpu::TextureUsages::COPY_SRC)
        || !destination.usage().contains(wgpu::TextureUsages::COPY_DST)
        || !is_wgpu_texture_region_inside(source, source_mip, source_origin, extent)
        || !is_wgpu_texture_region_inside(destination, destination_mip, destination_origin, extent)
        || overlaps
    {
        return false;
    }
    let (Some([physical_width, physical_height]), Some(destination_extent)) =
        (source_physical, destination_physical)
    else {
        return false;
    };
    if destination_extent != [physical_width, physical_height] {
        return false;
    }
    let native = get_wgpu_render_state_native_device(state);
    return validate_wgpu_device_call(&native.device, || {
        let mut encoder = native
            .device
            .create_command_encoder(&wgpu::CommandEncoderDescriptor { label: None });
        encoder.copy_texture_to_texture(
            wgpu::TexelCopyTextureInfo {
                texture: source,
                mip_level: source_mip,
                origin: wgpu::Origin3d {
                    x: source_x,
                    y: source_y,
                    z: source_z,
                },
                aspect: wgpu::TextureAspect::All,
            },
            wgpu::TexelCopyTextureInfo {
                texture: destination,
                mip_level: destination_mip,
                origin: wgpu::Origin3d {
                    x: destination_x,
                    y: destination_y,
                    z: destination_z,
                },
                aspect: wgpu::TextureAspect::All,
            },
            wgpu::Extent3d {
                width: physical_width,
                height: physical_height,
                depth_or_array_layers: depth_or_layers,
            },
        );
        native.queue.submit([encoder.finish()]);
    })
    .is_some();
}

/// Records a non-indexed draw of `vertex_count` vertices from `first_vertex` and `instance_count`
/// instances from `first_instance` and returns true (TS `drawWgpuCustom`). See
/// `draw_wgpu_custom_draw_recorder`.
pub fn draw_wgpu_custom(
    draw: &mut WgpuCustomDraw<'_>,
    vertex_count: u32,
    instance_count: u32,
    first_vertex: u32,
    first_instance: u32,
) -> bool {
    let recorded = draw_wgpu_custom_draw_recorder(
        get_wgpu_custom_draw_recorder(draw),
        vertex_count,
        instance_count,
        first_vertex,
        first_instance,
    );
    return recorded && flush_wgpu_custom_draw_recorder(draw);
}

/// Records every draw of `ranges` with the bound state and returns true (TS
/// `drawWgpuCustomBatch`). The bound state is checked once for the batch and each range exactly as
/// `draw_wgpu_custom` checks it; any refused range refuses the whole batch, which then records
/// nothing. `dynamic_offsets` is empty, or holds for every range one offset per dynamic binding of
/// the bound bind groups, in group then binding order: before range i draws, each of those groups is
/// rebound at range i's offsets, each aligned and keeping its binding inside its buffer. After the
/// batch those groups stay bound at the last range's offsets. An empty batch records nothing and
/// returns true; `explain_wgpu_custom_draw_batch` names the first refused range.
// flight-lint: allow(conform-array) D17 borrowed slices are the native zero-copy analogue of the source range array and Uint32Array offsets
pub fn draw_wgpu_custom_batch(
    draw: &mut WgpuCustomDraw<'_>,
    ranges: &[WgpuCustomDrawRange],
    dynamic_offsets: &Uint32Array,
) -> bool {
    let recorded = draw_wgpu_custom_draw_recorder_batch(
        get_wgpu_custom_draw_recorder(draw),
        ranges,
        dynamic_offsets,
    );
    return recorded && flush_wgpu_custom_draw_recorder(draw);
}

/// Records a non-indexed draw into a recorder and returns true. A pipeline must be set, a bind
/// group of the matching layout set at every index the pipeline's layout uses, and a vertex buffer
/// bound at every slot it reads, large enough for the vertices or instances it steps through.
/// Otherwise returns false and records nothing.
// flight-lint: allow(conform-extra) the detached form of draw_wgpu_custom the C bridge records through
pub fn draw_wgpu_custom_draw_recorder(
    recorder: &mut WgpuCustomDrawRecorder,
    vertex_count: u32,
    instance_count: u32,
    first_vertex: u32,
    first_instance: u32,
) -> bool {
    let range = WgpuCustomDrawRange {
        vertex_count,
        instance_count,
        first_vertex,
        first_instance,
    };
    if !can_record_wgpu_custom_draw(recorder, &range) {
        return false;
    }
    push_wgpu_custom_draw(recorder, &range);
    return true;
}

/// Records a batch of non-indexed draws for `draw_wgpu_custom_batch` and returns true; a batch it
/// refuses records nothing and returns false.
// flight-lint: allow(conform-extra) the detached form of draw_wgpu_custom_batch the C bridge records through
// flight-lint: allow(conform-array) D17 borrowed slices are the native zero-copy analogue of the C range and offset arrays
pub fn draw_wgpu_custom_draw_recorder_batch(
    recorder: &mut WgpuCustomDrawRecorder,
    ranges: &[WgpuCustomDrawRange],
    dynamic_offsets: &Uint32Array,
) -> bool {
    let refused = find_refused_wgpu_custom_draw(recorder, ranges.len(), dynamic_offsets, |draw| {
        return !can_record_wgpu_custom_draw(recorder, &ranges[draw]);
    });
    if refused.is_some() {
        return false;
    }
    for (draw, range) in ranges.iter().enumerate() {
        record_wgpu_custom_dynamic_offsets(recorder, dynamic_offsets, draw);
        push_wgpu_custom_draw(recorder, range);
    }
    return true;
}

/// Records an indexed draw of `index_count` indices from `first_index`, offset by `base_vertex`,
/// into a recorder and returns true. Besides the checks of `draw_wgpu_custom_draw_recorder`, an
/// index buffer must be bound that holds every index read. Otherwise returns false and records
/// nothing.
// flight-lint: allow(conform-extra) the detached form of draw_wgpu_custom_indexed the C bridge records through
pub fn draw_wgpu_custom_draw_recorder_indexed(
    recorder: &mut WgpuCustomDrawRecorder,
    index_count: u32,
    instance_count: u32,
    first_index: u32,
    base_vertex: i32,
    first_instance: u32,
) -> bool {
    let range = WgpuCustomIndexedDrawRange {
        index_count,
        instance_count,
        first_index,
        base_vertex,
        first_instance,
    };
    if !can_record_wgpu_custom_indexed_draw(recorder, &range) {
        return false;
    }
    push_wgpu_custom_indexed_draw(recorder, &range);
    return true;
}

/// Records a batch of indexed draws for `draw_wgpu_custom_indexed_batch` and returns true; a batch it
/// refuses records nothing and returns false.
// flight-lint: allow(conform-extra) the detached form of draw_wgpu_custom_indexed_batch the C bridge records through
// flight-lint: allow(conform-array) D17 borrowed slices are the native zero-copy analogue of the C range and offset arrays
pub fn draw_wgpu_custom_draw_recorder_indexed_batch(
    recorder: &mut WgpuCustomDrawRecorder,
    ranges: &[WgpuCustomIndexedDrawRange],
    dynamic_offsets: &Uint32Array,
) -> bool {
    let refused = find_refused_wgpu_custom_draw(recorder, ranges.len(), dynamic_offsets, |draw| {
        return !can_record_wgpu_custom_indexed_draw(recorder, &ranges[draw]);
    });
    if refused.is_some() {
        return false;
    }
    for (draw, range) in ranges.iter().enumerate() {
        record_wgpu_custom_dynamic_offsets(recorder, dynamic_offsets, draw);
        push_wgpu_custom_indexed_draw(recorder, range);
    }
    return true;
}

/// Compiles `wgsl` into a pipeline compatible with the recorder's target and its stencil clip and
/// records a draw of `vertex_count` vertices with it, returning true. The WGSL supplies `vs_main`
/// and `fs_main`, computes vertices from `vertex_index`, and uses no bindings or vertex buffers.
/// The pipeline replaces the bound one. A `vertex_count` that is not a positive multiple of three,
/// invalid WGSL or a contained panic returns false and records nothing.
// flight-lint: allow(conform-extra) the detached form of draw_wgpu_custom_triangles the C bridge records through
pub fn draw_wgpu_custom_draw_recorder_triangles(
    recorder: &mut WgpuCustomDrawRecorder,
    wgsl: &str,
    vertex_count: u32,
) -> bool {
    if vertex_count == 0 || vertex_count % 3 != 0 {
        return false;
    }
    let device = &recorder.device;
    let target = recorder.target;
    let stencil = get_clip_stencil_face(target.stencil_reference != 0);
    let pipeline = validate_wgpu_device_call(device, || {
        let module = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: None,
            source: wgpu::ShaderSource::Wgsl(wgsl.into()),
        });
        let layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: None,
            bind_group_layouts: &[],
            immediate_size: 0,
        });
        return device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: None,
            layout: Some(&layout),
            vertex: wgpu::VertexState {
                module: &module,
                entry_point: Some("vs_main"),
                compilation_options: wgpu::PipelineCompilationOptions::default(),
                buffers: &[],
            },
            fragment: Some(wgpu::FragmentState {
                module: &module,
                entry_point: Some("fs_main"),
                compilation_options: wgpu::PipelineCompilationOptions::default(),
                targets: &[Some(wgpu::ColorTargetState {
                    format: target.color_format,
                    blend: None,
                    write_mask: wgpu::ColorWrites::ALL,
                })],
            }),
            primitive: wgpu::PrimitiveState::default(),
            depth_stencil: Some(wgpu::DepthStencilState {
                format: target.depth_stencil_format,
                depth_write_enabled: Some(false),
                depth_compare: Some(wgpu::CompareFunction::Always),
                stencil: wgpu::StencilState {
                    front: stencil,
                    back: stencil,
                    read_mask: 0xff,
                    write_mask: 0,
                },
                bias: wgpu::DepthBiasState::default(),
            }),
            multisample: wgpu::MultisampleState {
                count: target.sample_count,
                ..wgpu::MultisampleState::default()
            },
            multiview_mask: None,
            cache: None,
        });
    });
    let Some(pipeline) = pipeline else {
        return false;
    };
    // A built-in triangle draw replaces the bound pipeline, so later draws need a pipeline again.
    recorder.pipeline = None;
    recorder
        .commands
        .push(WgpuCustomDrawCommand::SetPipeline(pipeline));
    recorder
        .commands
        .push(WgpuCustomDrawCommand::Draw(0..vertex_count, 0..1));
    return true;
}

/// Records an indexed draw and returns true (TS `drawWgpuCustomIndexed`). See
/// `draw_wgpu_custom_draw_recorder_indexed`.
pub fn draw_wgpu_custom_indexed(
    draw: &mut WgpuCustomDraw<'_>,
    index_count: u32,
    instance_count: u32,
    first_index: u32,
    base_vertex: i32,
    first_instance: u32,
) -> bool {
    let recorded = draw_wgpu_custom_draw_recorder_indexed(
        get_wgpu_custom_draw_recorder(draw),
        index_count,
        instance_count,
        first_index,
        base_vertex,
        first_instance,
    );
    return recorded && flush_wgpu_custom_draw_recorder(draw);
}

/// Records every indexed draw of `ranges` with the bound state and returns true (TS
/// `drawWgpuCustomIndexedBatch`). The bound state is checked once for the batch and each range
/// exactly as `draw_wgpu_custom_indexed` checks it: the index range against the bound index buffer's
/// size, since its contents are not known here, so `base_vertex` passes through. Any refused range
/// refuses the whole batch. `dynamic_offsets` follows `draw_wgpu_custom_batch`. An empty batch
/// records nothing and returns true; `explain_wgpu_custom_indexed_draw_batch` names the first
/// refused range.
// flight-lint: allow(conform-array) D17 borrowed slices are the native zero-copy analogue of the source range array and Uint32Array offsets
pub fn draw_wgpu_custom_indexed_batch(
    draw: &mut WgpuCustomDraw<'_>,
    ranges: &[WgpuCustomIndexedDrawRange],
    dynamic_offsets: &Uint32Array,
) -> bool {
    let recorded = draw_wgpu_custom_draw_recorder_indexed_batch(
        get_wgpu_custom_draw_recorder(draw),
        ranges,
        dynamic_offsets,
    );
    return recorded && flush_wgpu_custom_draw_recorder(draw);
}

/// Records a triangle-list draw of `vertex_count` vertices with no bindings or vertex buffers (TS
/// `drawWgpuCustomTriangles`). See `draw_wgpu_custom_draw_recorder_triangles`.
pub fn draw_wgpu_custom_triangles(
    draw: &mut WgpuCustomDraw<'_>,
    wgsl: &str,
    vertex_count: u32,
) -> bool {
    let recorded = draw_wgpu_custom_draw_recorder_triangles(
        get_wgpu_custom_draw_recorder(draw),
        wgsl,
        vertex_count,
    );
    return recorded && flush_wgpu_custom_draw_recorder(draw);
}

// Replays `commands` into the draw's pass, in order, under the clip's stencil reference.
fn encode_commands(
    draw: &mut WgpuCustomDraw<'_>,
    target: &WgpuCustomDrawTarget,
    commands: &[WgpuCustomDrawCommand],
) {
    if commands.is_empty() {
        return;
    }
    // SAFETY: every command records into this pass and leaves its encoder in the owning slot.
    let pass = unsafe { crate::wgpu_render_pass::get_wgpu_custom_draw_encoder(draw) };
    // Inside Flight's pass the reference is the clip's. A caller-owned target's pass starts at 0 and
    // keeps the reference its own commands set, across the draw's encodes.
    if !target.caller_owned {
        pass.set_stencil_reference(target.stencil_reference);
    }
    for command in commands {
        match command {
            WgpuCustomDrawCommand::Draw(vertices, instances) => {
                pass.draw(vertices.clone(), instances.clone());
            }
            WgpuCustomDrawCommand::DrawIndexed(indices, base_vertex, instances) => {
                pass.draw_indexed(indices.clone(), *base_vertex, instances.clone());
            }
            WgpuCustomDrawCommand::SetBlendConstant(color) => pass.set_blend_constant(*color),
            WgpuCustomDrawCommand::SetBindGroup(index, group, offsets) => {
                pass.set_bind_group(*index, group, offsets);
            }
            WgpuCustomDrawCommand::SetImmediates(offset, bytes) => {
                pass.set_immediates(*offset, bytes)
            }

            WgpuCustomDrawCommand::SetIndexBuffer(buffer, format, offset) => {
                pass.set_index_buffer(buffer.slice(*offset..), *format);
            }
            WgpuCustomDrawCommand::SetPipeline(pipeline) => pass.set_pipeline(pipeline),
            WgpuCustomDrawCommand::SetScissorRect([x, y, width, height]) => {
                pass.set_scissor_rect(*x, *y, *width, *height);
            }
            WgpuCustomDrawCommand::SetStencilReference(reference) => {
                pass.set_stencil_reference(*reference);
            }
            WgpuCustomDrawCommand::SetVertexBuffer(slot, buffer, offset) => {
                pass.set_vertex_buffer(*slot, buffer.slice(*offset..));
            }
            WgpuCustomDrawCommand::SetViewport([x, y, width, height, min_depth, max_depth]) => {
                pass.set_viewport(*x, *y, *width, *height, *min_depth, *max_depth);
            }
        }
    }
}

/// Encodes a detached recorder's commands into the draw's pass, in order and under the clip's
/// stencil reference, and empties it. A recorder built for another target shape or clip, or for
/// another device, returns false and encodes nothing.
// flight-lint: allow(conform-extra) the C bridge encodes its detached recorder when the draw ends
pub fn encode_wgpu_custom_draw_recorder(
    draw: &mut WgpuCustomDraw<'_>,
    recorder: &mut WgpuCustomDrawRecorder,
) -> bool {
    let state = crate::wgpu_render_pass::get_wgpu_custom_draw_state(draw);
    if recorder.target != get_wgpu_custom_draw_target(draw)
        || !Arc::ptr_eq(&recorder.device_identity, &state.device.handle)
    {
        return false;
    }
    let commands = std::mem::take(&mut recorder.commands);
    encode_commands(draw, &recorder.target, &commands);
    return true;
}

/// Explains a batch `draw_wgpu_custom_batch` would refuse (TS `explainWgpuCustomDrawBatch`): the
/// index of the first refused range, or -1 when the batch records. A refusal of the whole batch (no
/// pipeline, or a dynamic offset count that does not match) names range 0.
// flight-lint: allow(conform-array) D17 borrowed slices are the native zero-copy analogue of the source range array and Uint32Array offsets
pub fn explain_wgpu_custom_draw_batch(
    draw: &mut WgpuCustomDraw<'_>,
    ranges: &[WgpuCustomDrawRange],
    dynamic_offsets: &Uint32Array,
) -> i64 {
    let recorder = get_wgpu_custom_draw_recorder(draw);
    let refused = find_refused_wgpu_custom_draw(recorder, ranges.len(), dynamic_offsets, |draw| {
        return !can_record_wgpu_custom_draw(recorder, &ranges[draw]);
    });
    return refused.map_or(-1, |index| index as i64);
}

/// Explains a batch `draw_wgpu_custom_indexed_batch` would refuse (TS
/// `explainWgpuCustomIndexedDrawBatch`): the index of the first refused range, or -1 when the batch
/// records. A refusal of the whole batch, including a missing index buffer, names range 0.
// flight-lint: allow(conform-array) D17 borrowed slices are the native zero-copy analogue of the source range array and Uint32Array offsets
pub fn explain_wgpu_custom_indexed_draw_batch(
    draw: &mut WgpuCustomDraw<'_>,
    ranges: &[WgpuCustomIndexedDrawRange],
    dynamic_offsets: &Uint32Array,
) -> i64 {
    let recorder = get_wgpu_custom_draw_recorder(draw);
    let refused = find_refused_wgpu_custom_draw(recorder, ranges.len(), dynamic_offsets, |draw| {
        return !can_record_wgpu_custom_indexed_draw(recorder, &ranges[draw]);
    });
    return refused.map_or(-1, |index| index as i64);
}

/// Explains whether this device accepts the requested byte range. Zero needs no feature.
pub fn explain_wgpu_immediate_data(state: &WgpuRenderState, size: u32) -> String {
    return immediate_data_support(&get_wgpu_render_state_native_device(state).device, size)
        .to_owned();
}

/// Explains whether a sampler accepts `bias` (TS `explainWgpuSamplerLodBias`): "available" for zero,
/// "unsupported" for any other finite value, since WebGPU samplers have no LOD bias (shift the LOD
/// clamps, or sample with an explicit bias in WGSL), and "invalid" for a non-finite one.
pub fn explain_wgpu_sampler_lod_bias(bias: f32) -> String {
    let explanation = if !bias.is_finite() {
        "invalid"
    } else if bias == 0.0 {
        "available"
    } else {
        "unsupported"
    };
    return explanation.to_owned();
}

/// Explains whether `create_wgpu_texture` would create `descriptor` on the state's device (TS
/// `explainWgpuTexture`): the first rule it breaks, in the order of `WgpuCustomTextureStatus`, and
/// the compression family a block-compressed format the device does not enable needs.
pub fn explain_wgpu_texture(
    state: &WgpuRenderState,
    descriptor: &WgpuCustomTextureDescriptor,
) -> WgpuCustomTextureExplanation {
    let explain = |status| WgpuCustomTextureExplanation {
        missing_compression: WgpuCustomTextureCompression::None,
        status,
    };
    let WgpuCustomTextureDescriptor {
        depth_or_array_layers: layers,
        dimension,
        format,
        height,
        mip_level_count,
        width,
    } = *descriptor;
    let square = width == height;
    let shaped = match dimension {
        wgpu::TextureViewDimension::D2 => layers == 1,
        wgpu::TextureViewDimension::D2Array | wgpu::TextureViewDimension::D3 => layers >= 1,
        wgpu::TextureViewDimension::Cube => square && layers == 6,
        wgpu::TextureViewDimension::CubeArray => square && layers >= 6 && layers % 6 == 0,
        wgpu::TextureViewDimension::D1 => false,
    };
    if !shaped {
        return explain(WgpuCustomTextureStatus::InvalidShape);
    }
    let native = get_wgpu_render_state_native_device(state);
    let limits = native.device.limits();
    let volume = dimension == wgpu::TextureViewDimension::D3;
    let within_limits = if volume {
        width.max(height).max(layers) <= limits.max_texture_dimension_3d
    } else {
        width.max(height) <= limits.max_texture_dimension_2d
            && layers <= limits.max_texture_array_layers
    };
    if width == 0 || height == 0 || !within_limits {
        return explain(WgpuCustomTextureStatus::InvalidExtent);
    }
    let full_chain = if volume {
        32 - width.max(height).max(layers).leading_zeros()
    } else {
        crate::get_wgpu_mip_level_count(width, height)
    };
    if mip_level_count > full_chain {
        return explain(WgpuCustomTextureStatus::InvalidMipLevelCount);
    }
    let format = format.unwrap_or(state.format);
    if format.is_depth_stencil_format() {
        return explain(WgpuCustomTextureStatus::AttachmentOnlyFormat);
    }
    if !format.is_compressed() {
        return explain(WgpuCustomTextureStatus::Creatable);
    }
    if volume {
        return explain(WgpuCustomTextureStatus::CompressedDimension);
    }
    let (block_width, block_height) = format.block_dimensions();
    if width % block_width != 0 || height % block_height != 0 {
        return explain(WgpuCustomTextureStatus::UnalignedCompressedExtent);
    }
    let needed = format.required_features();
    if !native.device.features().contains(needed) {
        let family = if needed.contains(wgpu::Features::TEXTURE_COMPRESSION_BC) {
            WgpuCustomTextureCompression::Bc
        } else if needed.contains(wgpu::Features::TEXTURE_COMPRESSION_ETC2) {
            WgpuCustomTextureCompression::Etc2
        } else {
            WgpuCustomTextureCompression::Astc
        };
        return WgpuCustomTextureExplanation {
            missing_compression: family,
            status: WgpuCustomTextureStatus::MissingCompression,
        };
    }
    return explain(WgpuCustomTextureStatus::Creatable);
}

// The first draw of a batch the recorder refuses, checking each with `refuses` and its dynamic
// offsets against the bound groups; a refusal of the whole batch (no pipeline, or a dynamic offset
// count that does not match) names draw 0. `None` when every draw passes, an empty batch included.
fn find_refused_wgpu_custom_draw(
    recorder: &WgpuCustomDrawRecorder,
    draw_count: usize,
    dynamic_offsets: &[u32],
    refuses: impl Fn(usize) -> bool,
) -> Option<usize> {
    if draw_count == 0 {
        return None;
    }
    let per_draw: usize = recorder
        .dynamic_groups
        .values()
        .map(|(_, bindings)| bindings.len())
        .sum();
    let counted = dynamic_offsets.is_empty()
        || per_draw
            .checked_mul(draw_count)
            .is_some_and(|count| count == dynamic_offsets.len());
    if recorder.pipeline.is_none() || !counted {
        return Some(0);
    }
    return (0..draw_count).find(|&draw| {
        if refuses(draw) {
            return true;
        }
        if dynamic_offsets.is_empty() {
            return false;
        }
        let mut at = draw * per_draw;
        return recorder.dynamic_groups.values().any(|(_, bindings)| {
            let offsets = &dynamic_offsets[at..at + bindings.len()];
            at += bindings.len();
            return !are_wgpu_dynamic_offsets_valid(bindings, offsets);
        });
    });
}

// Encodes the draw's own recorded commands at once; always true, so a draw call can return its
// recording result through it.
fn flush_wgpu_custom_draw_recorder(draw: &mut WgpuCustomDraw<'_>) -> bool {
    let recorder = get_wgpu_custom_draw_recorder(draw);
    let target = recorder.target;
    let commands = std::mem::take(&mut recorder.commands);
    encode_commands(draw, &target, &commands);
    return true;
}

/// Renders mip levels 1 and up of every layer of `texture` by downsampling each level from the one
/// above, submits that work on the state's queue and returns true (TS `generateWgpuTextureMipmaps`).
/// The texture must be a 2D, 2D-array or cube texture created with its full mip chain and render
/// attachment use, in a filterable, renderable format (`Rgba32Float` is neither); a single-level
/// texture returns true without work. A partial chain, a volume texture, an unfilterable format, a
/// texture from another device, a device validation error or a contained panic returns false.
pub fn generate_wgpu_texture_mipmaps(state: &mut WgpuRenderState, texture: &wgpu::Texture) -> bool {
    let (width, height, format) = (texture.width(), texture.height(), texture.format());
    if texture.dimension() != wgpu::TextureDimension::D2
        || texture.mip_level_count() != crate::get_wgpu_mip_level_count(width, height)
        || format == wgpu::TextureFormat::Rgba32Float
        || !texture
            .usage()
            .contains(wgpu::TextureUsages::RENDER_ATTACHMENT)
    {
        return false;
    }
    if texture.mip_level_count() == 1 {
        return true;
    }
    let device = get_wgpu_render_state_native_device(state).device.clone();
    return validate_wgpu_device_call(&device, || {
        crate::generate_wgpu_mipmaps(state, texture, width, height, format);
    })
    .is_some();
}

// The stencil test of a pipeline drawn inside Flight's pass: it passes everywhere outside a clip,
// and only inside the clip's stencil value within one.
fn get_clip_stencil_face(clipped: bool) -> wgpu::StencilFaceState {
    return wgpu::StencilFaceState {
        compare: if clipped {
            wgpu::CompareFunction::Equal
        } else {
            wgpu::CompareFunction::Always
        },
        ..wgpu::StencilFaceState::IGNORE
    };
}

fn get_draw_range(first: u32, count: u32) -> Option<std::ops::Range<u32>> {
    return Some(first..first.checked_add(count)?);
}

/// The draw's own recorder: what it has bound, so each command is checked before it is encoded.
// flight-lint: allow(conform-extra) the draw's validation state; TS keeps it on the draw object
pub fn get_wgpu_custom_draw_recorder<'scope>(
    draw: &'scope mut WgpuCustomDraw<'_>,
) -> &'scope mut WgpuCustomDrawRecorder {
    if crate::wgpu_render_pass::get_wgpu_custom_draw_recorder_slot(draw).is_none() {
        let recorder = create_wgpu_custom_draw_recorder(draw);
        *crate::wgpu_render_pass::get_wgpu_custom_draw_recorder_slot(draw) = Some(recorder);
    }
    return crate::wgpu_render_pass::get_wgpu_custom_draw_recorder_slot(draw)
        .as_mut()
        .expect("the recorder was just created");
}

// The descriptor's mip level count, 0 resolved to the full chain of its largest side.
fn get_wgpu_texture_descriptor_mip_level_count(descriptor: &WgpuCustomTextureDescriptor) -> u32 {
    if descriptor.mip_level_count != 0 {
        return descriptor.mip_level_count;
    }
    let WgpuCustomTextureDescriptor {
        depth_or_array_layers: layers,
        width,
        height,
        ..
    } = *descriptor;
    if descriptor.dimension == wgpu::TextureViewDimension::D3 {
        return 32 - width.max(height).max(layers).leading_zeros();
    }
    return crate::get_wgpu_mip_level_count(width, height);
}

// The size a 2D region of a block-compressed level moves at: its own size when it covers whole
// blocks, rounded up to whole blocks on an axis where it reaches the level's edge (a 2x2 or 1x1
// level is one physical 4x4 block), or None when it starts off a block or stops short of one
// elsewhere. Uncompressed formats have 1x1 blocks and always move at their own size.
fn get_wgpu_texture_physical_region(
    texture: &wgpu::Texture,
    mip_level: u32,
    origin: [u32; 2],
    extent: [u32; 2],
) -> Option<[u32; 2]> {
    let (block_width, block_height) = texture.format().block_dimensions();
    let blocks = [block_width, block_height];
    let limits = [
        (texture.width() >> mip_level).max(1),
        (texture.height() >> mip_level).max(1),
    ];
    let mut physical = [0u32; 2];
    for axis in 0..2 {
        let block = blocks[axis];
        if origin[axis] % block != 0 {
            return None;
        }
        if extent[axis] % block == 0 {
            physical[axis] = extent[axis];
        } else if origin[axis] + extent[axis] == limits[axis] {
            physical[axis] = extent[axis].div_ceil(block) * block;
        } else {
            return None;
        }
    }
    return Some(physical);
}

fn immediate_data_support(device: &wgpu::Device, size: u32) -> &'static str {
    if !size.is_multiple_of(4) {
        return "unaligned-size";
    }
    if size != 0 && !device.features().contains(wgpu::Features::IMMEDIATES) {
        return "feature-unavailable";
    }
    if size > device.limits().max_immediate_size {
        return "limit-exceeded";
    }
    return "available";
}

// A component wgpu accepts without an optional feature: no dual-source factor, and min and max
// with both factors one.
fn is_wgpu_custom_blend_component_valid(component: &wgpu::BlendComponent) -> bool {
    use wgpu::BlendFactor as F;
    let factors = [component.src_factor, component.dst_factor];
    if factors.iter().any(|factor| {
        matches!(
            factor,
            F::Src1 | F::OneMinusSrc1 | F::Src1Alpha | F::OneMinusSrc1Alpha
        )
    }) {
        return false;
    }
    let factorless = matches!(
        component.operation,
        wgpu::BlendOperation::Min | wgpu::BlendOperation::Max
    );
    return !factorless || factors == [F::One, F::One];
}

// Whether the region at `origin` of `extent` lies inside `mip_level` of `texture`; a volume's depth
// shrinks with the level, an array's layer count does not.
fn is_wgpu_texture_region_inside(
    texture: &wgpu::Texture,
    mip_level: u32,
    origin: [u32; 3],
    extent: [u32; 3],
) -> bool {
    if mip_level >= texture.mip_level_count() {
        return false;
    }
    let level_depth = if texture.dimension() == wgpu::TextureDimension::D3 {
        (texture.depth_or_array_layers() >> mip_level).max(1)
    } else {
        texture.depth_or_array_layers()
    };
    let limits = [
        (texture.width() >> mip_level).max(1),
        (texture.height() >> mip_level).max(1),
        level_depth,
    ];
    return (0..3).all(|axis| {
        return origin[axis]
            .checked_add(extent[axis])
            .is_some_and(|end| end <= limits[axis]);
    });
}

// Records a non-indexed draw of `range`, already checked.
fn push_wgpu_custom_draw(recorder: &mut WgpuCustomDrawRecorder, range: &WgpuCustomDrawRange) {
    let vertices = range.first_vertex..range.first_vertex + range.vertex_count;
    let instances = range.first_instance..range.first_instance + range.instance_count;
    recorder
        .commands
        .push(WgpuCustomDrawCommand::Draw(vertices, instances));
}

// Records an indexed draw of `range`, already checked.
fn push_wgpu_custom_indexed_draw(
    recorder: &mut WgpuCustomDrawRecorder,
    range: &WgpuCustomIndexedDrawRange,
) {
    let indices = range.first_index..range.first_index + range.index_count;
    let instances = range.first_instance..range.first_instance + range.instance_count;
    recorder.commands.push(WgpuCustomDrawCommand::DrawIndexed(
        indices,
        range.base_vertex,
        instances,
    ));
}

/// Reads a `width` by `height` by `depth_or_layers` region of `mip_level` of `texture` at (`x`, `y`,
/// `z`) into `out` as tightly packed rows, layer after layer, exactly as `write_wgpu_texture` takes
/// them with `bytes_per_row` of `width` texels and `rows_per_image` of `height`, so a write then a
/// read round-trips (TS `readWgpuTexture`, which resolves asynchronously). Blocks until the device
/// has finished the work the queue already has; Flight's open frame is not yet submitted, so its
/// draws are not seen. The texture is single-sample, can be copied from, and has an uncompressed
/// color format (read a multisampled target through its resolve). A region outside the level,
/// `out` shorter than the region, anything else, a device validation error or a contained panic
/// returns false; `out` is then left as it was.
pub fn read_wgpu_texture(
    state: &WgpuRenderState,
    texture: &wgpu::Texture,
    mip_level: u32,
    x: u32,
    y: u32,
    z: u32,
    width: u32,
    height: u32,
    depth_or_layers: u32,
    out: &mut Uint8Array,
) -> bool {
    let format = texture.format();
    let Some(texel_size) = format.block_copy_size(None) else {
        return false;
    };
    let extent = [width, height, depth_or_layers];
    if width == 0
        || height == 0
        || depth_or_layers == 0
        || format.is_compressed()
        || format.is_depth_stencil_format()
        || texture.sample_count() != 1
        || !texture.usage().contains(wgpu::TextureUsages::COPY_SRC)
        || !is_wgpu_texture_region_inside(texture, mip_level, [x, y, z], extent)
    {
        return false;
    }
    let row_length = u64::from(width) * u64::from(texel_size);
    let rows = u64::from(height) * u64::from(depth_or_layers);
    if (out.len() as u64) < row_length * rows {
        return false;
    }
    let alignment = u64::from(wgpu::COPY_BYTES_PER_ROW_ALIGNMENT);
    let padded_row = row_length.div_ceil(alignment) * alignment;
    let native = get_wgpu_render_state_native_device(state);
    let device = &native.device;
    let staging = validate_wgpu_device_call(device, || {
        let buffer = device.create_buffer(&wgpu::BufferDescriptor {
            label: None,
            size: padded_row * rows,
            usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
            mapped_at_creation: false,
        });
        let mut encoder =
            device.create_command_encoder(&wgpu::CommandEncoderDescriptor { label: None });
        encoder.copy_texture_to_buffer(
            wgpu::TexelCopyTextureInfo {
                texture,
                mip_level,
                origin: wgpu::Origin3d { x, y, z },
                aspect: wgpu::TextureAspect::All,
            },
            wgpu::TexelCopyBufferInfo {
                buffer: &buffer,
                layout: wgpu::TexelCopyBufferLayout {
                    offset: 0,
                    bytes_per_row: Some(padded_row as u32),
                    rows_per_image: Some(height),
                },
            },
            wgpu::Extent3d {
                width,
                height,
                depth_or_array_layers: depth_or_layers,
            },
        );
        native.queue.submit([encoder.finish()]);
        return buffer;
    });
    let Some(staging) = staging else {
        return false;
    };
    let mapped = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
    let signal = mapped.clone();
    staging
        .slice(..)
        .map_async(wgpu::MapMode::Read, move |result| {
            signal.store(result.is_ok(), std::sync::atomic::Ordering::Release);
        });
    if device.poll(wgpu::PollType::wait_indefinitely()).is_err()
        || !mapped.load(std::sync::atomic::Ordering::Acquire)
    {
        return false;
    }
    let copied = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let Ok(view) = staging.slice(..).get_mapped_range() else {
            return false;
        };
        for row in 0..rows as usize {
            let from = row * padded_row as usize;
            let to = row * row_length as usize;
            out[to..to + row_length as usize]
                .copy_from_slice(&view[from..from + row_length as usize]);
        }
        return true;
    }))
    .unwrap_or(false);
    staging.unmap();
    return copied;
}

// Records, ahead of draw `draw` of a batch, a rebinding of each bound group with dynamic bindings
// at that draw's offsets; nothing when the batch keeps the bound offsets.
fn record_wgpu_custom_dynamic_offsets(
    recorder: &mut WgpuCustomDrawRecorder,
    dynamic_offsets: &[u32],
    draw: usize,
) {
    if dynamic_offsets.is_empty() {
        return;
    }
    let per_draw: usize = recorder
        .dynamic_groups
        .values()
        .map(|(_, bindings)| bindings.len())
        .sum();
    let mut at = draw * per_draw;
    for (index, (group, bindings)) in &recorder.dynamic_groups {
        let offsets = dynamic_offsets[at..at + bindings.len()].to_vec();
        at += bindings.len();
        recorder.commands.push(WgpuCustomDrawCommand::SetBindGroup(
            *index,
            group.clone(),
            offsets,
        ));
    }
}

/// Records `group` at bind group `index` with its dynamic offsets, one per dynamic buffer binding in
/// binding order, and returns true (TS `setWgpuCustomDrawBindGroup`). See
/// `set_wgpu_custom_draw_recorder_bind_group`.
pub fn set_wgpu_custom_draw_bind_group(
    draw: &mut WgpuCustomDraw<'_>,
    index: u32,
    group: &WgpuCustomBindGroup,
    offsets: &Uint32Array,
) -> bool {
    let recorded = set_wgpu_custom_draw_recorder_bind_group(
        get_wgpu_custom_draw_recorder(draw),
        index,
        group,
        offsets,
    );
    return recorded && flush_wgpu_custom_draw_recorder(draw);
}

/// Records the blend constant the constant blend factors read for later draws and returns true (TS
/// `setWgpuCustomDrawBlendConstant`). Flight restores its own when the draw ends. See
/// `set_wgpu_custom_draw_recorder_blend_constant`.
// flight-lint: allow(f64) the blend constant is a wgpu::Color, whose channels are f64
pub fn set_wgpu_custom_draw_blend_constant(
    draw: &mut WgpuCustomDraw<'_>,
    red: f64,
    green: f64,
    blue: f64,
    alpha: f64,
) -> bool {
    let recorded = set_wgpu_custom_draw_recorder_blend_constant(
        get_wgpu_custom_draw_recorder(draw),
        red,
        green,
        blue,
        alpha,
    );
    return recorded && flush_wgpu_custom_draw_recorder(draw);
}

/// Records aligned immediate bytes for subsequent draws until overwritten or a pipeline is set.
/// Setting a pipeline zeroes its declared range. Invalid writes leave the current values intact.
pub fn set_wgpu_custom_draw_immediates(
    draw: &mut WgpuCustomDraw<'_>,
    offset: u32,
    data: &Uint8Array,
) -> bool {
    let recorded =
        set_wgpu_custom_draw_recorder_immediates(get_wgpu_custom_draw_recorder(draw), offset, data);
    return recorded && flush_wgpu_custom_draw_recorder(draw);
}

/// Records `buffer` from `offset` as the index buffer and returns true (TS
/// `setWgpuCustomDrawIndexBuffer`). See `set_wgpu_custom_draw_recorder_index_buffer`.
pub fn set_wgpu_custom_draw_index_buffer(
    draw: &mut WgpuCustomDraw<'_>,
    buffer: &wgpu::Buffer,
    format: wgpu::IndexFormat,
    offset: u64,
) -> bool {
    let recorded = set_wgpu_custom_draw_recorder_index_buffer(
        get_wgpu_custom_draw_recorder(draw),
        buffer,
        format,
        offset,
    );
    return recorded && flush_wgpu_custom_draw_recorder(draw);
}

/// Records `pipeline` as the pipeline of later draws and returns true (TS
/// `setWgpuCustomDrawPipeline`). See `set_wgpu_custom_draw_recorder_pipeline`.
pub fn set_wgpu_custom_draw_pipeline(
    draw: &mut WgpuCustomDraw<'_>,
    pipeline: &WgpuCustomRenderPipeline,
) -> bool {
    let recorded =
        set_wgpu_custom_draw_recorder_pipeline(get_wgpu_custom_draw_recorder(draw), pipeline);
    return recorded && flush_wgpu_custom_draw_recorder(draw);
}

/// Records `group` at bind group `index` into a recorder and returns true. The group must come
/// from the recorder's device, the index must be under the device's bind group limit, and `offsets`
/// must give one offset per dynamic buffer binding in binding order, each aligned and keeping its
/// range inside its buffer. Otherwise returns false and records nothing.
// flight-lint: allow(conform-extra) the detached form of set_wgpu_custom_draw_bind_group the C bridge records through
pub fn set_wgpu_custom_draw_recorder_bind_group(
    recorder: &mut WgpuCustomDrawRecorder,
    index: u32,
    group: &WgpuCustomBindGroup,
    offsets: &Uint32Array,
) -> bool {
    if !Arc::ptr_eq(&group.device, &recorder.device_identity)
        || index >= recorder.max_bind_groups
        || !are_wgpu_dynamic_offsets_valid(&group.dynamic_bindings, offsets)
    {
        return false;
    }
    recorder.bind_groups.insert(index, group.layout.clone());
    if group.dynamic_bindings.is_empty() {
        recorder.dynamic_groups.remove(&index);
    } else {
        recorder.dynamic_groups.insert(
            index,
            (group.native.clone(), group.dynamic_bindings.clone()),
        );
    }
    recorder.commands.push(WgpuCustomDrawCommand::SetBindGroup(
        index,
        group.native.clone(),
        offsets.to_vec(),
    ));
    return true;
}

/// Records the blend constant for a recorder's later draws and returns true. A non-finite channel
/// returns false and records nothing.
// flight-lint: allow(conform-extra) the detached form of set_wgpu_custom_draw_blend_constant the C bridge records through
// flight-lint: allow(f64) the blend constant is a wgpu::Color, whose channels are f64
pub fn set_wgpu_custom_draw_recorder_blend_constant(
    recorder: &mut WgpuCustomDrawRecorder,
    red: f64,
    green: f64,
    blue: f64,
    alpha: f64,
) -> bool {
    if ![red, green, blue, alpha]
        .iter()
        .all(|channel| channel.is_finite())
    {
        return false;
    }
    recorder
        .commands
        .push(WgpuCustomDrawCommand::SetBlendConstant(wgpu::Color {
            r: red,
            g: green,
            b: blue,
            a: alpha,
        }));
    return true;
}

/// Copies one nonempty, word-aligned write inside the current pipeline's immediate range.
// flight-lint: allow(conform-extra) the detached form of set_wgpu_custom_draw_immediates the C bridge records through
pub fn set_wgpu_custom_draw_recorder_immediates(
    recorder: &mut WgpuCustomDrawRecorder,
    offset: u32,
    data: &Uint8Array,
) -> bool {
    let Some(shape) = &recorder.pipeline else {
        return false;
    };
    if data.is_empty()
        || !offset.is_multiple_of(4)
        || !data.len().is_multiple_of(4)
        || data.len() > shape.immediate_size.saturating_sub(offset) as usize
    {
        return false;
    }
    recorder
        .commands
        .push(WgpuCustomDrawCommand::SetImmediates(offset, data.to_vec()));
    return true;
}

/// Records `buffer` from `offset` as the index buffer of a recorder and returns true. The buffer
/// must be an index buffer and `offset` aligned to the format and before its end. Otherwise
/// returns false and records nothing.
// flight-lint: allow(conform-extra) the detached form of set_wgpu_custom_draw_index_buffer the C bridge records through
pub fn set_wgpu_custom_draw_recorder_index_buffer(
    recorder: &mut WgpuCustomDrawRecorder,
    buffer: &wgpu::Buffer,
    format: wgpu::IndexFormat,
    offset: u64,
) -> bool {
    let alignment = match format {
        wgpu::IndexFormat::Uint16 => 2,
        wgpu::IndexFormat::Uint32 => 4,
    };
    if !buffer.usage().contains(wgpu::BufferUsages::INDEX)
        || offset % alignment != 0
        || offset >= buffer.size()
    {
        return false;
    }
    recorder.index_buffer = Some((format, buffer.size() - offset));
    recorder
        .commands
        .push(WgpuCustomDrawCommand::SetIndexBuffer(
            buffer.clone(),
            format,
            offset,
        ));
    return true;
}

/// Records `pipeline` as the pipeline of a recorder's later draws and returns true. The pipeline
/// must come from the recorder's device and match its target's formats, sample count and clip
/// state. Otherwise returns false and records nothing.
// flight-lint: allow(conform-extra) the detached form of set_wgpu_custom_draw_pipeline the C bridge records through
pub fn set_wgpu_custom_draw_recorder_pipeline(
    recorder: &mut WgpuCustomDrawRecorder,
    pipeline: &WgpuCustomRenderPipeline,
) -> bool {
    let shape = &pipeline.shape;
    let target = &recorder.target;
    let matches = Arc::ptr_eq(&pipeline.device, &recorder.device_identity)
        && shape.color_format == target.color_format
        && shape.depth_stencil_format == target.depth_stencil_format
        && shape.sample_count == target.sample_count
        && shape.clipped == (target.stencil_reference != 0)
        && (!shape.caller_stencil || target.caller_owned);
    if !matches {
        return false;
    }
    recorder.pipeline = Some(shape.clone());
    recorder
        .commands
        .push(WgpuCustomDrawCommand::SetPipeline(pipeline.native.clone()));
    if shape.immediate_size != 0 {
        recorder.commands.push(WgpuCustomDrawCommand::SetImmediates(
            0,
            vec![0; shape.immediate_size as usize],
        ));
    }
    return true;
}

/// Records a scissor rectangle in physical pixels for a recorder's later draws and returns true. It
/// must lie inside the target's extent and replaces the scissor of the clip the draw sits inside;
/// the clip's stencil test still applies. Otherwise returns false and records nothing.
// flight-lint: allow(conform-extra) the detached form of set_wgpu_custom_draw_scissor_rect the C bridge records through
pub fn set_wgpu_custom_draw_recorder_scissor_rect(
    recorder: &mut WgpuCustomDrawRecorder,
    x: u32,
    y: u32,
    width: u32,
    height: u32,
) -> bool {
    let target = &recorder.target;
    let inside = x.checked_add(width).is_some_and(|end| end <= target.width)
        && y.checked_add(height)
            .is_some_and(|end| end <= target.height);
    if !inside {
        return false;
    }
    recorder
        .commands
        .push(WgpuCustomDrawCommand::SetScissorRect([x, y, width, height]));
    return true;
}

/// Records the stencil reference for a recorder's later draws and returns true. Only a caller-owned
/// target owns its stencil reference; inside Flight's pass the reference is the clip's, so a recorder
/// for Flight's pass returns false and records nothing.
// flight-lint: allow(conform-extra) the detached form of set_wgpu_custom_draw_stencil_reference the C bridge records through
pub fn set_wgpu_custom_draw_recorder_stencil_reference(
    recorder: &mut WgpuCustomDrawRecorder,
    reference: u32,
) -> bool {
    if !recorder.target.caller_owned {
        return false;
    }
    recorder
        .commands
        .push(WgpuCustomDrawCommand::SetStencilReference(reference));
    return true;
}

/// Records `buffer` from `offset` at vertex buffer `slot` of a recorder and returns true. The
/// buffer must be a vertex buffer, `slot` under the device's vertex buffer limit, and `offset` a
/// multiple of 4 before its end. Otherwise returns false and records nothing.
// flight-lint: allow(conform-extra) the detached form of set_wgpu_custom_draw_vertex_buffer the C bridge records through
pub fn set_wgpu_custom_draw_recorder_vertex_buffer(
    recorder: &mut WgpuCustomDrawRecorder,
    slot: u32,
    buffer: &wgpu::Buffer,
    offset: u64,
) -> bool {
    if !buffer.usage().contains(wgpu::BufferUsages::VERTEX)
        || slot >= recorder.max_vertex_buffers
        || offset % 4 != 0
        || offset >= buffer.size()
    {
        return false;
    }
    recorder.vertex_buffers.insert(slot, buffer.size() - offset);
    recorder
        .commands
        .push(WgpuCustomDrawCommand::SetVertexBuffer(
            slot,
            buffer.clone(),
            offset,
        ));
    return true;
}

/// Records a viewport in physical pixels for a recorder's later draws and returns true. It must lie
/// inside the target's extent, with depths `0 <= min_depth <= max_depth <= 1`. Otherwise returns
/// false and records nothing.
// flight-lint: allow(conform-extra) the detached form of set_wgpu_custom_draw_viewport the C bridge records through
pub fn set_wgpu_custom_draw_recorder_viewport(
    recorder: &mut WgpuCustomDrawRecorder,
    x: f32,
    y: f32,
    width: f32,
    height: f32,
    min_depth: f32,
    max_depth: f32,
) -> bool {
    let target = &recorder.target;
    let inside = x >= 0.0
        && y >= 0.0
        && width > 0.0
        && height > 0.0
        && x + width <= target.width as f32
        && y + height <= target.height as f32;
    let depths = (0.0..=1.0).contains(&min_depth)
        && (0.0..=1.0).contains(&max_depth)
        && min_depth <= max_depth;
    if !inside || !depths {
        return false;
    }
    recorder.commands.push(WgpuCustomDrawCommand::SetViewport([
        x, y, width, height, min_depth, max_depth,
    ]));
    return true;
}

/// Records a scissor rectangle in physical pixels and returns true (TS
/// `setWgpuCustomDrawScissorRect`). Flight restores its own scissor when the draw ends. See
/// `set_wgpu_custom_draw_recorder_scissor_rect`.
pub fn set_wgpu_custom_draw_scissor_rect(
    draw: &mut WgpuCustomDraw<'_>,
    x: u32,
    y: u32,
    width: u32,
    height: u32,
) -> bool {
    let recorded = set_wgpu_custom_draw_recorder_scissor_rect(
        get_wgpu_custom_draw_recorder(draw),
        x,
        y,
        width,
        height,
    );
    return recorded && flush_wgpu_custom_draw_recorder(draw);
}

/// Records the reference a caller stencil test compares and replaces with for the draw's later
/// draws (TS `setWgpuCustomDrawStencilReference`). See
/// `set_wgpu_custom_draw_recorder_stencil_reference`.
pub fn set_wgpu_custom_draw_stencil_reference(
    draw: &mut WgpuCustomDraw<'_>,
    reference: u32,
) -> bool {
    let recorded = set_wgpu_custom_draw_recorder_stencil_reference(
        get_wgpu_custom_draw_recorder(draw),
        reference,
    );
    return recorded && flush_wgpu_custom_draw_recorder(draw);
}

/// Records `buffer` from `offset` at vertex buffer `slot` and returns true (TS
/// `setWgpuCustomDrawVertexBuffer`). See `set_wgpu_custom_draw_recorder_vertex_buffer`.
pub fn set_wgpu_custom_draw_vertex_buffer(
    draw: &mut WgpuCustomDraw<'_>,
    slot: u32,
    buffer: &wgpu::Buffer,
    offset: u64,
) -> bool {
    let recorded = set_wgpu_custom_draw_recorder_vertex_buffer(
        get_wgpu_custom_draw_recorder(draw),
        slot,
        buffer,
        offset,
    );
    return recorded && flush_wgpu_custom_draw_recorder(draw);
}

/// Records a viewport in physical pixels and returns true (TS `setWgpuCustomDrawViewport`). Flight
/// restores its own viewport when the draw ends. See `set_wgpu_custom_draw_recorder_viewport`.
pub fn set_wgpu_custom_draw_viewport(
    draw: &mut WgpuCustomDraw<'_>,
    x: f32,
    y: f32,
    width: f32,
    height: f32,
    min_depth: f32,
    max_depth: f32,
) -> bool {
    let recorded = set_wgpu_custom_draw_recorder_viewport(
        get_wgpu_custom_draw_recorder(draw),
        x,
        y,
        width,
        height,
        min_depth,
        max_depth,
    );
    return recorded && flush_wgpu_custom_draw_recorder(draw);
}

/// Sets a render pipeline descriptor's color blending (TS `setWgpuRenderPipelineBlend`) and returns
/// true.
pub fn set_wgpu_render_pipeline_blend(
    descriptor: &mut WgpuCustomRenderPipelineDescriptor,
    preset: WgpuCustomBlendPreset,
) -> bool {
    descriptor.blend = match preset {
        WgpuCustomBlendPreset::Replace => None,
        WgpuCustomBlendPreset::PremultipliedAlpha => {
            Some(wgpu::BlendState::PREMULTIPLIED_ALPHA_BLENDING)
        }
        WgpuCustomBlendPreset::StraightAlpha => Some(wgpu::BlendState::ALPHA_BLENDING),
    };
    return true;
}

/// Sets a render pipeline descriptor's color blending from separate color and alpha components
/// and returns true (TS `setWgpuRenderPipelineBlendComponents`). The constant factors read the
/// custom draw's blend constant. Min and max take no factors, so both factors of such a component
/// must be one. A dual-source factor (it needs a device feature Flight does not request) or a min
/// or max component with another factor returns false and leaves `descriptor` unchanged.
pub fn set_wgpu_render_pipeline_blend_components(
    descriptor: &mut WgpuCustomRenderPipelineDescriptor,
    color_src_factor: wgpu::BlendFactor,
    color_dst_factor: wgpu::BlendFactor,
    color_operation: wgpu::BlendOperation,
    alpha_src_factor: wgpu::BlendFactor,
    alpha_dst_factor: wgpu::BlendFactor,
    alpha_operation: wgpu::BlendOperation,
) -> bool {
    let color = wgpu::BlendComponent {
        src_factor: color_src_factor,
        dst_factor: color_dst_factor,
        operation: color_operation,
    };
    let alpha = wgpu::BlendComponent {
        src_factor: alpha_src_factor,
        dst_factor: alpha_dst_factor,
        operation: alpha_operation,
    };
    if !is_wgpu_custom_blend_component_valid(&color)
        || !is_wgpu_custom_blend_component_valid(&alpha)
    {
        return false;
    }
    descriptor.blend = Some(wgpu::BlendState { color, alpha });
    return true;
}

/// Sets a render pipeline descriptor's depth test and returns true (TS
/// `setWgpuRenderPipelineDepth`). Draws share the depth of Flight's pass, so a depth test sees what
/// earlier draws in the pass wrote.
/// Sets the colour channels the pipeline writes, as `WgpuColorWrite` bits (TS
/// `setWgpuRenderPipelineColorWriteMask`). Zero writes no channel. Refuses an unknown bit without a
/// change.
pub fn set_wgpu_render_pipeline_color_write_mask(
    descriptor: &mut WgpuCustomRenderPipelineDescriptor,
    mask: u32,
) -> bool {
    let Some(writes) = wgpu::ColorWrites::from_bits(mask) else {
        return false;
    };
    descriptor.color_write_mask = writes;
    return true;
}

pub fn set_wgpu_render_pipeline_depth(
    descriptor: &mut WgpuCustomRenderPipelineDescriptor,
    write: bool,
    compare: wgpu::CompareFunction,
) -> bool {
    descriptor.depth_compare = compare;
    descriptor.depth_write = write;
    return true;
}

/// Declares a word-aligned immediate byte range. Zero disables it. Creation checks device support.
pub fn set_wgpu_render_pipeline_immediate_size(
    descriptor: &mut WgpuCustomRenderPipelineDescriptor,
    size: u32,
) -> bool {
    if !size.is_multiple_of(4) {
        return false;
    }
    descriptor.immediate_size = size;
    return true;
}

/// Sets a render pipeline descriptor's primitive state and returns true (TS
/// `setWgpuRenderPipelinePrimitive`); `None` culls nothing.
pub fn set_wgpu_render_pipeline_primitive(
    descriptor: &mut WgpuCustomRenderPipelineDescriptor,
    topology: wgpu::PrimitiveTopology,
    cull_mode: Option<wgpu::Face>,
    front_face: wgpu::FrontFace,
) -> bool {
    descriptor.topology = topology;
    descriptor.cull_mode = cull_mode;
    descriptor.front_face = front_face;
    return true;
}

/// Sets the compare function and the operations on stencil failure, depth failure and pass for
/// `face` of the descriptor's own stencil test, and returns true (TS
/// `setWgpuRenderPipelineStencilFace`). See `set_wgpu_render_pipeline_stencil_masks`.
pub fn set_wgpu_render_pipeline_stencil_face(
    descriptor: &mut WgpuCustomRenderPipelineDescriptor,
    face: WgpuCustomStencilFace,
    compare: wgpu::CompareFunction,
    fail_operation: wgpu::StencilOperation,
    depth_fail_operation: wgpu::StencilOperation,
    pass_operation: wgpu::StencilOperation,
) -> bool {
    let state = wgpu::StencilFaceState {
        compare,
        fail_op: fail_operation,
        depth_fail_op: depth_fail_operation,
        pass_op: pass_operation,
    };
    let stencil = descriptor.stencil.get_or_insert(CALLER_STENCIL_START);
    if face != WgpuCustomStencilFace::Back {
        stencil.front = state;
    }
    if face != WgpuCustomStencilFace::Front {
        stencil.back = state;
    }
    return true;
}

/// Sets the read and write masks of the descriptor's own stencil test and returns true (TS
/// `setWgpuRenderPipelineStencilMasks`). The first stencil setter gives the descriptor a stencil test
/// of its own, which runs only on a caller-owned target, starting from an always-passing test that
/// keeps every value, both masks 0xff.
pub fn set_wgpu_render_pipeline_stencil_masks(
    descriptor: &mut WgpuCustomRenderPipelineDescriptor,
    read_mask: u32,
    write_mask: u32,
) -> bool {
    let stencil = descriptor.stencil.get_or_insert(CALLER_STENCIL_START);
    stencil.read_mask = read_mask;
    stencil.write_mask = write_mask;
    return true;
}

/// Sets the address mode of each axis and returns true (TS `setWgpuSamplerDescriptorAddressModes`).
pub fn set_wgpu_sampler_descriptor_address_modes(
    descriptor: &mut WgpuCustomSamplerDescriptor,
    u: wgpu::AddressMode,
    v: wgpu::AddressMode,
    w: wgpu::AddressMode,
) -> bool {
    descriptor.address_mode_u = u;
    descriptor.address_mode_v = v;
    descriptor.address_mode_w = w;
    return true;
}

/// Sets the magnification, minification and mipmap filters and returns true (TS
/// `setWgpuSamplerDescriptorFilters`).
pub fn set_wgpu_sampler_descriptor_filters(
    descriptor: &mut WgpuCustomSamplerDescriptor,
    mag_filter: wgpu::FilterMode,
    min_filter: wgpu::FilterMode,
    mipmap_filter: wgpu::MipmapFilterMode,
) -> bool {
    descriptor.mag_filter = mag_filter;
    descriptor.min_filter = min_filter;
    descriptor.mipmap_filter = mipmap_filter;
    return true;
}

/// Accepts only a zero LOD bias, which leaves the descriptor as it is (TS
/// `setWgpuSamplerDescriptorLodBias`). WebGPU samplers have no LOD bias, so any other value returns
/// false; `explain_wgpu_sampler_lod_bias` says why.
pub fn set_wgpu_sampler_descriptor_lod_bias(
    _descriptor: &mut WgpuCustomSamplerDescriptor,
    bias: f32,
) -> bool {
    return bias == 0.0;
}

/// Sets the lowest and highest mip level the sampler reaches and returns true (TS
/// `setWgpuSamplerDescriptorLodClamps`). A negative or non-finite minimum, or a maximum that is NaN
/// or below the minimum, returns false without a change; an infinite maximum is allowed.
pub fn set_wgpu_sampler_descriptor_lod_clamps(
    descriptor: &mut WgpuCustomSamplerDescriptor,
    min: f32,
    max: f32,
) -> bool {
    if !min.is_finite() || min < 0.0 || max.is_nan() || max < min {
        return false;
    }
    descriptor.lod_min_clamp = min;
    descriptor.lod_max_clamp = max;
    return true;
}

/// Sets the maximum anisotropy, 1 to 16, and returns true (TS
/// `setWgpuSamplerDescriptorMaxAnisotropy`); above 1 the sampler needs every filter linear when it
/// is created. Any other value returns false without a change.
pub fn set_wgpu_sampler_descriptor_max_anisotropy(
    descriptor: &mut WgpuCustomSamplerDescriptor,
    max_anisotropy: u16,
) -> bool {
    if !(1..=16).contains(&max_anisotropy) {
        return false;
    }
    descriptor.max_anisotropy = max_anisotropy;
    return true;
}

/// Sets the descriptor's array layer count (2D array, cube and cube array) or depth (3D) and returns
/// true (TS `setWgpuTextureDescriptorDepthOrArrayLayers`). Zero returns false without a change.
pub fn set_wgpu_texture_descriptor_depth_or_array_layers(
    descriptor: &mut WgpuCustomTextureDescriptor,
    depth_or_array_layers: u32,
) -> bool {
    if depth_or_array_layers == 0 {
        return false;
    }
    descriptor.depth_or_array_layers = depth_or_array_layers;
    return true;
}

/// Sets the descriptor's dimension and returns true (TS `setWgpuTextureDescriptorDimension`). The
/// layer count is checked against it when a texture is created. A 1D dimension returns false without
/// a change.
pub fn set_wgpu_texture_descriptor_dimension(
    descriptor: &mut WgpuCustomTextureDescriptor,
    dimension: wgpu::TextureViewDimension,
) -> bool {
    if dimension == wgpu::TextureViewDimension::D1 {
        return false;
    }
    descriptor.dimension = dimension;
    return true;
}

/// Sets the descriptor's texel format, `None` for the render state's own, and returns true (TS
/// `setWgpuTextureDescriptorFormat`). `explain_wgpu_texture` says whether a texture in it can be
/// created: a depth or stencil format only attaches to a caller-owned target, and a block-compressed
/// one needs its family on the device.
pub fn set_wgpu_texture_descriptor_format(
    descriptor: &mut WgpuCustomTextureDescriptor,
    format: Option<wgpu::TextureFormat>,
) -> bool {
    descriptor.format = format;
    return true;
}

/// Sets the descriptor's mip level count and returns true (TS
/// `setWgpuTextureDescriptorMipLevelCount`); 0 requests the full chain. A count longer than the full
/// chain is refused when a texture is created.
pub fn set_wgpu_texture_descriptor_mip_level_count(
    descriptor: &mut WgpuCustomTextureDescriptor,
    mip_level_count: u32,
) -> bool {
    descriptor.mip_level_count = mip_level_count;
    return true;
}

// Runs one device call under a validation error scope, containing any panic; `None` on either.
pub(crate) fn validate_wgpu_device_call<T>(
    device: &wgpu::Device,
    call: impl FnOnce() -> T,
) -> Option<T> {
    return std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let validation = device.push_error_scope(wgpu::ErrorFilter::Validation);
        let value = call();
        return futures::executor::block_on(validation.pop())
            .is_none()
            .then_some(value);
    }))
    .ok()
    .flatten();
}

/// Copies `bytes` into `buffer` at `offset` through the state's queue and returns true (TS
/// `writeWgpuBuffer`). The write is ordered before the state's next submission, so every draw a
/// pass submits sees the last write made before its end. `offset` and the byte length are
/// multiples of 4 and stay inside the buffer. An empty, unaligned or out-of-range write, a device
/// validation error or a contained panic returns false and writes nothing.
pub fn write_wgpu_buffer(
    state: &WgpuRenderState,
    buffer: &wgpu::Buffer,
    offset: u64,
    bytes: &Uint8Array,
) -> bool {
    let length = bytes.len() as u64;
    let fits = offset
        .checked_add(length)
        .is_some_and(|end| end <= buffer.size());
    if length == 0 || offset % 4 != 0 || length % 4 != 0 || !fits {
        return false;
    }
    let native = get_wgpu_render_state_native_device(state);
    return validate_wgpu_device_call(&native.device, || {
        native.queue.write_buffer(buffer, offset, bytes);
    })
    .is_some();
}

/// Copies texel rows from `bytes` into one region of one mip level of `texture` through the state's
/// queue and returns true (TS `writeWgpuTexture`). The region starts at `x`, `y` and layer or depth
/// slice `z` and spans `width` by `height` texels over `depth_or_layers` slices; `bytes_per_row` and
/// `rows_per_image` give the source layout, and `bytes` must reach the last texel. A
/// block-compressed format is written in whole blocks: the region starts on a block boundary and
/// covers whole blocks unless it reaches the level's edge, and rows count rows of blocks. The upload is
/// ordered before the state's next submission. An empty or out-of-bounds region, a missing mip level,
/// a short layout or byte length, a texture from another device, a device validation error or a
/// contained panic returns false and writes nothing.
pub fn write_wgpu_texture(
    state: &WgpuRenderState,
    texture: &wgpu::Texture,
    mip_level: u32,
    x: u32,
    y: u32,
    z: u32,
    width: u32,
    height: u32,
    depth_or_layers: u32,
    bytes: &Uint8Array,
    bytes_per_row: u32,
    rows_per_image: u32,
) -> bool {
    if mip_level >= texture.mip_level_count() || width == 0 || height == 0 || depth_or_layers == 0 {
        return false;
    }
    let format = texture.format();
    let Some(block_size) = format.block_copy_size(None) else {
        return false;
    };
    if !is_wgpu_texture_region_inside(
        texture,
        mip_level,
        [x, y, z],
        [width, height, depth_or_layers],
    ) {
        return false;
    }
    // Compressed data is laid out in blocks: the region starts on a block and covers whole blocks,
    // except where it reaches the level's edge; rows and images count rows of blocks.
    let Some([physical_width, physical_height]) =
        get_wgpu_texture_physical_region(texture, mip_level, [x, y], [width, height])
    else {
        return false;
    };
    let (block_width, block_height) = format.block_dimensions();
    let block_rows = height.div_ceil(block_height);
    let row_length = u64::from(width.div_ceil(block_width)) * u64::from(block_size);
    if u64::from(bytes_per_row) < row_length || rows_per_image < block_rows {
        return false;
    }
    let required = u64::from(bytes_per_row)
        * (u64::from(rows_per_image) * u64::from(depth_or_layers - 1) + u64::from(block_rows - 1))
        + row_length;
    if (bytes.len() as u64) < required {
        return false;
    }
    let native = get_wgpu_render_state_native_device(state);
    return validate_wgpu_device_call(&native.device, || {
        native.queue.write_texture(
            wgpu::TexelCopyTextureInfo {
                texture,
                mip_level,
                origin: wgpu::Origin3d { x, y, z },
                aspect: wgpu::TextureAspect::All,
            },
            bytes,
            wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(bytes_per_row),
                rows_per_image: Some(rows_per_image),
            },
            wgpu::Extent3d {
                width: physical_width,
                height: physical_height,
                depth_or_array_layers: depth_or_layers,
            },
        );
    })
    .is_some();
}

// The stencil test a descriptor's first stencil setter starts from: always passing, keeping every
// value, both masks 0xff.
const CALLER_STENCIL_START: wgpu::StencilState = wgpu::StencilState {
    front: wgpu::StencilFaceState::IGNORE,
    back: wgpu::StencilFaceState::IGNORE,
    read_mask: 0xff,
    write_mask: 0xff,
};
