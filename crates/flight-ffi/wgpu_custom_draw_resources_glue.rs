
// Render-only WGPU resources a C caller binds inside a custom draw: buffers, shader modules,
// samplers, texture views, bind group layouts and bind groups, pipeline layouts and render
// pipelines, plus the pass commands that use them. Every resource is a registry token bound to the
// creating state's device; commands clone the wgpu objects they use, so freeing a token never
// invalidates recorded work. Commands are validated on the CPU as they are recorded, so nothing
// invalid reaches Flight's shared pass encoder.

/// A caller-owned WGPU buffer. Never allocated: a pointer of this type is a registry token.
pub struct FfiWgpuBuffer {
    _token_only: [u8; 0],
}

/// A caller-owned compiled WGSL module. Never allocated: a pointer of this type is a registry token.
pub struct FfiWgpuShaderModule {
    _token_only: [u8; 0],
}

/// A caller-owned sampler. Never allocated: a pointer of this type is a registry token.
pub struct FfiWgpuSampler {
    _token_only: [u8; 0],
}

/// A caller-owned view of a native texture. Never allocated: a pointer of this type is a registry
/// token.
pub struct FfiWgpuTextureView {
    _token_only: [u8; 0],
}

/// A caller-owned bind group layout. Never allocated: a pointer of this type is a registry token.
pub struct FfiWgpuBindGroupLayout {
    _token_only: [u8; 0],
}

/// A caller-owned bind group. Never allocated: a pointer of this type is a registry token.
pub struct FfiWgpuBindGroup {
    _token_only: [u8; 0],
}

/// A caller-owned render pipeline built for one custom draw target shape. Never allocated: a
/// pointer of this type is a registry token.
pub struct FfiWgpuRenderPipeline {
    _token_only: [u8; 0],
}

/// The caller-owned entries of one bind group layout, in the order they are appended. Never
/// allocated: a pointer of this type is a registry token.
pub struct FfiWgpuBindGroupLayoutDescriptor {
    _token_only: [u8; 0],
}

/// The caller-owned resources of one bind group for one layout, in the order they are appended.
/// Never allocated: a pointer of this type is a registry token.
pub struct FfiWgpuBindGroupDescriptor {
    _token_only: [u8; 0],
}

/// The caller-owned description of one render pipeline: shader entry points, vertex buffer
/// layouts, bind group layouts and fixed-function state. Attachment formats, sample count and the
/// clip's stencil test come from the custom draw the pipeline is created on. Never allocated: a
/// pointer of this type is a registry token.
pub struct FfiWgpuRenderPipelineDescriptor {
    _token_only: [u8; 0],
}

#[derive(Clone)]
struct FfiWgpuBindGroupDescriptorValue {
    layout: usize,
    entries: Vec<(u32, FfiWgpuBindGroupResource)>,
}

#[derive(Clone)]
struct FfiWgpuRenderPipelineDescriptorValue {
    module: usize,
    vertex_entry: String,
    fragment_entry: String,
    bind_group_layouts: Vec<usize>,
    vertex_buffers: Vec<FfiWgpuVertexBufferLayout>,
    topology: wgpu::PrimitiveTopology,
    cull_mode: Option<wgpu::Face>,
    front_face: wgpu::FrontFace,
    depth_write: bool,
    depth_compare: wgpu::CompareFunction,
    blend: Option<wgpu::BlendState>,
}

#[derive(Clone, Copy)]
enum FfiWgpuBindGroupLayoutEntryKind {
    Buffer { storage: bool, dynamic: bool },
    Texture(wgpu::TextureViewDimension),
    Sampler { filtering: bool },
}

#[derive(Clone, Copy)]
struct FfiWgpuBindGroupLayoutEntry {
    binding: u32,
    visibility: wgpu::ShaderStages,
    kind: FfiWgpuBindGroupLayoutEntryKind,
}

#[derive(Clone)]
enum FfiWgpuBindGroupResource {
    Buffer(usize, u64, u64),
    TextureView(usize),
    Sampler(usize),
}

#[derive(Clone)]
struct FfiWgpuVertexBufferLayout {
    stride: u64,
    step_mode: wgpu::VertexStepMode,
    attributes: Vec<wgpu::VertexAttribute>,
}

// A dynamic buffer binding's bounds: dynamic offsets are checked against them when the group is
// set, in binding order as WebGPU orders them.
#[derive(Clone, Copy)]
struct FfiWgpuDynamicBinding {
    buffer_size: u64,
    offset: u64,
    size: u64,
    alignment: u64,
}

// What a draw needs from the pipeline it runs: the bind group layouts it was built with and, per
// vertex buffer slot, the stride, step mode and the end of its last attribute.
#[derive(Clone)]
struct FfiWgpuPipelineShape {
    color_format: wgpu::TextureFormat,
    depth_stencil_format: wgpu::TextureFormat,
    sample_count: u32,
    clipped: bool,
    bind_group_layouts: Vec<usize>,
    vertex_buffers: Vec<(u64, wgpu::VertexStepMode, u64)>,
}

#[derive(Clone)]
enum FfiWgpuResource {
    Buffer(wgpu::Buffer),
    ShaderModule(wgpu::ShaderModule),
    Sampler(wgpu::Sampler, bool),
    TextureView(wgpu::TextureView, wgpu::TextureViewDimension, bool),
    BindGroupLayout(wgpu::BindGroupLayout, Vec<FfiWgpuBindGroupLayoutEntry>),
    BindGroup(wgpu::BindGroup, usize, Vec<FfiWgpuDynamicBinding>),
    RenderPipeline(wgpu::RenderPipeline, std::sync::Arc<FfiWgpuPipelineShape>),
}

// A descriptor is built in place through its token and read by copy when a resource is created.
enum FfiWgpuDescriptor {
    BindGroupLayout(Vec<FfiWgpuBindGroupLayoutEntry>),
    BindGroup(FfiWgpuBindGroupDescriptorValue),
    RenderPipeline(FfiWgpuRenderPipelineDescriptorValue),
}

#[derive(Clone)]
struct FfiWgpuResourceEntry {
    device: std::sync::Arc<dyn std::any::Any + Send + Sync>,
    resource: FfiWgpuResource,
}

// Every live resource and descriptor token. A critical section only inserts, removes, reads or
// appends plain values; wgpu objects are created and validated outside it.
type FfiWgpuCustomResourceRegistry = std::collections::BTreeMap<usize, FfiWgpuResourceEntry>;
type FfiWgpuCustomDescriptorRegistry = std::collections::BTreeMap<usize, FfiWgpuDescriptor>;

static FFI_WGPU_CUSTOM_RESOURCES: std::sync::Mutex<FfiWgpuCustomResourceRegistry> = std::sync::Mutex::new(std::collections::BTreeMap::new());

static FFI_WGPU_CUSTOM_DESCRIPTORS: std::sync::Mutex<FfiWgpuCustomDescriptorRegistry> = std::sync::Mutex::new(std::collections::BTreeMap::new());

fn ffi_wgpu_custom_resources() -> std::sync::MutexGuard<'static, FfiWgpuCustomResourceRegistry> {
    return FFI_WGPU_CUSTOM_RESOURCES.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
}

fn ffi_wgpu_custom_descriptors() -> std::sync::MutexGuard<'static, FfiWgpuCustomDescriptorRegistry> {
    return FFI_WGPU_CUSTOM_DESCRIPTORS.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
}

#[doc = "flight-ffi contract|Appends a buffer binding to a bind group layout descriptor and returns true. visibility is a bit set: 1 vertex, 2 fragment. storage false binds a uniform buffer, true a read-only storage buffer; dynamic takes its offset when the group is set. NULL descriptor, an empty visibility or unknown bits return false."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_append_wgpu_bind_group_layout_buffer(descriptor: *mut FfiWgpuBindGroupLayoutDescriptor, binding: u32, visibility: u32, storage: bool, dynamic: bool) -> bool {
    return unsafe { ffi_append_wgpu_bind_group_layout_entry(descriptor, binding, visibility, FfiWgpuBindGroupLayoutEntryKind::Buffer { storage, dynamic }) };
}

#[doc = "flight-ffi contract|Appends a filtering or non-filtering sampler binding to a bind group layout descriptor and returns true. visibility is a bit set: 1 vertex, 2 fragment. NULL descriptor, an empty visibility or unknown bits return false."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_append_wgpu_bind_group_layout_sampler(descriptor: *mut FfiWgpuBindGroupLayoutDescriptor, binding: u32, visibility: u32, filtering: bool) -> bool {
    return unsafe { ffi_append_wgpu_bind_group_layout_entry(descriptor, binding, visibility, FfiWgpuBindGroupLayoutEntryKind::Sampler { filtering }) };
}

#[doc = "flight-ffi contract|Appends a filterable float texture binding to a bind group layout descriptor and returns true. visibility is a bit set: 1 vertex, 2 fragment. view_dimension is 0 2D, 1 2D array, 2 cube, 3 cube array or 4 3D. NULL descriptor, an empty visibility, unknown bits or an unknown dimension return false."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_append_wgpu_bind_group_layout_texture(descriptor: *mut FfiWgpuBindGroupLayoutDescriptor, binding: u32, visibility: u32, view_dimension: i32) -> bool {
    let Some(dimension) = ffi_wgpu_view_dimension(view_dimension) else {
        return false;
    };
    return unsafe { ffi_append_wgpu_bind_group_layout_entry(descriptor, binding, visibility, FfiWgpuBindGroupLayoutEntryKind::Texture(dimension)) };
}

#[doc = "flight-ffi contract|Binds size bytes of buffer from offset at binding in a bind group descriptor and returns true; size 0 binds the rest of the buffer. The buffer is borrowed until the group is created. NULL descriptor or a non-buffer handle returns false; the binding is checked against the layout when the group is created."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_append_wgpu_bind_group_buffer(descriptor: *mut FfiWgpuBindGroupDescriptor, binding: u32, buffer: *const FfiWgpuBuffer, offset: u64, size: u64) -> bool {
    if ffi_resolve_wgpu_buffer(buffer.addr()).is_none() {
        return false;
    }
    return ffi_append_wgpu_bind_group_resource(descriptor.addr(), binding, FfiWgpuBindGroupResource::Buffer(buffer.addr(), offset, size));
}

#[doc = "flight-ffi contract|Binds sampler at binding in a bind group descriptor and returns true. NULL descriptor or a non-sampler handle returns false; the binding is checked against the layout when the group is created."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_append_wgpu_bind_group_sampler(descriptor: *mut FfiWgpuBindGroupDescriptor, binding: u32, sampler: *const FfiWgpuSampler) -> bool {
    if !matches!(ffi_resolve_wgpu_resource(sampler.addr()), Some(FfiWgpuResourceEntry { resource: FfiWgpuResource::Sampler(..), .. })) {
        return false;
    }
    return ffi_append_wgpu_bind_group_resource(descriptor.addr(), binding, FfiWgpuBindGroupResource::Sampler(sampler.addr()));
}

#[doc = "flight-ffi contract|Binds view at binding in a bind group descriptor and returns true. NULL descriptor or a non-view handle returns false; the binding is checked against the layout when the group is created."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_append_wgpu_bind_group_texture_view(descriptor: *mut FfiWgpuBindGroupDescriptor, binding: u32, view: *const FfiWgpuTextureView) -> bool {
    if !matches!(ffi_resolve_wgpu_resource(view.addr()), Some(FfiWgpuResourceEntry { resource: FfiWgpuResource::TextureView(..), .. })) {
        return false;
    }
    return ffi_append_wgpu_bind_group_resource(descriptor.addr(), binding, FfiWgpuBindGroupResource::TextureView(view.addr()));
}

#[doc = "flight-ffi contract|Appends a vertex buffer layout of stride bytes per element to a render pipeline descriptor, at the next slot, and returns true. step_mode is 0 per vertex or 1 per instance. Attributes added next belong to it. NULL descriptor or an unknown step mode returns false."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_append_wgpu_render_pipeline_vertex_buffer(descriptor: *mut FfiWgpuRenderPipelineDescriptor, stride: u64, step_mode: i32) -> bool {
    let step_mode = match step_mode {
        0 => wgpu::VertexStepMode::Vertex,
        1 => wgpu::VertexStepMode::Instance,
        _ => return false,
    };
    return ffi_edit_wgpu_render_pipeline_descriptor(descriptor.addr(), |descriptor| {
        descriptor.vertex_buffers.push(FfiWgpuVertexBufferLayout { stride, step_mode, attributes: Vec::new() });
        return true;
    });
}

#[doc = "flight-ffi contract|Appends an attribute at offset bytes and shader_location to the last vertex buffer layout of a render pipeline descriptor and returns true. format is 0 Float32, 1 Float32x2, 2 Float32x3, 3 Float32x4, 4 Unorm8x4 or 5 Uint32. NULL descriptor, no vertex buffer layout yet, an unknown format or an attribute past the stride of a strided buffer returns false."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_append_wgpu_render_pipeline_vertex_attribute(descriptor: *mut FfiWgpuRenderPipelineDescriptor, format: i32, offset: u64, shader_location: u32) -> bool {
    let format = match format {
        0 => wgpu::VertexFormat::Float32,
        1 => wgpu::VertexFormat::Float32x2,
        2 => wgpu::VertexFormat::Float32x3,
        3 => wgpu::VertexFormat::Float32x4,
        4 => wgpu::VertexFormat::Unorm8x4,
        5 => wgpu::VertexFormat::Uint32,
        _ => return false,
    };
    return ffi_edit_wgpu_render_pipeline_descriptor(descriptor.addr(), |descriptor| {
        let Some(layout) = descriptor.vertex_buffers.last_mut() else {
            return false;
        };
        if layout.stride != 0 && offset.checked_add(format.size()).is_none_or(|end| end > layout.stride) {
            return false;
        }
        layout.attributes.push(wgpu::VertexAttribute { format, offset, shader_location });
        return true;
    });
}

#[doc = "flight-ffi contract|Creates a bind group from descriptor on state's device and returns an owned registry token. Every binding of the descriptor's layout must be supplied once with a matching resource from the same device: a uniform or storage buffer created with that usage whose bound range fits the buffer, a view of the layout's dimension, a sampler of the layout's filtering. A refused state, NULL descriptor, a missing, duplicate, extra or mismatched binding, a freed or foreign resource, a device validation error or a contained panic returns NULL."]
#[doc = "flight-ffi ownership|owned-return|flight_free_wgpu_bind_group|FfiWgpuBindGroup"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_create_wgpu_bind_group(state: *const flight_sdk::WgpuRenderState, descriptor: *const FfiWgpuBindGroupDescriptor) -> *mut FfiWgpuBindGroup {
    let Some(_state_claim) = ffi_claim_wgpu_render_state(state, false) else {
        return std::ptr::null_mut();
    };
    let descriptor = match ffi_wgpu_custom_descriptors().get(&descriptor.addr()).filter(|_| ffi_is_registry_token(descriptor.addr(), FFI_WGPU_CUSTOM_RESOURCE_TOKEN_TAG)) {
        Some(FfiWgpuDescriptor::BindGroup(value)) => value.clone(),
        _ => return std::ptr::null_mut(),
    };
    let Some(state) = (unsafe { state.as_ref() }) else {
        return std::ptr::null_mut();
    };
    let device = state.device.handle.clone();
    let Some(FfiWgpuResourceEntry { device: layout_device, resource: FfiWgpuResource::BindGroupLayout(layout, layout_entries) }) = ffi_resolve_wgpu_resource(descriptor.layout) else {
        return std::ptr::null_mut();
    };
    if !std::sync::Arc::ptr_eq(&layout_device, &device) || descriptor.entries.len() != layout_entries.len() {
        return std::ptr::null_mut();
    }
    let native = flight_sdk::get_wgpu_render_state_native_device(state);
    let limits = native.device.limits();
    let mut resources = Vec::with_capacity(layout_entries.len());
    let mut dynamic = Vec::new();
    for layout_entry in &layout_entries {
        let mut supplied = descriptor.entries.iter().filter(|(binding, _)| *binding == layout_entry.binding);
        let (Some((_, supplied)), None) = (supplied.next(), supplied.next()) else {
            return std::ptr::null_mut();
        };
        let resource = match (layout_entry.kind, supplied) {
            (FfiWgpuBindGroupLayoutEntryKind::Buffer { storage, dynamic: is_dynamic }, FfiWgpuBindGroupResource::Buffer(token, offset, size)) => {
                let Some(FfiWgpuResourceEntry { device: buffer_device, resource: FfiWgpuResource::Buffer(buffer) }) = ffi_resolve_wgpu_resource(*token) else {
                    return std::ptr::null_mut();
                };
                let usage = if storage { wgpu::BufferUsages::STORAGE } else { wgpu::BufferUsages::UNIFORM };
                let size = if *size == 0 { buffer.size().saturating_sub(*offset) } else { *size };
                let alignment = u64::from(if storage { limits.min_storage_buffer_offset_alignment } else { limits.min_uniform_buffer_offset_alignment });
                if !std::sync::Arc::ptr_eq(&buffer_device, &device) || !buffer.usage().contains(usage) || size == 0 || *offset % alignment != 0 || offset.checked_add(size).is_none_or(|end| end > buffer.size()) {
                    return std::ptr::null_mut();
                }
                if is_dynamic {
                    dynamic.push((layout_entry.binding, FfiWgpuDynamicBinding { buffer_size: buffer.size(), offset: *offset, size, alignment }));
                }
                FfiWgpuBindGroupEntryValue::Buffer(buffer, *offset, size)
            }
            (FfiWgpuBindGroupLayoutEntryKind::Texture(dimension), FfiWgpuBindGroupResource::TextureView(token)) => {
                let Some(FfiWgpuResourceEntry { device: view_device, resource: FfiWgpuResource::TextureView(view, view_dimension, filterable) }) = ffi_resolve_wgpu_resource(*token) else {
                    return std::ptr::null_mut();
                };
                if !std::sync::Arc::ptr_eq(&view_device, &device) || view_dimension != dimension || !filterable {
                    return std::ptr::null_mut();
                }
                FfiWgpuBindGroupEntryValue::TextureView(view)
            }
            (FfiWgpuBindGroupLayoutEntryKind::Sampler { filtering }, FfiWgpuBindGroupResource::Sampler(token)) => {
                let Some(FfiWgpuResourceEntry { device: sampler_device, resource: FfiWgpuResource::Sampler(sampler, sampler_filtering) }) = ffi_resolve_wgpu_resource(*token) else {
                    return std::ptr::null_mut();
                };
                if !std::sync::Arc::ptr_eq(&sampler_device, &device) || (sampler_filtering && !filtering) {
                    return std::ptr::null_mut();
                }
                FfiWgpuBindGroupEntryValue::Sampler(sampler)
            }
            _ => return std::ptr::null_mut(),
        };
        resources.push((layout_entry.binding, resource));
    }
    dynamic.sort_by_key(|(binding, _)| *binding);
    let group = ffi_validate_wgpu_creation(&native.device, || {
        let entries: Vec<wgpu::BindGroupEntry<'_>> = resources
            .iter()
            .map(|(binding, value)| wgpu::BindGroupEntry {
                binding: *binding,
                resource: match value {
                    FfiWgpuBindGroupEntryValue::Buffer(buffer, offset, size) => wgpu::BindingResource::Buffer(wgpu::BufferBinding {
                        buffer,
                        offset: *offset,
                        size: std::num::NonZeroU64::new(*size),
                    }),
                    FfiWgpuBindGroupEntryValue::TextureView(view) => wgpu::BindingResource::TextureView(view),
                    FfiWgpuBindGroupEntryValue::Sampler(sampler) => wgpu::BindingResource::Sampler(sampler),
                },
            })
            .collect();
        return native.device.create_bind_group(&wgpu::BindGroupDescriptor { label: None, layout: &layout, entries: &entries });
    });
    let Some(group) = group else {
        return std::ptr::null_mut();
    };
    let dynamic = dynamic.into_iter().map(|(_, binding)| binding).collect();
    return ffi_insert_wgpu_resource(device, FfiWgpuResource::BindGroup(group, descriptor.layout, dynamic)).cast();
}

#[doc = "flight-ffi contract|Creates an owned, empty bind group descriptor for layout and returns it; release it with flight_free_wgpu_bind_group_descriptor. layout is borrowed until the group is created. A NULL, freed or non-layout handle returns NULL."]
#[doc = "flight-ffi ownership|owned-return|flight_free_wgpu_bind_group_descriptor|FfiWgpuBindGroupDescriptor"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_create_wgpu_bind_group_descriptor(layout: *const FfiWgpuBindGroupLayout) -> *mut FfiWgpuBindGroupDescriptor {
    if !matches!(ffi_resolve_wgpu_resource(layout.addr()), Some(FfiWgpuResourceEntry { resource: FfiWgpuResource::BindGroupLayout(..), .. })) {
        return std::ptr::null_mut();
    }
    return ffi_insert_wgpu_descriptor(FfiWgpuDescriptor::BindGroup(FfiWgpuBindGroupDescriptorValue { layout: layout.addr(), entries: Vec::new() })).cast();
}

#[doc = "flight-ffi contract|Creates a bind group layout from descriptor on state's device and returns an owned registry token. Bindings must be unique. A refused state, NULL descriptor, a duplicate binding, a device validation error or a contained panic returns NULL."]
#[doc = "flight-ffi ownership|owned-return|flight_free_wgpu_bind_group_layout|FfiWgpuBindGroupLayout"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_create_wgpu_bind_group_layout(state: *const flight_sdk::WgpuRenderState, descriptor: *const FfiWgpuBindGroupLayoutDescriptor) -> *mut FfiWgpuBindGroupLayout {
    let Some(_state_claim) = ffi_claim_wgpu_render_state(state, false) else {
        return std::ptr::null_mut();
    };
    let layout_entries = match ffi_wgpu_custom_descriptors().get(&descriptor.addr()).filter(|_| ffi_is_registry_token(descriptor.addr(), FFI_WGPU_CUSTOM_RESOURCE_TOKEN_TAG)) {
        Some(FfiWgpuDescriptor::BindGroupLayout(entries)) => entries.clone(),
        _ => return std::ptr::null_mut(),
    };
    let Some(state) = (unsafe { state.as_ref() }) else {
        return std::ptr::null_mut();
    };
    let mut bindings: Vec<u32> = layout_entries.iter().map(|entry| entry.binding).collect();
    bindings.sort_unstable();
    bindings.dedup();
    if bindings.len() != layout_entries.len() {
        return std::ptr::null_mut();
    }
    let native = flight_sdk::get_wgpu_render_state_native_device(state);
    let entries: Vec<wgpu::BindGroupLayoutEntry> = layout_entries
        .iter()
        .map(|entry| wgpu::BindGroupLayoutEntry {
            binding: entry.binding,
            visibility: entry.visibility,
            ty: match entry.kind {
                FfiWgpuBindGroupLayoutEntryKind::Buffer { storage, dynamic } => wgpu::BindingType::Buffer {
                    ty: if storage { wgpu::BufferBindingType::Storage { read_only: true } } else { wgpu::BufferBindingType::Uniform },
                    has_dynamic_offset: dynamic,
                    min_binding_size: None,
                },
                FfiWgpuBindGroupLayoutEntryKind::Texture(view_dimension) => wgpu::BindingType::Texture {
                    sample_type: wgpu::TextureSampleType::Float { filterable: true },
                    view_dimension,
                    multisampled: false,
                },
                FfiWgpuBindGroupLayoutEntryKind::Sampler { filtering } => wgpu::BindingType::Sampler(if filtering {
                    wgpu::SamplerBindingType::Filtering
                } else {
                    wgpu::SamplerBindingType::NonFiltering
                }),
            },
            count: None,
        })
        .collect();
    let Some(layout) = ffi_validate_wgpu_creation(&native.device, || native.device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor { label: None, entries: &entries })) else {
        return std::ptr::null_mut();
    };
    return ffi_insert_wgpu_resource(state.device.handle.clone(), FfiWgpuResource::BindGroupLayout(layout, layout_entries)).cast();
}

#[doc = "flight-ffi contract|Creates an owned, empty bind group layout descriptor; release it with flight_free_wgpu_bind_group_layout_descriptor."]
#[doc = "flight-ffi ownership|owned-return|flight_free_wgpu_bind_group_layout_descriptor|FfiWgpuBindGroupLayoutDescriptor"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_create_wgpu_bind_group_layout_descriptor() -> *mut FfiWgpuBindGroupLayoutDescriptor {
    return ffi_insert_wgpu_descriptor(FfiWgpuDescriptor::BindGroupLayout(Vec::new())).cast();
}

#[doc = "flight-ffi contract|Creates a zero-initialized buffer of size bytes on state's device and returns an owned registry token. usage is a bit set: 1 vertex, 2 index, 4 uniform, 8 read-only storage; every buffer also accepts flight_write_wgpu_buffer. size is a positive multiple of 4 within the device's limit. A refused state, an empty or unknown usage, an invalid size, a device validation error or a contained panic returns NULL."]
#[doc = "flight-ffi ownership|owned-return|flight_free_wgpu_buffer|FfiWgpuBuffer"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_create_wgpu_buffer(state: *const flight_sdk::WgpuRenderState, size: u64, usage: u32) -> *mut FfiWgpuBuffer {
    let Some(_state_claim) = ffi_claim_wgpu_render_state(state, false) else {
        return std::ptr::null_mut();
    };
    let Some(state) = (unsafe { state.as_ref() }) else {
        return std::ptr::null_mut();
    };
    if usage == 0 || usage & !0xf != 0 || size == 0 || size % 4 != 0 {
        return std::ptr::null_mut();
    }
    let mut buffer_usage = wgpu::BufferUsages::COPY_DST;
    for (bit, flag) in [(1, wgpu::BufferUsages::VERTEX), (2, wgpu::BufferUsages::INDEX), (4, wgpu::BufferUsages::UNIFORM), (8, wgpu::BufferUsages::STORAGE)] {
        if usage & bit != 0 {
            buffer_usage |= flag;
        }
    }
    let native = flight_sdk::get_wgpu_render_state_native_device(state);
    if size > native.device.limits().max_buffer_size {
        return std::ptr::null_mut();
    }
    let Some(buffer) = ffi_validate_wgpu_creation(&native.device, || native.device.create_buffer(&wgpu::BufferDescriptor { label: None, size, usage: buffer_usage, mapped_at_creation: false })) else {
        return std::ptr::null_mut();
    };
    return ffi_insert_wgpu_resource(state.device.handle.clone(), FfiWgpuResource::Buffer(buffer)).cast();
}

#[doc = "flight-ffi contract|Creates a render pipeline from descriptor for draw's target and returns an owned registry token. The pipeline matches draw's color and depth-stencil formats and sample count, and tests the stencil against the clip draw sits inside when it is clipped; it can be set on any custom draw whose target and clip state match. The module, layouts and draw must share one device; entry points must exist. draw may be a callback token on its thread or an open explicit token. NULL, forged, expired, wrong-thread or ended draw, NULL descriptor, a freed or foreign module or layout, invalid entry points or vertex layout, a device validation error or a contained panic returns NULL."]
#[doc = "flight-ffi ownership|owned-return|flight_free_wgpu_render_pipeline|FfiWgpuRenderPipeline"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_create_wgpu_custom_draw_render_pipeline(draw: *mut WgpuCustomDrawToken, descriptor: *const FfiWgpuRenderPipelineDescriptor) -> *mut FfiWgpuRenderPipeline {
    let descriptor = match ffi_wgpu_custom_descriptors().get(&descriptor.addr()).filter(|_| ffi_is_registry_token(descriptor.addr(), FFI_WGPU_CUSTOM_RESOURCE_TOKEN_TAG)) {
        Some(FfiWgpuDescriptor::RenderPipeline(value)) => value.clone(),
        _ => return std::ptr::null_mut(),
    };
    let Some((device, handle, target)) = ffi_get_wgpu_custom_draw_recorder(draw.addr()) else {
        return std::ptr::null_mut();
    };
    let Some(FfiWgpuResourceEntry { device: module_device, resource: FfiWgpuResource::ShaderModule(module) }) = ffi_resolve_wgpu_resource(descriptor.module) else {
        return std::ptr::null_mut();
    };
    if !std::sync::Arc::ptr_eq(&module_device, &handle) {
        return std::ptr::null_mut();
    }
    let mut layouts = Vec::with_capacity(descriptor.bind_group_layouts.len());
    for token in &descriptor.bind_group_layouts {
        let Some(FfiWgpuResourceEntry { device: layout_device, resource: FfiWgpuResource::BindGroupLayout(layout, _) }) = ffi_resolve_wgpu_resource(*token) else {
            return std::ptr::null_mut();
        };
        if !std::sync::Arc::ptr_eq(&layout_device, &handle) {
            return std::ptr::null_mut();
        }
        layouts.push(layout);
    }
    let clipped = target.stencil_reference != 0;
    let stencil = wgpu::StencilFaceState {
        compare: if clipped { wgpu::CompareFunction::Equal } else { wgpu::CompareFunction::Always },
        ..wgpu::StencilFaceState::IGNORE
    };
    let pipeline = ffi_validate_wgpu_creation(&device, || {
        let layout_refs: Vec<Option<&wgpu::BindGroupLayout>> = layouts.iter().map(Some).collect();
        let layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: None,
            bind_group_layouts: &layout_refs,
            immediate_size: 0,
        });
        let buffers: Vec<Option<wgpu::VertexBufferLayout<'_>>> = descriptor
            .vertex_buffers
            .iter()
            .map(|buffer| {
                Some(wgpu::VertexBufferLayout {
                    array_stride: buffer.stride,
                    step_mode: buffer.step_mode,
                    attributes: &buffer.attributes,
                })
            })
            .collect();
        return device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: None,
            layout: Some(&layout),
            vertex: wgpu::VertexState {
                module: &module,
                entry_point: Some(&descriptor.vertex_entry),
                compilation_options: wgpu::PipelineCompilationOptions::default(),
                buffers: &buffers,
            },
            fragment: Some(wgpu::FragmentState {
                module: &module,
                entry_point: Some(&descriptor.fragment_entry),
                compilation_options: wgpu::PipelineCompilationOptions::default(),
                targets: &[Some(wgpu::ColorTargetState {
                    format: target.color_format,
                    blend: descriptor.blend,
                    write_mask: wgpu::ColorWrites::ALL,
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
        return std::ptr::null_mut();
    };
    let shape = FfiWgpuPipelineShape {
        color_format: target.color_format,
        depth_stencil_format: target.depth_stencil_format,
        sample_count: target.sample_count,
        clipped,
        bind_group_layouts: descriptor.bind_group_layouts.clone(),
        vertex_buffers: descriptor
            .vertex_buffers
            .iter()
            .map(|buffer| {
                let end = buffer.attributes.iter().map(|attribute| attribute.offset + attribute.format.size()).max().unwrap_or(0);
                (buffer.stride, buffer.step_mode, end)
            })
            .collect(),
    };
    return ffi_insert_wgpu_resource(handle, FfiWgpuResource::RenderPipeline(pipeline, std::sync::Arc::new(shape))).cast();
}

#[doc = "flight-ffi contract|Creates an owned render pipeline descriptor that runs vertex_entry and fragment_entry of module, with no vertex buffers or bind groups, a triangle list, no culling, counter-clockwise front faces, no depth write, an always-passing depth test and no blending. module is borrowed until the pipeline is created; the entry point names are copied. Release it with flight_free_wgpu_render_pipeline_descriptor. A NULL, freed or non-module handle or a NULL or non-UTF-8 entry name returns NULL."]
#[doc = "flight-ffi ownership|owned-return|flight_free_wgpu_render_pipeline_descriptor|FfiWgpuRenderPipelineDescriptor"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_create_wgpu_render_pipeline_descriptor(module: *const FfiWgpuShaderModule, vertex_entry: *const std::ffi::c_char, fragment_entry: *const std::ffi::c_char) -> *mut FfiWgpuRenderPipelineDescriptor {
    if !matches!(ffi_resolve_wgpu_resource(module.addr()), Some(FfiWgpuResourceEntry { resource: FfiWgpuResource::ShaderModule(_), .. })) {
        return std::ptr::null_mut();
    }
    let (Some(vertex_entry), Some(fragment_entry)) = (unsafe { ffi_c_str(vertex_entry) }, unsafe { ffi_c_str(fragment_entry) }) else {
        return std::ptr::null_mut();
    };
    return ffi_insert_wgpu_descriptor(FfiWgpuDescriptor::RenderPipeline(FfiWgpuRenderPipelineDescriptorValue {
        module: module.addr(),
        vertex_entry: vertex_entry.to_owned(),
        fragment_entry: fragment_entry.to_owned(),
        bind_group_layouts: Vec::new(),
        vertex_buffers: Vec::new(),
        topology: wgpu::PrimitiveTopology::TriangleList,
        cull_mode: None,
        front_face: wgpu::FrontFace::Ccw,
        depth_write: false,
        depth_compare: wgpu::CompareFunction::Always,
        blend: None,
    }))
    .cast();
}

#[doc = "flight-ffi contract|Creates a sampler on state's device and returns an owned registry token. filter and mipmap_filter are 0 nearest or 1 linear; address_mode, applied to every axis, is 0 clamp to edge, 1 repeat or 2 mirror repeat. A sampler with any linear filter binds only to filtering sampler bindings. A refused state, an unknown code, a device validation error or a contained panic returns NULL."]
#[doc = "flight-ffi ownership|owned-return|flight_free_wgpu_sampler|FfiWgpuSampler"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_create_wgpu_sampler(state: *const flight_sdk::WgpuRenderState, filter: i32, mipmap_filter: i32, address_mode: i32) -> *mut FfiWgpuSampler {
    let Some(_state_claim) = ffi_claim_wgpu_render_state(state, false) else {
        return std::ptr::null_mut();
    };
    let Some(state) = (unsafe { state.as_ref() }) else {
        return std::ptr::null_mut();
    };
    let filter_mode = |code: i32| match code {
        0 => Some(wgpu::FilterMode::Nearest),
        1 => Some(wgpu::FilterMode::Linear),
        _ => None,
    };
    let mipmap_filter = match mipmap_filter {
        0 => Some(wgpu::MipmapFilterMode::Nearest),
        1 => Some(wgpu::MipmapFilterMode::Linear),
        _ => None,
    };
    let address_mode = match address_mode {
        0 => Some(wgpu::AddressMode::ClampToEdge),
        1 => Some(wgpu::AddressMode::Repeat),
        2 => Some(wgpu::AddressMode::MirrorRepeat),
        _ => None,
    };
    let (Some(filter), Some(mipmap_filter), Some(address_mode)) = (filter_mode(filter), mipmap_filter, address_mode) else {
        return std::ptr::null_mut();
    };
    let native = flight_sdk::get_wgpu_render_state_native_device(state);
    let sampler = ffi_validate_wgpu_creation(&native.device, || {
        native.device.create_sampler(&wgpu::SamplerDescriptor {
            address_mode_u: address_mode,
            address_mode_v: address_mode,
            address_mode_w: address_mode,
            mag_filter: filter,
            min_filter: filter,
            mipmap_filter,
            ..wgpu::SamplerDescriptor::default()
        })
    });
    let Some(sampler) = sampler else {
        return std::ptr::null_mut();
    };
    let filtering = filter == wgpu::FilterMode::Linear || mipmap_filter == wgpu::MipmapFilterMode::Linear;
    return ffi_insert_wgpu_resource(state.device.handle.clone(), FfiWgpuResource::Sampler(sampler, filtering)).cast();
}

#[doc = "flight-ffi contract|Compiles UTF-8 WGSL on state's device and returns an owned registry token. The source is copied. A refused state, NULL or non-UTF-8 source, a WGSL error, a device validation error or a contained panic returns NULL."]
#[doc = "flight-ffi ownership|owned-return|flight_free_wgpu_shader_module|FfiWgpuShaderModule"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_create_wgpu_shader_module(state: *const flight_sdk::WgpuRenderState, wgsl: *const std::ffi::c_char) -> *mut FfiWgpuShaderModule {
    let Some(_state_claim) = ffi_claim_wgpu_render_state(state, false) else {
        return std::ptr::null_mut();
    };
    let (Some(state), Some(wgsl)) = (unsafe { state.as_ref() }, unsafe { ffi_c_str(wgsl) }) else {
        return std::ptr::null_mut();
    };
    let native = flight_sdk::get_wgpu_render_state_native_device(state);
    let module = ffi_validate_wgpu_creation(&native.device, || {
        native.device.create_shader_module(wgpu::ShaderModuleDescriptor { label: None, source: wgpu::ShaderSource::Wgsl(wgsl.into()) })
    });
    let Some(module) = module else {
        return std::ptr::null_mut();
    };
    return ffi_insert_wgpu_resource(state.device.handle.clone(), FfiWgpuResource::ShaderModule(module)).cast();
}

#[doc = "flight-ffi contract|Creates a view of texture on state's device and returns an owned registry token. dimension -1 uses the dimension the texture was created with; otherwise 0 2D, 1 2D array, 2 cube, 3 cube array or 4 3D, which must be compatible with the texture and its layer range. The view covers mip_level_count levels from base_mip_level and array_layer_count layers from base_array_layer; a count of 0 covers the rest. A refused state, a NULL, freed or foreign texture, an out-of-range level or layer, an incompatible dimension, a device validation error or a contained panic returns NULL."]
#[doc = "flight-ffi ownership|owned-return|flight_free_wgpu_texture_view|FfiWgpuTextureView"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_create_wgpu_texture_view(state: *const flight_sdk::WgpuRenderState, texture: *const FfiWgpuTextureHandle, dimension: i32, base_mip_level: u32, mip_level_count: u32, base_array_layer: u32, array_layer_count: u32) -> *mut FfiWgpuTextureView {
    let Some(_state_claim) = ffi_claim_wgpu_render_state(state, false) else {
        return std::ptr::null_mut();
    };
    let (Some(state), Some(entry)) = (unsafe { state.as_ref() }, ffi_resolve_wgpu_texture_handle(texture)) else {
        return std::ptr::null_mut();
    };
    if !ffi_is_wgpu_texture_on_state(&entry, state) {
        return std::ptr::null_mut();
    }
    let Some(dimension) = (if dimension == -1 { Some(entry.view_dimension) } else { ffi_wgpu_view_dimension(dimension) }) else {
        return std::ptr::null_mut();
    };
    let texture = &entry.texture;
    let volume = texture.dimension() == wgpu::TextureDimension::D3;
    let levels = texture.mip_level_count();
    let layers = if volume { 1 } else { texture.depth_or_array_layers() };
    let mip_level_count = if mip_level_count == 0 { levels.saturating_sub(base_mip_level) } else { mip_level_count };
    let array_layer_count = if array_layer_count == 0 { layers.saturating_sub(base_array_layer) } else { array_layer_count };
    let fits = |base: u32, count: u32, limit: u32| count > 0 && base.checked_add(count).is_some_and(|end| end <= limit);
    let shape_fits = match dimension {
        wgpu::TextureViewDimension::D2 => !volume && array_layer_count == 1,
        wgpu::TextureViewDimension::D2Array => !volume,
        wgpu::TextureViewDimension::Cube => !volume && array_layer_count == 6 && texture.width() == texture.height(),
        wgpu::TextureViewDimension::CubeArray => !volume && array_layer_count % 6 == 0 && texture.width() == texture.height(),
        wgpu::TextureViewDimension::D3 => volume,
        wgpu::TextureViewDimension::D1 => false,
    };
    if !fits(base_mip_level, mip_level_count, levels) || !fits(base_array_layer, array_layer_count, layers) || !shape_fits {
        return std::ptr::null_mut();
    }
    let filterable = texture.format() != wgpu::TextureFormat::Rgba32Float;
    let native = flight_sdk::get_wgpu_render_state_native_device(state);
    let view = ffi_validate_wgpu_creation(&native.device, || {
        texture.create_view(&wgpu::TextureViewDescriptor {
            dimension: Some(dimension),
            base_mip_level,
            mip_level_count: Some(mip_level_count),
            base_array_layer,
            array_layer_count: Some(array_layer_count),
            ..wgpu::TextureViewDescriptor::default()
        })
    });
    let Some(view) = view else {
        return std::ptr::null_mut();
    };
    return ffi_insert_wgpu_resource(state.device.handle.clone(), FfiWgpuResource::TextureView(view, dimension, filterable)).cast();
}

#[doc = "flight-ffi contract|Records a non-indexed draw of vertex_count vertices from first_vertex and instance_count instances from first_instance into a custom draw token and returns true. A pipeline must be set, a bind group of the matching layout set at every index the pipeline's layout uses, and a vertex buffer bound at every slot it reads, large enough for the vertices or instances it steps through. A NULL, forged, expired, wrong-thread or ended token, or a draw those checks refuse, returns false and records nothing."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_draw_wgpu_custom(draw: *mut WgpuCustomDrawToken, vertex_count: u32, instance_count: u32, first_vertex: u32, first_instance: u32) -> bool {
    let (Some(vertices), Some(instances)) = (ffi_wgpu_draw_range(first_vertex, vertex_count), ffi_wgpu_draw_range(first_instance, instance_count)) else {
        return false;
    };
    return ffi_record_wgpu_custom_draw_command(draw.addr(), |recorder| {
        if !recorder.can_draw(Some(vertices.end), instances.end) {
            return None;
        }
        return Some(FfiWgpuCustomDrawCommand::Draw(vertices, instances));
    });
}

#[doc = "flight-ffi contract|Records an indexed draw of index_count indices from first_index, offset by base_vertex, and instance_count instances from first_instance into a custom draw token and returns true. Besides the pipeline, bind group and vertex buffer checks of flight_draw_wgpu_custom, an index buffer must be bound that holds every index read. A NULL, forged, expired, wrong-thread or ended token, or a draw those checks refuse, returns false and records nothing."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_draw_wgpu_custom_indexed(draw: *mut WgpuCustomDrawToken, index_count: u32, instance_count: u32, first_index: u32, base_vertex: i32, first_instance: u32) -> bool {
    let (Some(indices), Some(instances)) = (ffi_wgpu_draw_range(first_index, index_count), ffi_wgpu_draw_range(first_instance, instance_count)) else {
        return false;
    };
    return ffi_record_wgpu_custom_draw_command(draw.addr(), |recorder| {
        let (format, available) = recorder.index_buffer?;
        let index_size = if format == wgpu::IndexFormat::Uint16 { 2 } else { 4 };
        if u64::from(indices.end) > available / index_size || !recorder.can_draw(None, instances.end) {
            return None;
        }
        return Some(FfiWgpuCustomDrawCommand::DrawIndexed(indices, base_vertex, instances));
    });
}

#[doc = "flight-ffi contract|Releases a bind group token; recorded commands keep their own reference. NULL, forged, freed and other-kind handles are ignored."]
#[doc = "flight-ffi nullable|group"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_free_wgpu_bind_group(group: *mut FfiWgpuBindGroup) {
    ffi_free_wgpu_resource(group.addr(), |resource| matches!(resource, FfiWgpuResource::BindGroup(..)));
}

#[doc = "flight-ffi contract|Releases a bind group descriptor. NULL is a no-op."]
#[doc = "flight-ffi nullable|descriptor"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_free_wgpu_bind_group_descriptor(descriptor: *mut FfiWgpuBindGroupDescriptor) {
    let token = descriptor.addr();
    if !ffi_is_registry_token(token, FFI_WGPU_CUSTOM_RESOURCE_TOKEN_TAG) {
        return;
    }
    let mut descriptors = ffi_wgpu_custom_descriptors();
    if matches!(descriptors.get(&token), Some(FfiWgpuDescriptor::BindGroup(_))) {
        descriptors.remove(&token);
    }
}

#[doc = "flight-ffi contract|Releases a bind group layout token; groups and pipelines built from it keep their own reference. NULL, forged, freed and other-kind handles are ignored."]
#[doc = "flight-ffi nullable|layout"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_free_wgpu_bind_group_layout(layout: *mut FfiWgpuBindGroupLayout) {
    ffi_free_wgpu_resource(layout.addr(), |resource| matches!(resource, FfiWgpuResource::BindGroupLayout(..)));
}

#[doc = "flight-ffi contract|Releases a bind group layout descriptor. NULL is a no-op."]
#[doc = "flight-ffi nullable|descriptor"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_free_wgpu_bind_group_layout_descriptor(descriptor: *mut FfiWgpuBindGroupLayoutDescriptor) {
    let token = descriptor.addr();
    if !ffi_is_registry_token(token, FFI_WGPU_CUSTOM_RESOURCE_TOKEN_TAG) {
        return;
    }
    let mut descriptors = ffi_wgpu_custom_descriptors();
    if matches!(descriptors.get(&token), Some(FfiWgpuDescriptor::BindGroupLayout(_))) {
        descriptors.remove(&token);
    }
}

#[doc = "flight-ffi contract|Releases a buffer token; bind groups and recorded commands keep their own reference. NULL, forged, freed and other-kind handles are ignored."]
#[doc = "flight-ffi nullable|buffer"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_free_wgpu_buffer(buffer: *mut FfiWgpuBuffer) {
    ffi_free_wgpu_resource(buffer.addr(), |resource| matches!(resource, FfiWgpuResource::Buffer(_)));
}

#[doc = "flight-ffi contract|Releases a render pipeline token; recorded commands keep their own reference. NULL, forged, freed and other-kind handles are ignored."]
#[doc = "flight-ffi nullable|pipeline"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_free_wgpu_render_pipeline(pipeline: *mut FfiWgpuRenderPipeline) {
    ffi_free_wgpu_resource(pipeline.addr(), |resource| matches!(resource, FfiWgpuResource::RenderPipeline(..)));
}

#[doc = "flight-ffi contract|Releases a render pipeline descriptor. NULL is a no-op."]
#[doc = "flight-ffi nullable|descriptor"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_free_wgpu_render_pipeline_descriptor(descriptor: *mut FfiWgpuRenderPipelineDescriptor) {
    let token = descriptor.addr();
    if !ffi_is_registry_token(token, FFI_WGPU_CUSTOM_RESOURCE_TOKEN_TAG) {
        return;
    }
    let mut descriptors = ffi_wgpu_custom_descriptors();
    if matches!(descriptors.get(&token), Some(FfiWgpuDescriptor::RenderPipeline(_))) {
        descriptors.remove(&token);
    }
}

#[doc = "flight-ffi contract|Releases a sampler token; bind groups keep their own reference. NULL, forged, freed and other-kind handles are ignored."]
#[doc = "flight-ffi nullable|sampler"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_free_wgpu_sampler(sampler: *mut FfiWgpuSampler) {
    ffi_free_wgpu_resource(sampler.addr(), |resource| matches!(resource, FfiWgpuResource::Sampler(..)));
}

#[doc = "flight-ffi contract|Releases a shader module token; pipelines built from it keep their own reference. NULL, forged, freed and other-kind handles are ignored."]
#[doc = "flight-ffi nullable|module"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_free_wgpu_shader_module(module: *mut FfiWgpuShaderModule) {
    ffi_free_wgpu_resource(module.addr(), |resource| matches!(resource, FfiWgpuResource::ShaderModule(_)));
}

#[doc = "flight-ffi contract|Releases a texture view token; bind groups keep their own reference. NULL, forged, freed and other-kind handles are ignored."]
#[doc = "flight-ffi nullable|view"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_free_wgpu_texture_view(view: *mut FfiWgpuTextureView) {
    ffi_free_wgpu_resource(view.addr(), |resource| matches!(resource, FfiWgpuResource::TextureView(..)));
}

#[doc = "flight-ffi contract|Appends a bind group layout at the next group index of a render pipeline descriptor and returns true. layout is borrowed until the pipeline is created. NULL descriptor or a NULL, freed or non-layout handle returns false."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_append_wgpu_render_pipeline_bind_group_layout(descriptor: *mut FfiWgpuRenderPipelineDescriptor, layout: *const FfiWgpuBindGroupLayout) -> bool {
    if !matches!(ffi_resolve_wgpu_resource(layout.addr()), Some(FfiWgpuResourceEntry { resource: FfiWgpuResource::BindGroupLayout(..), .. })) {
        return false;
    }
    return ffi_edit_wgpu_render_pipeline_descriptor(descriptor.addr(), |descriptor| {
        descriptor.bind_group_layouts.push(layout.addr());
        return true;
    });
}

#[doc = "flight-ffi contract|Records group at index with its dynamic offsets into a custom draw token and returns true. group must come from the draw's device; offsets holds one aligned offset per dynamic binding, in binding order, that keeps each binding inside its buffer. Its layout is matched against the pipeline at draw time. A NULL, forged, expired, wrong-thread or ended token, a NULL, freed or foreign group, a wrong offset count, an unaligned or out-of-range offset, or an index past the device's bind group limit returns false and records nothing."]
#[doc = "flight-ffi nullable|offsets"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_set_wgpu_custom_draw_bind_group(draw: *mut WgpuCustomDrawToken, index: u32, group: *const FfiWgpuBindGroup, offsets: *const u32, offset_count: usize) -> bool {
    let Some(FfiWgpuResourceEntry { device, resource: FfiWgpuResource::BindGroup(group, layout, dynamic) }) = ffi_resolve_wgpu_resource(group.addr()) else {
        return false;
    };
    if offset_count != dynamic.len() || (offset_count > 0 && offsets.is_null()) {
        return false;
    }
    let offsets = if offset_count == 0 { Vec::new() } else { unsafe { std::slice::from_raw_parts(offsets, offset_count) }.to_vec() };
    for (offset, binding) in offsets.iter().zip(&dynamic) {
        let offset = u64::from(*offset);
        if offset % binding.alignment != 0 || binding.offset.checked_add(offset).and_then(|start| start.checked_add(binding.size)).is_none_or(|end| end > binding.buffer_size) {
            return false;
        }
    }
    return ffi_record_wgpu_custom_draw_command(draw.addr(), |recorder| {
        if !std::sync::Arc::ptr_eq(&device, &recorder.device) || index >= recorder.max_bind_groups {
            return None;
        }
        recorder.bind_groups.insert(index, layout);
        return Some(FfiWgpuCustomDrawCommand::SetBindGroup(index, group, offsets));
    });
}

#[doc = "flight-ffi contract|Records buffer from offset as the index buffer of a custom draw token and returns true. format is 0 Uint16 or 1 Uint32. buffer must come from the draw's device with index usage, and offset must be aligned to the index size and inside the buffer. A NULL, forged, expired, wrong-thread or ended token, a NULL, freed, foreign or non-index buffer, an unknown format or a bad offset returns false and records nothing."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_set_wgpu_custom_draw_index_buffer(draw: *mut WgpuCustomDrawToken, buffer: *const FfiWgpuBuffer, format: i32, offset: u64) -> bool {
    let (format, index_size) = match format {
        0 => (wgpu::IndexFormat::Uint16, 2),
        1 => (wgpu::IndexFormat::Uint32, 4),
        _ => return false,
    };
    let Some((device, buffer)) = ffi_resolve_wgpu_buffer(buffer.addr()) else {
        return false;
    };
    if !buffer.usage().contains(wgpu::BufferUsages::INDEX) || offset % index_size != 0 || offset >= buffer.size() {
        return false;
    }
    let available = buffer.size() - offset;
    return ffi_record_wgpu_custom_draw_command(draw.addr(), |recorder| {
        if !std::sync::Arc::ptr_eq(&device, &recorder.device) {
            return None;
        }
        recorder.index_buffer = Some((format, available));
        return Some(FfiWgpuCustomDrawCommand::SetIndexBuffer(buffer, format, offset));
    });
}

#[doc = "flight-ffi contract|Records pipeline as the pipeline of a custom draw token and returns true. pipeline must come from the draw's device and have been created for a target with the draw's formats, sample count and clip state. A NULL, forged, expired, wrong-thread or ended token or a NULL, freed, foreign or mismatched pipeline returns false and records nothing."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_set_wgpu_custom_draw_pipeline(draw: *mut WgpuCustomDrawToken, pipeline: *const FfiWgpuRenderPipeline) -> bool {
    let Some(FfiWgpuResourceEntry { device, resource: FfiWgpuResource::RenderPipeline(pipeline, shape) }) = ffi_resolve_wgpu_resource(pipeline.addr()) else {
        return false;
    };
    return ffi_record_wgpu_custom_draw_command(draw.addr(), |recorder| {
        let target = recorder.target;
        let matches = shape.color_format == target.color_format
            && shape.depth_stencil_format == target.depth_stencil_format
            && shape.sample_count == target.sample_count
            && shape.clipped == (target.stencil_reference != 0);
        if !std::sync::Arc::ptr_eq(&device, &recorder.device) || !matches {
            return None;
        }
        recorder.pipeline = Some(shape);
        return Some(FfiWgpuCustomDrawCommand::SetPipeline(pipeline));
    });
}

#[doc = "flight-ffi contract|Records a scissor rectangle in physical pixels for later draws of a custom draw token and returns true. It must lie inside the draw's target extent and replaces the scissor of the clip the draw sits inside; the clip's stencil test still applies. Flight restores its own scissor when the draw ends. A NULL, forged, expired, wrong-thread or ended token or a rectangle outside the extent returns false and records nothing."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_set_wgpu_custom_draw_scissor_rect(draw: *mut WgpuCustomDrawToken, x: u32, y: u32, width: u32, height: u32) -> bool {
    return ffi_record_wgpu_custom_draw_command(draw.addr(), |recorder| {
        let target = recorder.target;
        let fits = |origin: u32, extent: u32, limit: u32| origin.checked_add(extent).is_some_and(|end| end <= limit);
        if !fits(x, width, target.width) || !fits(y, height, target.height) {
            return None;
        }
        return Some(FfiWgpuCustomDrawCommand::SetScissorRect([x, y, width, height]));
    });
}

#[doc = "flight-ffi contract|Records buffer from offset at vertex buffer slot into a custom draw token and returns true. buffer must come from the draw's device with vertex usage, offset must be a multiple of 4 inside the buffer, and slot must be under the device's vertex buffer limit. A NULL, forged, expired, wrong-thread or ended token or a NULL, freed, foreign or non-vertex buffer, a bad offset or slot returns false and records nothing."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_set_wgpu_custom_draw_vertex_buffer(draw: *mut WgpuCustomDrawToken, slot: u32, buffer: *const FfiWgpuBuffer, offset: u64) -> bool {
    let Some((device, buffer)) = ffi_resolve_wgpu_buffer(buffer.addr()) else {
        return false;
    };
    if !buffer.usage().contains(wgpu::BufferUsages::VERTEX) || offset % 4 != 0 || offset >= buffer.size() {
        return false;
    }
    let available = buffer.size() - offset;
    return ffi_record_wgpu_custom_draw_command(draw.addr(), |recorder| {
        if !std::sync::Arc::ptr_eq(&device, &recorder.device) || slot >= recorder.max_vertex_buffers {
            return None;
        }
        recorder.vertex_buffers.insert(slot, available);
        return Some(FfiWgpuCustomDrawCommand::SetVertexBuffer(slot, buffer, offset));
    });
}

#[doc = "flight-ffi contract|Records a viewport in physical pixels with a depth range for later draws of a custom draw token and returns true. The rectangle must have a positive size inside the draw's target extent, and 0 <= min_depth <= max_depth <= 1. Flight restores its own viewport when the draw ends. A NULL, forged, expired, wrong-thread or ended token or an out-of-range viewport returns false and records nothing."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_set_wgpu_custom_draw_viewport(draw: *mut WgpuCustomDrawToken, x: f32, y: f32, width: f32, height: f32, min_depth: f32, max_depth: f32) -> bool {
    return ffi_record_wgpu_custom_draw_command(draw.addr(), |recorder| {
        let target = recorder.target;
        let valid = x >= 0.0
            && y >= 0.0
            && width > 0.0
            && height > 0.0
            && x + width <= target.width as f32
            && y + height <= target.height as f32
            && (0.0..=1.0).contains(&min_depth)
            && (min_depth..=1.0).contains(&max_depth);
        if !valid {
            return None;
        }
        return Some(FfiWgpuCustomDrawCommand::SetViewport([x, y, width, height, min_depth, max_depth]));
    });
}

#[doc = "flight-ffi contract|Sets a render pipeline descriptor's color blending and returns true: 0 replaces, 1 blends premultiplied alpha (Flight's own convention) and 2 blends straight alpha. NULL descriptor or an unknown mode returns false."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_set_wgpu_render_pipeline_blend(descriptor: *mut FfiWgpuRenderPipelineDescriptor, mode: i32) -> bool {
    let blend = match mode {
        0 => None,
        1 => Some(wgpu::BlendState::PREMULTIPLIED_ALPHA_BLENDING),
        2 => Some(wgpu::BlendState::ALPHA_BLENDING),
        _ => return false,
    };
    return ffi_edit_wgpu_render_pipeline_descriptor(descriptor.addr(), |descriptor| {
        descriptor.blend = blend;
        return true;
    });
}

#[doc = "flight-ffi contract|Sets a render pipeline descriptor's depth test and returns true. compare is 0 always, 1 less, 2 less-equal, 3 greater, 4 greater-equal, 5 equal, 6 not-equal or 7 never; write enables depth writes. Draws share the depth of Flight's pass, so a depth test sees what earlier draws in the pass wrote. NULL descriptor or an unknown code returns false."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_set_wgpu_render_pipeline_depth(descriptor: *mut FfiWgpuRenderPipelineDescriptor, write: bool, compare: i32) -> bool {
    let depth_compare = match compare {
        0 => wgpu::CompareFunction::Always,
        1 => wgpu::CompareFunction::Less,
        2 => wgpu::CompareFunction::LessEqual,
        3 => wgpu::CompareFunction::Greater,
        4 => wgpu::CompareFunction::GreaterEqual,
        5 => wgpu::CompareFunction::Equal,
        6 => wgpu::CompareFunction::NotEqual,
        7 => wgpu::CompareFunction::Never,
        _ => return false,
    };
    return ffi_edit_wgpu_render_pipeline_descriptor(descriptor.addr(), |descriptor| {
        descriptor.depth_compare = depth_compare;
        descriptor.depth_write = write;
        return true;
    });
}

#[doc = "flight-ffi contract|Sets a render pipeline descriptor's primitive state and returns true. topology is 0 triangle list, 1 triangle strip, 2 line list, 3 line strip or 4 point list; cull_mode 0 none, 1 front or 2 back; front_face 0 counter-clockwise or 1 clockwise. NULL descriptor or an unknown code returns false without changing descriptor."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_set_wgpu_render_pipeline_primitive(descriptor: *mut FfiWgpuRenderPipelineDescriptor, topology: i32, cull_mode: i32, front_face: i32) -> bool {
    let topology = match topology {
        0 => wgpu::PrimitiveTopology::TriangleList,
        1 => wgpu::PrimitiveTopology::TriangleStrip,
        2 => wgpu::PrimitiveTopology::LineList,
        3 => wgpu::PrimitiveTopology::LineStrip,
        4 => wgpu::PrimitiveTopology::PointList,
        _ => return false,
    };
    let cull_mode = match cull_mode {
        0 => None,
        1 => Some(wgpu::Face::Front),
        2 => Some(wgpu::Face::Back),
        _ => return false,
    };
    let front_face = match front_face {
        0 => wgpu::FrontFace::Ccw,
        1 => wgpu::FrontFace::Cw,
        _ => return false,
    };
    return ffi_edit_wgpu_render_pipeline_descriptor(descriptor.addr(), |descriptor| {
        descriptor.topology = topology;
        descriptor.cull_mode = cull_mode;
        descriptor.front_face = front_face;
        return true;
    });
}

#[doc = "flight-ffi contract|Copies byte_length bytes into buffer at offset through state's queue and returns true; the write is ordered before state's next submission, so every draw a pass submits sees the last write made before its end. offset and byte_length are multiples of 4 and stay inside the buffer. bytes is borrowed for this call only. A refused state, a NULL, freed or foreign buffer, NULL bytes, an empty, unaligned or out-of-range write, a device validation error or a contained panic returns false and writes nothing."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_write_wgpu_buffer(state: *const flight_sdk::WgpuRenderState, buffer: *const FfiWgpuBuffer, offset: u64, bytes: *const u8, byte_length: usize) -> bool {
    let Some(_state_claim) = ffi_claim_wgpu_render_state(state, false) else {
        return false;
    };
    let (Some(state), Some((device, buffer))) = (unsafe { state.as_ref() }, ffi_resolve_wgpu_buffer(buffer.addr())) else {
        return false;
    };
    let length = byte_length as u64;
    if !std::sync::Arc::ptr_eq(&device, &state.device.handle) || bytes.is_null() || length == 0 || offset % 4 != 0 || length % 4 != 0 || offset.checked_add(length).is_none_or(|end| end > buffer.size()) {
        return false;
    }
    let data = unsafe { std::slice::from_raw_parts(bytes, byte_length) };
    let native = flight_sdk::get_wgpu_render_state_native_device(state);
    return ffi_validate_wgpu_creation(&native.device, || native.queue.write_buffer(&buffer, offset, data)).is_some();
}

enum FfiWgpuBindGroupEntryValue {
    Buffer(wgpu::Buffer, u64, u64),
    TextureView(wgpu::TextureView),
    Sampler(wgpu::Sampler),
}

// What a custom draw has bound so far, so each draw is checked before it reaches the shared pass.
struct FfiWgpuCustomDrawRecorder {
    device: std::sync::Arc<dyn std::any::Any + Send + Sync>,
    target: flight_sdk::WgpuCustomDrawTarget,
    max_bind_groups: u32,
    max_vertex_buffers: u32,
    pipeline: Option<std::sync::Arc<FfiWgpuPipelineShape>>,
    // The layout token of the group set at each index.
    bind_groups: std::collections::BTreeMap<u32, usize>,
    // The bytes available from the bound offset of the buffer at each slot.
    vertex_buffers: std::collections::BTreeMap<u32, u64>,
    index_buffer: Option<(wgpu::IndexFormat, u64)>,
}

impl FfiWgpuCustomDrawRecorder {
    fn new(device: std::sync::Arc<dyn std::any::Any + Send + Sync>, native: &wgpu::Device, target: flight_sdk::WgpuCustomDrawTarget) -> Self {
        let limits = native.limits();
        return Self {
            device,
            target,
            max_bind_groups: limits.max_bind_groups,
            max_vertex_buffers: limits.max_vertex_buffers,
            pipeline: None,
            bind_groups: std::collections::BTreeMap::new(),
            vertex_buffers: std::collections::BTreeMap::new(),
            index_buffer: None,
        };
    }

    // Whether the bound pipeline, bind groups and vertex buffers cover a draw whose per-vertex
    // buffers are read up to `vertex_end` (unchecked for indexed draws) and per-instance buffers up
    // to `instance_end`.
    fn can_draw(&self, vertex_end: Option<u32>, instance_end: u32) -> bool {
        let Some(pipeline) = &self.pipeline else {
            return false;
        };
        for (index, layout) in pipeline.bind_group_layouts.iter().enumerate() {
            if self.bind_groups.get(&(index as u32)) != Some(layout) {
                return false;
            }
        }
        for (slot, (stride, step_mode, attributes_end)) in pipeline.vertex_buffers.iter().enumerate() {
            let Some(available) = self.vertex_buffers.get(&(slot as u32)) else {
                return false;
            };
            let end = match step_mode {
                wgpu::VertexStepMode::Vertex => vertex_end,
                wgpu::VertexStepMode::Instance => Some(instance_end),
            };
            let Some(end) = end.filter(|end| *end > 0) else {
                continue;
            };
            let required = u64::from(end - 1) * stride + attributes_end;
            if required > *available {
                return false;
            }
        }
        return true;
    }
}

fn ffi_free_wgpu_resource(token: usize, is_kind: impl Fn(&FfiWgpuResource) -> bool) {
    if !ffi_is_registry_token(token, FFI_WGPU_CUSTOM_RESOURCE_TOKEN_TAG) {
        return;
    }
    let mut resources = ffi_wgpu_custom_resources();
    if resources.get(&token).is_some_and(|entry| is_kind(&entry.resource)) {
        resources.remove(&token);
    }
}

fn ffi_insert_wgpu_resource(device: std::sync::Arc<dyn std::any::Any + Send + Sync>, resource: FfiWgpuResource) -> *mut std::ffi::c_void {
    let Some(token) = ffi_mint_registry_token(FFI_WGPU_CUSTOM_RESOURCE_TOKEN_TAG) else {
        return std::ptr::null_mut();
    };
    ffi_wgpu_custom_resources().insert(token, FfiWgpuResourceEntry { device, resource });
    return std::ptr::without_provenance_mut(token);
}

unsafe fn ffi_append_wgpu_bind_group_layout_entry(descriptor: *mut FfiWgpuBindGroupLayoutDescriptor, binding: u32, visibility: u32, kind: FfiWgpuBindGroupLayoutEntryKind) -> bool {
    if visibility == 0 || visibility & !3 != 0 {
        return false;
    }
    let mut stages = wgpu::ShaderStages::NONE;
    if visibility & 1 != 0 {
        stages |= wgpu::ShaderStages::VERTEX;
    }
    if visibility & 2 != 0 {
        stages |= wgpu::ShaderStages::FRAGMENT;
    }
    let token = descriptor.addr();
    if !ffi_is_registry_token(token, FFI_WGPU_CUSTOM_RESOURCE_TOKEN_TAG) {
        return false;
    }
    let mut descriptors = ffi_wgpu_custom_descriptors();
    let Some(FfiWgpuDescriptor::BindGroupLayout(entries)) = descriptors.get_mut(&token) else {
        return false;
    };
    entries.push(FfiWgpuBindGroupLayoutEntry { binding, visibility: stages, kind });
    return true;
}

fn ffi_append_wgpu_bind_group_resource(token: usize, binding: u32, resource: FfiWgpuBindGroupResource) -> bool {
    if !ffi_is_registry_token(token, FFI_WGPU_CUSTOM_RESOURCE_TOKEN_TAG) {
        return false;
    }
    let mut descriptors = ffi_wgpu_custom_descriptors();
    let Some(FfiWgpuDescriptor::BindGroup(descriptor)) = descriptors.get_mut(&token) else {
        return false;
    };
    descriptor.entries.push((binding, resource));
    return true;
}

fn ffi_edit_wgpu_render_pipeline_descriptor(token: usize, edit: impl FnOnce(&mut FfiWgpuRenderPipelineDescriptorValue) -> bool) -> bool {
    if !ffi_is_registry_token(token, FFI_WGPU_CUSTOM_RESOURCE_TOKEN_TAG) {
        return false;
    }
    let mut descriptors = ffi_wgpu_custom_descriptors();
    let Some(FfiWgpuDescriptor::RenderPipeline(descriptor)) = descriptors.get_mut(&token) else {
        return false;
    };
    return edit(descriptor);
}

fn ffi_insert_wgpu_descriptor(descriptor: FfiWgpuDescriptor) -> *mut std::ffi::c_void {
    let Some(token) = ffi_mint_registry_token(FFI_WGPU_CUSTOM_RESOURCE_TOKEN_TAG) else {
        return std::ptr::null_mut();
    };
    ffi_wgpu_custom_descriptors().insert(token, descriptor);
    return std::ptr::without_provenance_mut(token);
}

// Builds the next command against the token's recorder and appends it when the token still
// accepts commands; a refused build leaves both unchanged.
fn ffi_record_wgpu_custom_draw_command(token: usize, build: impl FnOnce(&mut FfiWgpuCustomDrawRecorder) -> Option<FfiWgpuCustomDrawCommand>) -> bool {
    if !ffi_is_registry_token(token, FFI_WGPU_CUSTOM_DRAW_TOKEN_TAG) {
        return false;
    }
    let mut draws = ffi_wgpu_custom_draws();
    let Some(entry) = draws.get_mut(&token).filter(|entry| ffi_can_record_wgpu_custom_draw(entry)) else {
        return false;
    };
    let previous = (entry.recorder.pipeline.clone(), entry.recorder.bind_groups.clone(), entry.recorder.vertex_buffers.clone(), entry.recorder.index_buffer);
    let Some(command) = build(&mut entry.recorder) else {
        (entry.recorder.pipeline, entry.recorder.bind_groups, entry.recorder.vertex_buffers, entry.recorder.index_buffer) = previous;
        return false;
    };
    entry.commands.push(command);
    return true;
}

fn ffi_resolve_wgpu_buffer(token: usize) -> Option<(std::sync::Arc<dyn std::any::Any + Send + Sync>, wgpu::Buffer)> {
    let FfiWgpuResourceEntry { device, resource: FfiWgpuResource::Buffer(buffer) } = ffi_resolve_wgpu_resource(token)? else {
        return None;
    };
    return Some((device, buffer));
}

fn ffi_resolve_wgpu_resource(token: usize) -> Option<FfiWgpuResourceEntry> {
    if !ffi_is_registry_token(token, FFI_WGPU_CUSTOM_RESOURCE_TOKEN_TAG) {
        return None;
    }
    return ffi_wgpu_custom_resources().get(&token).cloned();
}

// Runs one wgpu call under a validation error scope, containing any panic; None on either.
fn ffi_validate_wgpu_creation<T>(device: &wgpu::Device, create: impl FnOnce() -> T) -> Option<T> {
    return std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let validation = device.push_error_scope(wgpu::ErrorFilter::Validation);
        let value = create();
        return futures::executor::block_on(validation.pop()).is_none().then_some(value);
    }))
    .ok()
    .flatten();
}

fn ffi_wgpu_draw_range(first: u32, count: u32) -> Option<std::ops::Range<u32>> {
    return Some(first..first.checked_add(count)?);
}

fn ffi_wgpu_view_dimension(value: i32) -> Option<wgpu::TextureViewDimension> {
    return Some(match value {
        0 => wgpu::TextureViewDimension::D2,
        1 => wgpu::TextureViewDimension::D2Array,
        2 => wgpu::TextureViewDimension::Cube,
        3 => wgpu::TextureViewDimension::CubeArray,
        4 => wgpu::TextureViewDimension::D3,
        _ => return None,
    });
}
