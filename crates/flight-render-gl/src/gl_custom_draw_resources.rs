//! flight-compiler: target-native

// flight-lint: allow-file(contract-vocabulary) D17 caller GL objects own native GL names and are destroyed through the context's deferred deletion queue
// flight-lint: conform-skip(getGlCustomDrawBindings, getGlCustomDrawRenderState, restoreGlCustomDrawBindings) TS modules share a custom draw's bindings through exported seams; Rust keeps them pub(crate) on GlCustomDraw

//! Caller-owned GL objects and the draw commands that use them inside a custom draw: buffers,
//! GLSL programs, samplers, textures and their views, and render pipelines. Every command is
//! validated on the CPU before it reaches GL, so a refused command changes no GL state, and the
//! custom draw restores everything its commands touched when it ends. Objects share their GL
//! names by reference: destroying one while a pipeline or view still holds it defers the GL
//! deletion until the last holder is gone.

use std::cell::RefCell;
use std::rc::Rc;
use std::sync::Arc;

use flight_entity::EntityRuntimeSlot;
use flight_render::{RenderTargetAxes, RenderTargetDepth, RenderTargetFormat};
use flight_texture::RenderTargetColorSpace;

use glow::{
    HasContext, NativeBuffer, NativeProgram, NativeRenderbuffer, NativeSampler, NativeTexture,
};

use flight_texture_formats::TextureContainerFormat;

use crate::gl_compressed_texture::get_gl_astc_srgb_format;
use crate::gl_draw::resolve_gl_max_anisotropy;
use crate::{
    GlCustomDraw, GlDeleteQueue, GlDeletion, GlRenderState, GlTextureRenderTarget,
    create_gl_program, get_gl_compressed_texture_format, get_gl_custom_draw_render_state,
};

/// The uses a caller buffer is read as (TS `GlCustomBufferUsage`), combined with `|`. An index
/// buffer keeps a CPU copy of its contents so every indexed draw can be checked against the vertex
/// buffers it reads. Flight's own codes, shared by every backend's custom draw resources.
pub const GL_CUSTOM_BUFFER_USAGE: &[(&str, u32)] = &[("INDEX", 2), ("UNIFORM", 4), ("VERTEX", 1)];
/// The colour channels a caller pipeline writes (TS `GlCustomColorWrite`), combined with `|`.
pub const GL_CUSTOM_COLOR_WRITE: &[(&str, u32)] = &[
    ("ALL", 15),
    ("ALPHA", 8),
    ("BLUE", 4),
    ("GREEN", 2),
    ("RED", 1),
];

/// A caller-owned GL buffer.
#[derive(Clone)]
pub struct GlCustomBuffer {
    object: Rc<GlCustomBufferObject>,
}

/// A caller-owned GL program linked from GLSL vertex and fragment sources.
#[derive(Clone)]
pub struct GlCustomShaderProgram {
    object: Rc<GlCustomProgramObject>,
}

/// A caller-owned GL sampler object.
#[derive(Clone)]
pub struct GlCustomSampler {
    object: Rc<GlCustomSamplerObject>,
}

/// A caller-owned GL texture with immutable storage.
#[derive(Clone)]
pub struct GlCustomTexture {
    object: Rc<GlCustomTextureObject>,
}

/// A range of mip levels of a caller texture, sampled with the texture's own dimension. GL has no
/// view objects on every context Flight supports, so the range is applied to the texture when the
/// view is bound; two views of one texture bound at once sample the last bound range.
#[derive(Clone)]
pub struct GlCustomTextureView {
    texture: Rc<GlCustomTextureObject>,
    base_mip_level: u32,
    mip_level_count: u32,
}

/// A program with its vertex input layout, resource bind points and fixed-function state.
#[derive(Clone)]
pub struct GlCustomRenderPipeline {
    object: Rc<GlCustomPipelineObject>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u32)]
pub enum GlCustomTextureDimension {
    D2,
    D2Array,
    Cube,
    D3,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u32)]
pub enum GlCustomTextureFormat {
    Rgba8Unorm,
    Rgba8UnormSrgb,
    Rgba16Float,
    Rgba32Float,
    R8Unorm,
    Rg8Unorm,
    Bc1RgbaUnorm,
    Bc1RgbaUnormSrgb,
    Bc2RgbaUnorm,
    Bc2RgbaUnormSrgb,
    Bc3RgbaUnorm,
    Bc3RgbaUnormSrgb,
    Bc4RUnorm,
    Bc4RSnorm,
    Bc5RgUnorm,
    Bc5RgSnorm,
    Bc6hRgbUfloat,
    Bc6hRgbFloat,
    Bc7RgbaUnorm,
    Bc7RgbaUnormSrgb,
    Etc2Rgb8Unorm,
    Etc2Rgb8UnormSrgb,
    Etc2Rgb8A1Unorm,
    Etc2Rgb8A1UnormSrgb,
    Etc2Rgba8Unorm,
    Etc2Rgba8UnormSrgb,
    EacR11Unorm,
    EacR11Snorm,
    EacRg11Unorm,
    EacRg11Snorm,
    Astc4x4Unorm,
    Astc4x4UnormSrgb,
    Astc5x4Unorm,
    Astc5x4UnormSrgb,
    Astc5x5Unorm,
    Astc5x5UnormSrgb,
    Astc6x5Unorm,
    Astc6x5UnormSrgb,
    Astc6x6Unorm,
    Astc6x6UnormSrgb,
    Astc8x5Unorm,
    Astc8x5UnormSrgb,
    Astc8x6Unorm,
    Astc8x6UnormSrgb,
    Astc8x8Unorm,
    Astc8x8UnormSrgb,
    Astc10x5Unorm,
    Astc10x5UnormSrgb,
    Astc10x6Unorm,
    Astc10x6UnormSrgb,
    Astc10x8Unorm,
    Astc10x8UnormSrgb,
    Astc10x10Unorm,
    Astc10x10UnormSrgb,
    Astc12x10Unorm,
    Astc12x10UnormSrgb,
    Astc12x12Unorm,
    Astc12x12UnormSrgb,
    Depth16Unorm,
    Depth24Plus,
    Depth24PlusStencil8,
    Depth32Float,
    Depth32FloatStencil8,
    Stencil8,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct GlCustomTextureDescriptor {
    pub dimension: GlCustomTextureDimension,
    pub format: GlCustomTextureFormat,
    pub width: u32,
    pub height: u32,
    /// Array layers of a 2D array, depth of a 3D texture, 6 for a cube, 1 for a 2D texture.
    pub depth_or_array_layers: u32,
    pub mip_level_count: u32,
}

/// The block compression family a texture format needs, and the context extensions that report
/// it: S3TC (BC1 to BC3), RGTC (BC4, BC5), BPTC (BC6H, BC7), ETC (ETC2 and EAC) and ASTC.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u32)]
pub enum GlCustomTextureCompression {
    None,
    S3tc,
    Rgtc,
    Bptc,
    Etc,
    Astc,
}

/// Whether a texture descriptor can be created on a context, or the first reason it cannot.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u32)]
pub enum GlCustomTextureStatus {
    Creatable,
    /// The layer count does not suit the dimension, or a cube is not square.
    InvalidShape,
    /// A side is zero or larger than the context's texture size limit.
    InvalidExtent,
    /// The mip count is zero or longer than the full chain of the largest side.
    InvalidMipLevelCount,
    /// A block-compressed format on a 3D texture.
    CompressedDimension,
    /// A block-compressed format whose width or height is not a whole number of blocks.
    UnalignedCompressedExtent,
    /// A block-compressed format whose compression family the context does not report.
    MissingCompression,
    /// A depth or stencil format, which only `create_gl_attachment_texture` takes.
    AttachmentOnlyFormat,
}

/// Why `create_gl_custom_texture` would refuse a descriptor (TS `GlCustomTextureExplanation`).
/// `missing_compression` names the family a `MissingCompression` status needs and is `None`
/// otherwise.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct GlCustomTextureExplanation {
    pub missing_compression: GlCustomTextureCompression,
    pub status: GlCustomTextureStatus,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u32)]
pub enum GlCustomFilterMode {
    Nearest,
    Linear,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u32)]
pub enum GlCustomAddressMode {
    ClampToEdge,
    Repeat,
    MirrorRepeat,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GlCustomSamplerDescriptor {
    pub mag_filter: GlCustomFilterMode,
    pub min_filter: GlCustomFilterMode,
    pub mipmap_filter: GlCustomFilterMode,
    pub address_mode_u: GlCustomAddressMode,
    pub address_mode_v: GlCustomAddressMode,
    pub address_mode_w: GlCustomAddressMode,
    /// 1 to 16; 1 samples without anisotropy. Above 1 the sampler needs every filter linear and
    /// the anisotropic filtering extension, and is clamped to the context's limit.
    pub max_anisotropy: u16,
    pub lod_min_clamp: f32,
    pub lod_max_clamp: f32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u32)]
pub enum GlCustomVertexFormat {
    Float32,
    Float32x2,
    Float32x3,
    Float32x4,
    Unorm8x4,
    Uint32,
    Uint8,
    Uint8x2,
    Uint8x4,
    Sint8,
    Sint8x2,
    Sint8x4,
    Unorm8,
    Unorm8x2,
    Snorm8,
    Snorm8x2,
    Snorm8x4,
    Uint16,
    Uint16x2,
    Uint16x4,
    Sint16,
    Sint16x2,
    Sint16x4,
    Unorm16,
    Unorm16x2,
    Unorm16x4,
    Snorm16,
    Snorm16x2,
    Snorm16x4,
    Float16,
    Float16x2,
    Float16x4,
    Uint32x2,
    Uint32x3,
    Uint32x4,
    Sint32,
    Sint32x2,
    Sint32x3,
    Sint32x4,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u32)]
pub enum GlCustomVertexStepMode {
    Vertex,
    Instance,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct GlCustomVertexAttribute {
    pub format: GlCustomVertexFormat,
    pub offset: u64,
    pub shader_location: u32,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GlCustomVertexBufferLayout {
    pub stride: u64,
    pub step_mode: GlCustomVertexStepMode,
    pub attributes: Vec<GlCustomVertexAttribute>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u32)]
pub enum GlCustomPrimitiveTopology {
    TriangleList,
    TriangleStrip,
    LineList,
    LineStrip,
    PointList,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u32)]
pub enum GlCustomCullMode {
    None,
    Front,
    Back,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u32)]
pub enum GlCustomFrontFace {
    Ccw,
    Cw,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u32)]
pub enum GlCustomCompareFunction {
    Always,
    Less,
    LessEqual,
    Greater,
    GreaterEqual,
    Equal,
    NotEqual,
    Never,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u32)]
pub enum GlCustomBlendFactor {
    Zero,
    One,
    Src,
    OneMinusSrc,
    SrcAlpha,
    OneMinusSrcAlpha,
    Dst,
    OneMinusDst,
    DstAlpha,
    OneMinusDstAlpha,
    SrcAlphaSaturated,
    Constant,
    OneMinusConstant,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u32)]
pub enum GlCustomBlendOperation {
    Add,
    Subtract,
    ReverseSubtract,
    Min,
    Max,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct GlCustomBlendComponent {
    pub src_factor: GlCustomBlendFactor,
    pub dst_factor: GlCustomBlendFactor,
    pub operation: GlCustomBlendOperation,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct GlCustomBlendState {
    pub color: GlCustomBlendComponent,
    pub alpha: GlCustomBlendComponent,
}

/// What a stencil test does to the stored value (TS `GlCustomStencilOperation`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u32)]
pub enum GlCustomStencilOperation {
    Keep,
    Zero,
    Replace,
    Invert,
    IncrementClamp,
    DecrementClamp,
    IncrementWrap,
    DecrementWrap,
}

/// Which polygon faces a stencil setting applies to (TS `GlCustomStencilFace`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u32)]
pub enum GlCustomStencilFace {
    Front,
    Back,
    Both,
}

/// The stencil test of one polygon face: the comparison against the reference, and the operation
/// when it fails, when it passes but the depth test fails, and when both pass.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct GlCustomStencilFaceState {
    pub compare: GlCustomCompareFunction,
    pub fail_operation: GlCustomStencilOperation,
    pub depth_fail_operation: GlCustomStencilOperation,
    pub pass_operation: GlCustomStencilOperation,
}

/// One non-indexed draw of a batch (TS `GlCustomDrawRange`); see `draw_gl_custom_batch`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct GlCustomDrawRange {
    pub vertex_count: u32,
    pub instance_count: u32,
    pub first_vertex: u32,
    pub first_instance: u32,
}

/// One indexed draw of a batch (TS `GlCustomIndexedDrawRange`); see `draw_gl_custom_indexed_batch`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct GlCustomIndexedDrawRange {
    pub index_count: u32,
    pub instance_count: u32,
    pub first_index: u32,
    pub base_vertex: i32,
    pub first_instance: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u32)]
pub enum GlCustomIndexFormat {
    Uint16,
    Uint32,
}

/// The description of one render pipeline. Uniform blocks and sampler uniforms are named as the
/// GLSL declares them and bound to the binding or texture unit the draw supplies.
#[derive(Clone)]
pub struct GlCustomRenderPipelineDescriptor {
    pub program: GlCustomShaderProgram,
    pub vertex_buffers: Vec<GlCustomVertexBufferLayout>,
    pub uniform_blocks: Vec<(String, u32)>,
    pub texture_units: Vec<(String, u32)>,
    pub topology: GlCustomPrimitiveTopology,
    pub cull_mode: GlCustomCullMode,
    pub front_face: GlCustomFrontFace,
    pub depth_write: bool,
    pub depth_compare: GlCustomCompareFunction,
    pub blend: Option<GlCustomBlendState>,
    /// Bits 1 red, 2 green, 4 blue, 8 alpha.
    pub color_write_mask: u32,
    /// The caller's stencil test. The default, compare always and keep on both faces with a write
    /// mask of 0, uses no stencil.
    pub stencil_front: GlCustomStencilFaceState,
    pub stencil_back: GlCustomStencilFaceState,
    pub stencil_read_mask: u32,
    pub stencil_write_mask: u32,
}

/// What a custom draw's commands bound, so the draw can check each draw call and restore the
/// bindings Flight's tracked bracket does not cover when it ends.
#[derive(Default)]
pub struct GlCustomDrawBindings {
    pub(crate) pipeline: Option<GlCustomRenderPipeline>,
    pub(crate) vertex_buffers: Vec<Option<(GlCustomBuffer, u64)>>,
    pub(crate) index_buffer: Option<(GlCustomBuffer, GlCustomIndexFormat, u64)>,
    uniform_buffers: Vec<(u32, GlCustomBuffer, u64, u64)>,
    textures: Vec<(u32, GlCustomTextureView, GlCustomSampler)>,
    saved_texture_bindings: Vec<(u32, u32, Option<NativeTexture>)>,
    saved_array_buffer: Option<Option<NativeBuffer>>,
    touched_uniform_bindings: Vec<u32>,
    touched_sampler_units: Vec<u32>,
    pub(crate) stencil_reference: u32,
    touched_blend_constant: bool,
    touched_depth_range: bool,
    vertex_array: Option<glow::NativeVertexArray>,
}

// The limits and target extent a custom draw's commands are checked against, read once from the
// draw's context so a recorder can check commands after the draw has ended.
#[derive(Clone, Copy)]
pub(crate) struct GlCustomDrawLimits {
    // Whether the draw's target takes a caller stencil test: caller-owned, holding stencil, and
    // under no clip.
    pub(crate) caller_stencil: bool,
    pub(crate) max_texture_units: u32,
    pub(crate) max_uniform_bindings: u32,
    pub(crate) max_vertex_attributes: u32,
    pub(crate) target_size: Option<(u32, u32)>,
    pub(crate) uniform_offset_alignment: u64,
}

struct GlCustomBufferObject {
    buffer: NativeBuffer,
    delete_queue: GlDeleteQueue,
    shadow: Option<RefCell<Vec<u8>>>,
    size: u64,
    usage: u32,
}

struct GlCustomProgramObject {
    delete_queue: GlDeleteQueue,
    program: NativeProgram,
}

struct GlCustomSamplerObject {
    delete_queue: GlDeleteQueue,
    sampler: NativeSampler,
}

struct GlCustomTextureObject {
    delete_queue: GlDeleteQueue,
    descriptor: GlCustomTextureDescriptor,
    sample_count: u32,
    storage: GlCustomTextureStorage,
}

// A sampleable texture, or a renderbuffer for an attachment no shader samples: a multisampled one,
// or stencil8, which WebGL 2 cannot store as a texture.
#[derive(Clone, Copy)]
enum GlCustomTextureStorage {
    Renderbuffer(NativeRenderbuffer),
    Texture(NativeTexture),
}

struct GlCustomPipelineObject {
    descriptor: GlCustomRenderPipelineDescriptor,
    sampler_locations: Vec<(glow::NativeUniformLocation, u32)>,
    uniform_block_indices: Vec<(u32, u32)>,
}

/// Creates a 2D texture for one attachment of a caller-owned render target (TS
/// `createGlAttachmentTexture`): a renderable colour format, or a depth or stencil format, with one
/// mip level and a sample count of 1 or 4. A single-sampled colour or depth texture can also be
/// viewed and sampled; a multisampled one, or stencil8, is stored as a renderbuffer that only a
/// render target uses. A block-compressed format, another sample count, an empty or oversized
/// extent, or a sample count the context cannot store returns None.
pub fn create_gl_attachment_texture(
    state: &GlRenderState,
    width: u32,
    height: u32,
    format: GlCustomTextureFormat,
    sample_count: u32,
) -> Option<GlCustomTexture> {
    let internal_format = match get_depth_stencil_format_values(format) {
        Some((internal_format, _)) => internal_format,
        None => get_texture_format_values(format)?.0,
    };
    let gl = &state.gl;
    // SAFETY: limit queries on the owning thread.
    let (max_size, max_samples) = unsafe {
        (
            gl.get_parameter_i32(glow::MAX_TEXTURE_SIZE).max(0) as u32,
            gl.get_parameter_i32(glow::MAX_SAMPLES).max(0) as u32,
        )
    };
    if width == 0
        || height == 0
        || width > max_size
        || height > max_size
        || !(sample_count == 1 || sample_count == 4)
        || sample_count > max_samples.max(1)
    {
        return None;
    }
    let renderbuffer = sample_count > 1 || format == GlCustomTextureFormat::Stencil8;
    // SAFETY: the storage is created and allocated on the owning thread; the previous binding of
    // its target is restored.
    let storage = unsafe {
        if renderbuffer {
            let renderbuffer = gl.create_renderbuffer().ok()?;
            let previous = gl.get_parameter_renderbuffer(glow::RENDERBUFFER_BINDING);
            gl.bind_renderbuffer(glow::RENDERBUFFER, Some(renderbuffer));
            gl.renderbuffer_storage_multisample(
                glow::RENDERBUFFER,
                if sample_count > 1 {
                    sample_count as i32
                } else {
                    0
                },
                internal_format,
                width as i32,
                height as i32,
            );
            gl.bind_renderbuffer(glow::RENDERBUFFER, previous);
            GlCustomTextureStorage::Renderbuffer(renderbuffer)
        } else {
            let texture = gl.create_texture().ok()?;
            let previous = gl.get_parameter_texture(glow::TEXTURE_BINDING_2D);
            gl.bind_texture(glow::TEXTURE_2D, Some(texture));
            gl.tex_storage_2d(
                glow::TEXTURE_2D,
                1,
                internal_format,
                width as i32,
                height as i32,
            );
            gl.bind_texture(glow::TEXTURE_2D, previous);
            GlCustomTextureStorage::Texture(texture)
        }
    };
    return Some(GlCustomTexture {
        object: Rc::new(GlCustomTextureObject {
            delete_queue: get_delete_queue(state),
            descriptor: GlCustomTextureDescriptor {
                depth_or_array_layers: 1,
                dimension: GlCustomTextureDimension::D2,
                format,
                height,
                mip_level_count: 1,
                width,
            },
            sample_count,
            storage,
        }),
    });
}

/// Creates a zero-initialized buffer of `size` bytes. `usage` is a non-empty set of the
/// `GL_CUSTOM_BUFFER_USAGE` codes; `size` is a positive multiple of 4.
pub fn create_gl_custom_buffer(
    state: &GlRenderState,
    size: u64,
    usage: u32,
) -> Option<GlCustomBuffer> {
    let known = USAGE_VERTEX | USAGE_INDEX | USAGE_UNIFORM;
    if usage == 0
        || usage & !known != 0
        || size == 0
        || !size.is_multiple_of(4)
        || size > i32::MAX as u64
    {
        return None;
    }
    let gl = &state.gl;
    // SAFETY: the render state's context is current on its owning thread; the copy-write target
    // leaves the vertex array and array buffer bindings untouched.
    let buffer = unsafe {
        let buffer = gl.create_buffer().ok()?;
        let previous = gl.get_parameter_buffer(glow::COPY_WRITE_BUFFER_BINDING);
        gl.bind_buffer(glow::COPY_WRITE_BUFFER, Some(buffer));
        gl.buffer_data_size(glow::COPY_WRITE_BUFFER, size as i32, glow::DYNAMIC_DRAW);
        gl.bind_buffer(glow::COPY_WRITE_BUFFER, previous);
        buffer
    };
    let shadow = (usage & USAGE_INDEX != 0).then(|| RefCell::new(vec![0; size as usize]));
    return Some(GlCustomBuffer {
        object: Rc::new(GlCustomBufferObject {
            buffer,
            delete_queue: get_delete_queue(state),
            shadow,
            size,
            usage,
        }),
    });
}

/// Creates the pipeline. Every vertex attribute must lie inside its buffer's stride, shader
/// locations must be distinct and under the context's attribute limit, and every named uniform
/// block and sampler uniform must exist in the program with a binding under the context's limit.
pub fn create_gl_custom_render_pipeline(
    state: &GlRenderState,
    descriptor: &GlCustomRenderPipelineDescriptor,
) -> Option<GlCustomRenderPipeline> {
    let gl = &state.gl;
    let program = descriptor.program.object.program;
    // SAFETY: limit queries and program introspection run on the owning thread.
    let (max_attributes, max_uniform_bindings, max_units) = unsafe {
        (
            gl.get_parameter_i32(glow::MAX_VERTEX_ATTRIBS).max(0) as u32,
            gl.get_parameter_i32(glow::MAX_UNIFORM_BUFFER_BINDINGS)
                .max(0) as u32,
            gl.get_parameter_i32(glow::MAX_COMBINED_TEXTURE_IMAGE_UNITS)
                .max(0) as u32,
        )
    };
    let mut locations = Vec::new();
    for layout in &descriptor.vertex_buffers {
        for attribute in &layout.attributes {
            let size = get_vertex_format_size(attribute.format);
            let end = attribute.offset.checked_add(size)?;
            if (layout.stride != 0 && end > layout.stride)
                || !attribute.offset.is_multiple_of(size.min(4))
                || attribute.shader_location >= max_attributes
                || locations.contains(&attribute.shader_location)
                || attribute.offset > i32::MAX as u64
            {
                return None;
            }
            locations.push(attribute.shader_location);
        }
        if layout.stride > i32::MAX as u64 {
            return None;
        }
    }
    if descriptor.color_write_mask & !COLOR_WRITE_ALL != 0
        || descriptor.blend.is_some_and(|blend| {
            !is_blend_component_valid(blend.color) || !is_blend_component_valid(blend.alpha)
        })
    {
        return None;
    }
    let mut uniform_block_indices = Vec::new();
    for (name, binding) in &descriptor.uniform_blocks {
        // SAFETY: the program belongs to this context.
        let index = unsafe { gl.get_uniform_block_index(program, name) }?;
        if *binding >= max_uniform_bindings
            || uniform_block_indices
                .iter()
                .any(|(known, _)| *known == index)
        {
            return None;
        }
        uniform_block_indices.push((index, *binding));
    }
    let mut sampler_locations = Vec::new();
    for (name, unit) in &descriptor.texture_units {
        // SAFETY: the program belongs to this context.
        let location = unsafe { gl.get_uniform_location(program, name) }?;
        if *unit >= max_units || sampler_locations.iter().any(|(_, known)| known == unit) {
            return None;
        }
        sampler_locations.push((location, *unit));
    }
    return Some(GlCustomRenderPipeline {
        object: Rc::new(GlCustomPipelineObject {
            descriptor: descriptor.clone(),
            sampler_locations,
            uniform_block_indices,
        }),
    });
}

/// Creates a pipeline descriptor that runs `program` (TS `createGlCustomRenderPipelineDescriptor`),
/// with no vertex buffers, uniform blocks or texture units, a triangle list, no culling,
/// counter-clockwise front faces, no depth write, an always-passing depth test, no blending and
/// every colour channel written.
pub fn create_gl_custom_render_pipeline_descriptor(
    program: &GlCustomShaderProgram,
) -> GlCustomRenderPipelineDescriptor {
    return GlCustomRenderPipelineDescriptor {
        blend: None,
        color_write_mask: COLOR_WRITE_ALL,
        cull_mode: GlCustomCullMode::None,
        depth_compare: GlCustomCompareFunction::Always,
        depth_write: false,
        front_face: GlCustomFrontFace::Ccw,
        program: program.clone(),
        stencil_back: GL_CUSTOM_STENCIL_FACE_UNUSED,
        stencil_front: GL_CUSTOM_STENCIL_FACE_UNUSED,
        stencil_read_mask: 0xff,
        stencil_write_mask: 0,
        texture_units: Vec::new(),
        topology: GlCustomPrimitiveTopology::TriangleList,
        uniform_blocks: Vec::new(),
        vertex_buffers: Vec::new(),
    };
}

/// Creates a render target whose attachments are caller textures (TS `createGlCustomRenderTarget`),
/// so a pass begun on it draws into them with its own clear values and the caller samples the
/// result or composites it with `draw_gl_texture_render_target_result`. `color` is a renderable
/// colour texture, `depth_stencil` a depth or stencil texture, both 2D with one layer, one mip level,
/// the same extent and the same sample count. A multisampled target needs `resolve`, a
/// single-sampled colour texture of the same format and extent that the target resolves into and
/// samples from; a single-sampled one takes none. The target holds the textures until it is
/// dropped and never deletes them. A texture from another context, a mismatch, or a framebuffer the
/// context cannot complete returns None.
pub fn create_gl_custom_render_target(
    state: &GlRenderState,
    color: &GlCustomTexture,
    depth_stencil: &GlCustomTexture,
    resolve: Option<&GlCustomTexture>,
) -> Option<GlTextureRenderTarget> {
    let queue = get_delete_queue(state);
    let attachments: Vec<&GlCustomTexture> = [Some(color), Some(depth_stencil), resolve]
        .into_iter()
        .flatten()
        .collect();
    let single_level_2d = |texture: &GlCustomTexture| {
        let descriptor = texture.object.descriptor;
        return Arc::ptr_eq(&texture.object.delete_queue.0, &queue.0)
            && descriptor.dimension == GlCustomTextureDimension::D2
            && descriptor.depth_or_array_layers == 1
            && descriptor.mip_level_count == 1;
    };
    let color_descriptor = color.object.descriptor;
    let depth_descriptor = depth_stencil.object.descriptor;
    let sample_count = color.object.sample_count;
    let (_, has_stencil) = get_depth_stencil_format_values(depth_descriptor.format)?;
    get_texture_format_values(color_descriptor.format)?;
    if !attachments.iter().all(|texture| single_level_2d(texture))
        || depth_descriptor.width != color_descriptor.width
        || depth_descriptor.height != color_descriptor.height
        || depth_stencil.object.sample_count != sample_count
    {
        return None;
    }
    let resolve_texture = match resolve {
        None if sample_count == 1 => None,
        Some(resolve) if sample_count > 1 => {
            let descriptor = resolve.object.descriptor;
            if resolve.object.sample_count != 1
                || descriptor.format != color_descriptor.format
                || descriptor.width != color_descriptor.width
                || descriptor.height != color_descriptor.height
            {
                return None;
            }
            Some(get_texture_object_name(&resolve.object)?)
        }
        _ => return None,
    };
    let depth_attachment = match (depth_descriptor.format, has_stencil) {
        (GlCustomTextureFormat::Stencil8, _) => glow::STENCIL_ATTACHMENT,
        (_, true) => glow::DEPTH_STENCIL_ATTACHMENT,
        (_, false) => glow::DEPTH_ATTACHMENT,
    };
    let gl = &state.gl;
    let current_framebuffer = state.gl_runtime.borrow().current_framebuffer;
    // SAFETY: the framebuffers are created on the owning thread from this context's textures; the
    // tracked framebuffer binding is restored, and a framebuffer that does not complete is deleted.
    let framebuffers = unsafe {
        let attach = |attachment: u32, storage: GlCustomTextureStorage| match storage {
            GlCustomTextureStorage::Renderbuffer(renderbuffer) => gl.framebuffer_renderbuffer(
                glow::FRAMEBUFFER,
                attachment,
                glow::RENDERBUFFER,
                Some(renderbuffer),
            ),
            GlCustomTextureStorage::Texture(texture) => gl.framebuffer_texture_2d(
                glow::FRAMEBUFFER,
                attachment,
                glow::TEXTURE_2D,
                Some(texture),
                0,
            ),
        };
        let framebuffer = gl.create_framebuffer().ok()?;
        gl.bind_framebuffer(glow::FRAMEBUFFER, Some(framebuffer));
        attach(glow::COLOR_ATTACHMENT0, color.object.storage);
        attach(depth_attachment, depth_stencil.object.storage);
        let mut complete =
            gl.check_framebuffer_status(glow::FRAMEBUFFER) == glow::FRAMEBUFFER_COMPLETE;
        let mut resolve_framebuffer = None;
        if let (true, Some(texture)) = (complete, resolve_texture) {
            let framebuffer = gl.create_framebuffer().ok();
            if let Some(framebuffer) = framebuffer {
                gl.bind_framebuffer(glow::FRAMEBUFFER, Some(framebuffer));
                attach(
                    glow::COLOR_ATTACHMENT0,
                    GlCustomTextureStorage::Texture(texture),
                );
                complete =
                    gl.check_framebuffer_status(glow::FRAMEBUFFER) == glow::FRAMEBUFFER_COMPLETE;
            }
            complete &= framebuffer.is_some();
            resolve_framebuffer = framebuffer;
        }
        gl.bind_framebuffer(glow::FRAMEBUFFER, current_framebuffer);
        if !complete {
            gl.delete_framebuffer(framebuffer);
            if let Some(resolve_framebuffer) = resolve_framebuffer {
                gl.delete_framebuffer(resolve_framebuffer);
            }
            return None;
        }
        (framebuffer, resolve_framebuffer)
    };
    let (framebuffer, resolve_framebuffer) = framebuffers;
    let format = match color_descriptor.format {
        GlCustomTextureFormat::Rgba16Float => RenderTargetFormat::Rgba16F,
        GlCustomTextureFormat::Rgba32Float => RenderTargetFormat::Rgba32F,
        _ => RenderTargetFormat::Rgba8,
    };
    let (texture, color_renderbuffers) = match (color.object.storage, resolve_texture) {
        (GlCustomTextureStorage::Renderbuffer(renderbuffer), Some(texture)) => {
            (texture, vec![renderbuffer])
        }
        (GlCustomTextureStorage::Texture(texture), None) => (texture, Vec::new()),
        _ => return None,
    };
    let (depth_texture, depth_stencil_renderbuffer) = match depth_stencil.object.storage {
        GlCustomTextureStorage::Renderbuffer(renderbuffer) => (None, Some(renderbuffer)),
        GlCustomTextureStorage::Texture(texture) => (Some(texture), None),
    };
    let axes = RenderTargetAxes {
        color_attachments: 1,
        color_formats: vec![format],
        color_space: RenderTargetColorSpace::Srgb,
        depth: if depth_texture.is_some() {
            RenderTargetDepth::DepthStencilSampled
        } else {
            RenderTargetDepth::DepthStencil
        },
        format,
        height: color_descriptor.height,
        sample_count,
        width: color_descriptor.width,
    };
    return Some(GlTextureRenderTarget {
        runtime: EntityRuntimeSlot::default(),
        gl: Rc::clone(&state.gl),
        requested_axes: axes.clone(),
        axes,
        framebuffer,
        resolve_framebuffer,
        textures: vec![texture],
        texture,
        depth_texture,
        color_renderbuffers,
        depth_stencil_renderbuffer,
        delete_queue: queue,
        destroyed: false,
        caller_owned: true,
        caller_attachments: attachments.into_iter().cloned().collect(),
    });
}

/// Creates a sampler (TS `createGlCustomSampler`). A maximum anisotropy above 1 needs every filter
/// linear and the anisotropic filtering extension, and is clamped to the context's limit. An
/// anisotropy outside 1 to 16, a negative or non-finite minimum LOD or a maximum below the minimum
/// is refused; an infinite maximum LOD is allowed. Samplers have no LOD bias: sample with an
/// explicit bias in the shader (see `explain_gl_custom_sampler_lod_bias`).
pub fn create_gl_custom_sampler(
    state: &GlRenderState,
    descriptor: &GlCustomSamplerDescriptor,
) -> Option<GlCustomSampler> {
    let linear = descriptor.mag_filter == GlCustomFilterMode::Linear
        && descriptor.min_filter == GlCustomFilterMode::Linear
        && descriptor.mipmap_filter == GlCustomFilterMode::Linear;
    if !(1..=16).contains(&descriptor.max_anisotropy)
        || (descriptor.max_anisotropy > 1 && !linear)
        || !can_set_gl_custom_sampler_lod_clamps(descriptor.lod_min_clamp, descriptor.lod_max_clamp)
    {
        return None;
    }
    let max_anisotropy = if descriptor.max_anisotropy > 1 {
        resolve_gl_max_anisotropy(state)?
    } else {
        1.0
    };
    let gl = &state.gl;
    let min_filter = match (descriptor.min_filter, descriptor.mipmap_filter) {
        (GlCustomFilterMode::Nearest, GlCustomFilterMode::Nearest) => glow::NEAREST_MIPMAP_NEAREST,
        (GlCustomFilterMode::Nearest, GlCustomFilterMode::Linear) => glow::NEAREST_MIPMAP_LINEAR,
        (GlCustomFilterMode::Linear, GlCustomFilterMode::Nearest) => glow::LINEAR_MIPMAP_NEAREST,
        (GlCustomFilterMode::Linear, GlCustomFilterMode::Linear) => glow::LINEAR_MIPMAP_LINEAR,
    };
    // SAFETY: sampler objects are created and configured on the owning thread.
    let sampler = unsafe {
        let sampler = gl.create_sampler().ok()?;
        gl.sampler_parameter_i32(
            sampler,
            glow::TEXTURE_MAG_FILTER,
            get_filter_value(descriptor.mag_filter) as i32,
        );
        gl.sampler_parameter_i32(sampler, glow::TEXTURE_MIN_FILTER, min_filter as i32);
        gl.sampler_parameter_i32(
            sampler,
            glow::TEXTURE_WRAP_S,
            get_address_mode_value(descriptor.address_mode_u) as i32,
        );
        gl.sampler_parameter_i32(
            sampler,
            glow::TEXTURE_WRAP_T,
            get_address_mode_value(descriptor.address_mode_v) as i32,
        );
        gl.sampler_parameter_i32(
            sampler,
            glow::TEXTURE_WRAP_R,
            get_address_mode_value(descriptor.address_mode_w) as i32,
        );
        if descriptor.max_anisotropy > 1 {
            gl.sampler_parameter_f32(
                sampler,
                glow::TEXTURE_MAX_ANISOTROPY_EXT,
                f32::from(descriptor.max_anisotropy).min(max_anisotropy),
            );
        }
        gl.sampler_parameter_f32(sampler, glow::TEXTURE_MIN_LOD, descriptor.lod_min_clamp);
        gl.sampler_parameter_f32(sampler, glow::TEXTURE_MAX_LOD, descriptor.lod_max_clamp);
        sampler
    };
    return Some(GlCustomSampler {
        object: Rc::new(GlCustomSamplerObject {
            delete_queue: get_delete_queue(state),
            sampler,
        }),
    });
}

/// Creates a sampler descriptor (TS `createGlCustomSamplerDescriptor`) filtering with `filter` at
/// every stage and addressing every axis with `address_mode`, without anisotropy and with mip
/// levels 0 to 32 reachable.
pub fn create_gl_custom_sampler_descriptor(
    filter: GlCustomFilterMode,
    address_mode: GlCustomAddressMode,
) -> GlCustomSamplerDescriptor {
    return GlCustomSamplerDescriptor {
        address_mode_u: address_mode,
        address_mode_v: address_mode,
        address_mode_w: address_mode,
        lod_max_clamp: 32.0,
        lod_min_clamp: 0.0,
        mag_filter: filter,
        max_anisotropy: 1,
        min_filter: filter,
        mipmap_filter: filter,
    };
}

/// Compiles and links a GLSL program. Sources are written for `#version 300 es` and run on
/// desktop GL as `#version 330 core`. Returns `None` when compilation or linking fails; ask
/// [`explain_gl_custom_shader_program`] for the reason.
pub fn create_gl_custom_shader_program(
    state: &GlRenderState,
    vertex_source: &str,
    fragment_source: &str,
) -> Option<GlCustomShaderProgram> {
    let program = create_gl_program(
        &state.gl,
        vertex_source,
        fragment_source,
        Some("custom draw"),
    )
    .ok()?;
    return Some(GlCustomShaderProgram {
        object: Rc::new(GlCustomProgramObject {
            delete_queue: get_delete_queue(state),
            program,
        }),
    });
}

/// Creates a texture with immutable storage for every mip level. A 2D texture has one layer and
/// a cube exactly six; the mip count is between 1 and the full chain of the largest extent. A
/// block-compressed format needs its compression family on the context, a 2D, 2D array or cube
/// dimension and a whole number of blocks on each side; `explain_gl_custom_texture` says which
/// rule a refused descriptor breaks.
pub fn create_gl_custom_texture(
    state: &GlRenderState,
    descriptor: &GlCustomTextureDescriptor,
) -> Option<GlCustomTexture> {
    if explain_gl_custom_texture(state, descriptor).status != GlCustomTextureStatus::Creatable {
        return None;
    }
    let layers = descriptor.depth_or_array_layers;
    let gl = &state.gl;
    let target = get_texture_target(descriptor.dimension);
    let internal_format = match get_texture_format_values(descriptor.format) {
        Some((internal_format, _, _)) => internal_format,
        None => get_compressed_texture_internal_format(gl, descriptor.format)?,
    };
    // SAFETY: the texture is created and allocated on the owning thread; the previous binding of
    // its target on the active unit is restored.
    let texture = unsafe {
        let texture = gl.create_texture().ok()?;
        let previous = gl.get_parameter_texture(get_texture_binding_query(descriptor.dimension));
        gl.bind_texture(target, Some(texture));
        match descriptor.dimension {
            GlCustomTextureDimension::D2 | GlCustomTextureDimension::Cube => gl.tex_storage_2d(
                target,
                descriptor.mip_level_count as i32,
                internal_format,
                descriptor.width as i32,
                descriptor.height as i32,
            ),
            GlCustomTextureDimension::D2Array | GlCustomTextureDimension::D3 => gl.tex_storage_3d(
                target,
                descriptor.mip_level_count as i32,
                internal_format,
                descriptor.width as i32,
                descriptor.height as i32,
                layers as i32,
            ),
        }
        gl.bind_texture(target, previous);
        texture
    };
    return Some(GlCustomTexture {
        object: Rc::new(GlCustomTextureObject {
            delete_queue: get_delete_queue(state),
            descriptor: *descriptor,
            sample_count: 1,
            storage: GlCustomTextureStorage::Texture(texture),
        }),
    });
}

/// Creates a texture descriptor (TS `createGlCustomTextureDescriptor`). `depth_or_array_layers` is
/// the layer count of a 2D array, the depth of a 3D texture, 6 for a cube and 1 for a 2D texture.
pub fn create_gl_custom_texture_descriptor(
    dimension: GlCustomTextureDimension,
    format: GlCustomTextureFormat,
    width: u32,
    height: u32,
    depth_or_array_layers: u32,
    mip_level_count: u32,
) -> GlCustomTextureDescriptor {
    return GlCustomTextureDescriptor {
        depth_or_array_layers,
        dimension,
        format,
        height,
        mip_level_count,
        width,
    };
}

/// Views `mip_level_count` levels of `texture` from `base_mip_level`, with every layer.
pub fn create_gl_custom_texture_view(
    texture: &GlCustomTexture,
    base_mip_level: u32,
    mip_level_count: u32,
) -> Option<GlCustomTextureView> {
    let levels = texture.object.descriptor.mip_level_count;
    get_texture_object_name(&texture.object)?;
    if mip_level_count == 0 || base_mip_level.checked_add(mip_level_count)? > levels {
        return None;
    }
    return Some(GlCustomTextureView {
        texture: texture.object.clone(),
        base_mip_level,
        mip_level_count,
    });
}

/// Binds the sampler uniform `name` of a pipeline descriptor's program to texture `unit` and
/// returns true (TS `appendGlCustomRenderPipelineTextureUnit`). An empty name, or a name or unit
/// already appended, returns false. The program is checked for the name when the pipeline is
/// created.
pub fn append_gl_custom_render_pipeline_texture_unit(
    descriptor: &mut GlCustomRenderPipelineDescriptor,
    name: &str,
    unit: u32,
) -> bool {
    if name.is_empty()
        || descriptor
            .texture_units
            .iter()
            .any(|(known, known_unit)| known == name || *known_unit == unit)
    {
        return false;
    }
    descriptor.texture_units.push((name.to_owned(), unit));
    return true;
}

/// Binds the uniform block `name` of a pipeline descriptor's program to uniform buffer `binding`
/// and returns true (TS `appendGlCustomRenderPipelineUniformBlock`). An empty name or a name
/// already appended returns false. The program is checked for the block when the pipeline is
/// created.
pub fn append_gl_custom_render_pipeline_uniform_block(
    descriptor: &mut GlCustomRenderPipelineDescriptor,
    name: &str,
    binding: u32,
) -> bool {
    if name.is_empty()
        || descriptor
            .uniform_blocks
            .iter()
            .any(|(known, _)| known == name)
    {
        return false;
    }
    descriptor.uniform_blocks.push((name.to_owned(), binding));
    return true;
}

/// Appends an attribute at `offset` bytes and `shader_location` to the last vertex buffer layout of
/// a pipeline descriptor and returns true (TS `appendGlCustomRenderPipelineVertexAttribute`). No
/// vertex buffer layout yet, or an attribute past the stride of a strided buffer, returns false.
pub fn append_gl_custom_render_pipeline_vertex_attribute(
    descriptor: &mut GlCustomRenderPipelineDescriptor,
    format: GlCustomVertexFormat,
    offset: u64,
    shader_location: u32,
) -> bool {
    let Some(layout) = descriptor.vertex_buffers.last_mut() else {
        return false;
    };
    let ends_inside = offset
        .checked_add(get_vertex_format_size(format))
        .is_some_and(|end| end <= layout.stride);
    if layout.stride != 0 && !ends_inside {
        return false;
    }
    layout.attributes.push(GlCustomVertexAttribute {
        format,
        offset,
        shader_location,
    });
    return true;
}

/// Appends a vertex buffer layout at the next slot of a pipeline descriptor and returns true (TS
/// `appendGlCustomRenderPipelineVertexBuffer`). Attributes appended after it belong to it.
pub fn append_gl_custom_render_pipeline_vertex_buffer(
    descriptor: &mut GlCustomRenderPipelineDescriptor,
    stride: u64,
    step_mode: GlCustomVertexStepMode,
) -> bool {
    descriptor.vertex_buffers.push(GlCustomVertexBufferLayout {
        attributes: Vec::new(),
        step_mode,
        stride,
    });
    return true;
}

// Applies a pipeline descriptor's stencil test with `reference`. The custom draw bracket restores
// Flight's stencil state when the draw ends.
fn apply_gl_custom_stencil(
    gl: &glow::Context,
    descriptor: &GlCustomRenderPipelineDescriptor,
    reference: u32,
) {
    // SAFETY: stencil state is restored by the custom draw's bracket.
    unsafe {
        gl.enable(glow::STENCIL_TEST);
        for (face, state) in [
            (glow::FRONT, descriptor.stencil_front),
            (glow::BACK, descriptor.stencil_back),
        ] {
            gl.stencil_func_separate(
                face,
                get_compare_value(state.compare),
                reference as i32,
                descriptor.stencil_read_mask,
            );
            gl.stencil_op_separate(
                face,
                get_stencil_operation_value(state.fail_operation),
                get_stencil_operation_value(state.depth_fail_operation),
                get_stencil_operation_value(state.pass_operation),
            );
            gl.stencil_mask_separate(face, descriptor.stencil_write_mask);
        }
    }
}

fn are_vertex_reads_in_range(
    bindings: &GlCustomDrawBindings,
    pipeline: &GlCustomRenderPipeline,
    vertices: Option<(u32, u32)>,
    instances: (u32, u32),
) -> bool {
    for (slot, layout) in pipeline.object.descriptor.vertex_buffers.iter().enumerate() {
        let Some(Some((buffer, offset))) = bindings.vertex_buffers.get(slot) else {
            return false;
        };
        let last = match layout.step_mode {
            GlCustomVertexStepMode::Vertex => match vertices {
                Some((_, last)) => last,
                None => continue,
            },
            GlCustomVertexStepMode::Instance => instances.1,
        };
        let attribute_end = layout
            .attributes
            .iter()
            .map(|attribute| attribute.offset + get_vertex_format_size(attribute.format))
            .max()
            .unwrap_or(0);
        let end = offset + last as u64 * layout.stride + attribute_end;
        if end > buffer.object.size || end > i32::MAX as u64 {
            return false;
        }
    }
    return true;
}

// Attaches one mip level of one layer, cube face or depth slice of a texture as colour attachment 0
// of the framebuffer bound at `target`.
fn attach_gl_custom_texture_layer(
    gl: &glow::Context,
    target: u32,
    texture: NativeTexture,
    descriptor: &GlCustomTextureDescriptor,
    mip_level: u32,
    layer: u32,
) {
    // SAFETY: the caller binds a framebuffer it owns at `target` on the owning thread.
    unsafe {
        match descriptor.dimension {
            GlCustomTextureDimension::D2 => gl.framebuffer_texture_2d(
                target,
                glow::COLOR_ATTACHMENT0,
                glow::TEXTURE_2D,
                Some(texture),
                mip_level as i32,
            ),
            GlCustomTextureDimension::Cube => gl.framebuffer_texture_2d(
                target,
                glow::COLOR_ATTACHMENT0,
                glow::TEXTURE_CUBE_MAP_POSITIVE_X + layer,
                Some(texture),
                mip_level as i32,
            ),
            GlCustomTextureDimension::D2Array | GlCustomTextureDimension::D3 => gl
                .framebuffer_texture_layer(
                    target,
                    glow::COLOR_ATTACHMENT0,
                    Some(texture),
                    mip_level as i32,
                    layer as i32,
                ),
        }
    }
}

// Rebinds each uniform buffer, in ascending binding order, at its own offset plus range `index`'s
// dynamic offsets. Nothing changes when the batch has no dynamic offsets.
fn bind_gl_custom_dynamic_offsets(draw: &GlCustomDraw<'_>, dynamic_offsets: &[u32], index: usize) {
    if dynamic_offsets.is_empty() {
        return;
    }
    let uniforms = get_sorted_gl_custom_uniform_buffers(&draw.bindings);
    let gl = &get_gl_custom_draw_render_state(draw).gl;
    for (slot, (binding, buffer, offset, size)) in uniforms.iter().enumerate() {
        let offset = offset + dynamic_offsets[index * uniforms.len() + slot] as u64;
        // SAFETY: the buffer belongs to this context and the offset range was checked with the
        // batch; the uniform bindings are restored when the draw ends.
        unsafe {
            gl.bind_buffer_range(
                glow::UNIFORM_BUFFER,
                *binding,
                Some(buffer.object.buffer),
                offset as i32,
                *size as i32,
            );
        }
    }
}

// The bound vertex buffers are attached to the draw's own vertex array; `base_vertex` and
// `first_instance` are folded into the attribute offsets, since GL ES 3.0 has neither.
fn bind_gl_custom_vertex_input(
    draw: &mut GlCustomDraw<'_>,
    pipeline: &GlCustomRenderPipeline,
    base_vertex: i32,
    first_instance: u32,
) -> bool {
    let gl = get_gl_custom_draw_render_state(draw).gl.clone();
    let bindings = &mut draw.bindings;
    // SAFETY: the vertex array is owned by this draw and deleted when it ends; the array buffer
    // binding is saved once and restored then.
    unsafe {
        if bindings.saved_array_buffer.is_none() {
            bindings.saved_array_buffer = Some(gl.get_parameter_buffer(glow::ARRAY_BUFFER_BINDING));
        }
        let vertex_array = match bindings.vertex_array {
            Some(vertex_array) => vertex_array,
            None => {
                let Ok(vertex_array) = gl.create_vertex_array() else {
                    return false;
                };
                bindings.vertex_array = Some(vertex_array);
                vertex_array
            }
        };
        gl.bind_vertex_array(Some(vertex_array));
        // SAFETY: MAX_VERTEX_ATTRIBS bounds every location a pipeline accepts.
        let max_attributes = gl.get_parameter_i32(glow::MAX_VERTEX_ATTRIBS).max(0) as u32;
        for location in 0..max_attributes {
            gl.disable_vertex_attrib_array(location);
        }
        for (slot, layout) in pipeline.object.descriptor.vertex_buffers.iter().enumerate() {
            let Some(Some((buffer, offset))) = bindings.vertex_buffers.get(slot) else {
                return false;
            };
            let (shift, divisor) = match layout.step_mode {
                GlCustomVertexStepMode::Vertex => (base_vertex as i64, 0),
                GlCustomVertexStepMode::Instance => (first_instance as i64, 1),
            };
            let start = *offset as i64 + shift * layout.stride as i64;
            if start < 0 {
                return false;
            }
            gl.bind_buffer(glow::ARRAY_BUFFER, Some(buffer.object.buffer));
            for attribute in &layout.attributes {
                let (size, data_type, normalized, integer) =
                    get_vertex_format_values(attribute.format);
                let location = attribute.shader_location;
                let attribute_offset = (start + attribute.offset as i64) as i32;
                gl.enable_vertex_attrib_array(location);
                if integer {
                    gl.vertex_attrib_pointer_i32(
                        location,
                        size,
                        data_type,
                        layout.stride as i32,
                        attribute_offset,
                    );
                } else {
                    gl.vertex_attrib_pointer_f32(
                        location,
                        size,
                        data_type,
                        normalized,
                        layout.stride as i32,
                        attribute_offset,
                    );
                }
                gl.vertex_attrib_divisor(location, divisor);
            }
        }
    }
    return true;
}

// Whether `buffer` can be bound from `offset` as an index buffer of `format`.
pub(crate) fn can_bind_gl_custom_index_buffer(
    buffer: &GlCustomBuffer,
    format: GlCustomIndexFormat,
    offset: u64,
) -> bool {
    return buffer.object.usage & USAGE_INDEX != 0
        && offset.is_multiple_of(get_index_format_size(format))
        && offset < buffer.object.size;
}

// Whether a texture can be bound at `unit`.
pub(crate) fn can_bind_gl_custom_texture(limits: &GlCustomDrawLimits, unit: u32) -> bool {
    return unit < limits.max_texture_units;
}

// Whether `size` bytes of `buffer` from `offset` can be bound to uniform block binding `binding`.
pub(crate) fn can_bind_gl_custom_uniform_buffer(
    limits: &GlCustomDrawLimits,
    binding: u32,
    buffer: &GlCustomBuffer,
    offset: u64,
    size: u64,
) -> bool {
    return buffer.object.usage & USAGE_UNIFORM != 0
        && binding < limits.max_uniform_bindings
        && size != 0
        && offset.is_multiple_of(limits.uniform_offset_alignment)
        && offset
            .checked_add(size)
            .is_some_and(|end| end <= buffer.object.size);
}

// Whether `buffer` can be bound from `offset` at vertex buffer `slot`.
pub(crate) fn can_bind_gl_custom_vertex_buffer(
    limits: &GlCustomDrawLimits,
    slot: u32,
    buffer: &GlCustomBuffer,
    offset: u64,
) -> bool {
    return buffer.object.usage & USAGE_VERTEX != 0
        && slot < limits.max_vertex_attributes
        && offset.is_multiple_of(4)
        && offset < buffer.object.size;
}

// Whether the bound pipeline and vertex buffers cover a non-indexed draw. A draw of no vertices or
// instances is accepted and draws nothing.
pub(crate) fn can_draw_gl_custom(
    bindings: &GlCustomDrawBindings,
    vertex_count: u32,
    instance_count: u32,
    first_vertex: u32,
    first_instance: u32,
) -> bool {
    let Some(pipeline) = &bindings.pipeline else {
        return false;
    };
    if vertex_count == 0 || instance_count == 0 {
        return true;
    }
    let (Some(last_vertex), Some(last_instance)) = (
        first_vertex.checked_add(vertex_count - 1),
        first_instance.checked_add(instance_count - 1),
    ) else {
        return false;
    };
    return first_vertex <= i32::MAX as u32
        && vertex_count <= i32::MAX as u32
        && instance_count <= i32::MAX as u32
        && are_vertex_reads_in_range(
            bindings,
            pipeline,
            Some((first_vertex, last_vertex)),
            (first_instance, last_instance),
        );
}

// Whether the bound pipeline, index buffer and vertex buffers cover an indexed draw: every index
// read lies inside the index buffer and every vertex it selects inside the vertex buffers. A draw
// of no indices or instances is accepted and draws nothing.
pub(crate) fn can_draw_gl_custom_indexed(
    bindings: &GlCustomDrawBindings,
    index_count: u32,
    instance_count: u32,
    first_index: u32,
    base_vertex: i32,
    first_instance: u32,
) -> bool {
    let (Some(pipeline), Some((index_buffer, format, offset))) =
        (&bindings.pipeline, &bindings.index_buffer)
    else {
        return false;
    };
    if index_count == 0 || instance_count == 0 {
        return true;
    }
    let index_size = get_index_format_size(*format);
    let Some(last_instance) = first_instance.checked_add(instance_count - 1) else {
        return false;
    };
    let byte_start = offset + first_index as u64 * index_size;
    let byte_end = byte_start + index_count as u64 * index_size;
    if byte_end > index_buffer.object.size
        || byte_end > i32::MAX as u64
        || instance_count > i32::MAX as u32
    {
        return false;
    }
    let Some(shadow) = &index_buffer.object.shadow else {
        return false;
    };
    let (low, high) = {
        let bytes = shadow.borrow();
        let mut low = i64::MAX;
        let mut high = i64::MIN;
        for chunk in bytes[byte_start as usize..byte_end as usize].chunks_exact(index_size as usize)
        {
            let index = match format {
                GlCustomIndexFormat::Uint16 => u16::from_ne_bytes([chunk[0], chunk[1]]) as i64,
                GlCustomIndexFormat::Uint32 => {
                    u32::from_ne_bytes([chunk[0], chunk[1], chunk[2], chunk[3]]) as i64
                }
            };
            let vertex = index + base_vertex as i64;
            low = low.min(vertex);
            high = high.max(vertex);
        }
        (low, high)
    };
    if low < 0 || high > u32::MAX as i64 {
        return false;
    }
    return are_vertex_reads_in_range(
        bindings,
        pipeline,
        Some((low as u32, high as u32)),
        (first_instance, last_instance),
    );
}

// Whether every channel of a blend constant is finite.
pub(crate) fn can_set_gl_custom_blend_constant(
    red: f32,
    green: f32,
    blue: f32,
    alpha: f32,
) -> bool {
    return [red, green, blue, alpha]
        .iter()
        .all(|channel| channel.is_finite());
}

// Whether a pipeline may be set: one with a stencil test needs a caller stencil target.
pub(crate) fn can_set_gl_custom_pipeline(
    limits: &GlCustomDrawLimits,
    pipeline: &GlCustomRenderPipeline,
) -> bool {
    return limits.caller_stencil || !uses_gl_custom_stencil(&pipeline.object.descriptor);
}

// Whether a sampler's LOD clamps are valid: a finite, non-negative minimum and a maximum no lower
// than it, which may be infinite.
fn can_set_gl_custom_sampler_lod_clamps(min: f32, max: f32) -> bool {
    return min.is_finite() && min >= 0.0 && !max.is_nan() && max >= min;
}

// Whether a scissor rectangle from the target's top-left corner lies inside the target.
pub(crate) fn can_set_gl_custom_scissor_rect(
    limits: &GlCustomDrawLimits,
    x: u32,
    y: u32,
    width: u32,
    height: u32,
) -> bool {
    let Some((target_width, target_height)) = limits.target_size else {
        return false;
    };
    return x
        .checked_add(width)
        .is_some_and(|right| right <= target_width)
        && y.checked_add(height)
            .is_some_and(|bottom| bottom <= target_height);
}

// Whether a stencil reference may be set: only on a caller stencil target, and within 8 bits.
pub(crate) fn can_set_gl_custom_stencil_reference(
    limits: &GlCustomDrawLimits,
    reference: u32,
) -> bool {
    return limits.caller_stencil && reference <= 0xff;
}

// Whether a viewport has a finite positive size and a depth range inside 0..=1.
pub(crate) fn can_set_gl_custom_viewport(
    limits: &GlCustomDrawLimits,
    x: f32,
    y: f32,
    width: f32,
    height: f32,
    min_depth: f32,
    max_depth: f32,
) -> bool {
    return limits.target_size.is_some()
        && [x, y, width, height, min_depth, max_depth]
            .iter()
            .all(|value| value.is_finite())
        && width > 0.0
        && height > 0.0
        && (0.0..=1.0).contains(&min_depth)
        && (0.0..=1.0).contains(&max_depth)
        && min_depth <= max_depth;
}

// The IEEE half-precision bits nearest a float, ties to even; out-of-range values become infinity.
fn convert_f32_to_f16_bits(value: f32) -> u16 {
    let bits = value.to_bits();
    let sign = ((bits >> 16) & 0x8000) as u16;
    let exponent = ((bits >> 23) & 0xff) as i32;
    let mantissa = bits & 0x7f_ffff;
    if exponent == 0xff {
        return sign | 0x7c00 | if mantissa != 0 { 0x200 } else { 0 };
    }
    let half_exponent = exponent - 112;
    if half_exponent >= 0x1f {
        return sign | 0x7c00;
    }
    let (half, remainder, halfway) = if half_exponent <= 0 {
        if half_exponent < -10 {
            return sign;
        }
        let shift = (14 - half_exponent) as u32;
        let significand = mantissa | 0x80_0000;
        (
            significand >> shift,
            significand & ((1 << shift) - 1),
            1 << (shift - 1),
        )
    } else {
        (
            ((half_exponent as u32) << 10) | (mantissa >> 13),
            mantissa & 0x1fff,
            0x1000,
        )
    };
    let round_up = remainder > halfway || (remainder == halfway && half & 1 == 1);
    return sign | (half + u32::from(round_up)) as u16;
}

/// Copies a `width` x `height` x `depth_or_layers` region from `source` at (`source_x`,
/// `source_y`, `source_z`) of `source_mip` to `destination` at (`destination_x`, `destination_y`,
/// `destination_z`) of `destination_mip`, and returns true (TS `copyGlCustomTextureToTexture`).
/// Both textures are single-sampled colour textures of the same uncompressed format and both
/// regions lie inside their levels; `z` is the layer, cube face or depth slice. GL has no general
/// copy of compressed blocks, so a compressed texture is refused, as are a depth or stencil
/// texture and an empty region. The framebuffer bindings and scissor test it changes are restored,
/// so it may run between draws or inside a pass.
pub fn copy_gl_custom_texture_to_texture(
    state: &GlRenderState,
    source: &GlCustomTexture,
    source_mip: u32,
    source_x: u32,
    source_y: u32,
    source_z: u32,
    destination: &GlCustomTexture,
    destination_mip: u32,
    destination_x: u32,
    destination_y: u32,
    destination_z: u32,
    width: u32,
    height: u32,
    depth_or_layers: u32,
) -> bool {
    let extent = [width, height, depth_or_layers];
    let source_descriptor = source.object.descriptor;
    let (Some(source_name), Some(destination_name)) = (
        get_texture_object_name(&source.object),
        get_texture_object_name(&destination.object),
    ) else {
        return false;
    };
    if source_descriptor.format != destination.object.descriptor.format
        || get_texture_format_values(source_descriptor.format).is_none()
        || !is_gl_custom_texture_region_inside(
            &source.object,
            source_mip,
            [source_x, source_y, source_z],
            extent,
        )
        || !is_gl_custom_texture_region_inside(
            &destination.object,
            destination_mip,
            [destination_x, destination_y, destination_z],
            extent,
        )
    {
        return false;
    }
    let gl = &state.gl;
    // SAFETY: both framebuffers are created, used and deleted here on the owning thread; the
    // framebuffer bindings and the scissor test are restored.
    unsafe {
        let Ok(read) = gl.create_framebuffer() else {
            return false;
        };
        let Ok(draw) = gl.create_framebuffer() else {
            gl.delete_framebuffer(read);
            return false;
        };
        let previous_read = gl.get_parameter_framebuffer(glow::READ_FRAMEBUFFER_BINDING);
        let previous_draw = gl.get_parameter_framebuffer(glow::DRAW_FRAMEBUFFER_BINDING);
        let scissor = gl.is_enabled(glow::SCISSOR_TEST);
        gl.disable(glow::SCISSOR_TEST);
        gl.bind_framebuffer(glow::READ_FRAMEBUFFER, Some(read));
        gl.bind_framebuffer(glow::DRAW_FRAMEBUFFER, Some(draw));
        for layer in 0..depth_or_layers {
            attach_gl_custom_texture_layer(
                gl,
                glow::READ_FRAMEBUFFER,
                source_name,
                &source.object.descriptor,
                source_mip,
                source_z + layer,
            );
            attach_gl_custom_texture_layer(
                gl,
                glow::DRAW_FRAMEBUFFER,
                destination_name,
                &destination.object.descriptor,
                destination_mip,
                destination_z + layer,
            );
            gl.blit_framebuffer(
                source_x as i32,
                source_y as i32,
                (source_x + width) as i32,
                (source_y + height) as i32,
                destination_x as i32,
                destination_y as i32,
                (destination_x + width) as i32,
                (destination_y + height) as i32,
                glow::COLOR_BUFFER_BIT,
                glow::NEAREST,
            );
        }
        gl.bind_framebuffer(glow::READ_FRAMEBUFFER, previous_read);
        gl.bind_framebuffer(glow::DRAW_FRAMEBUFFER, previous_draw);
        if scissor {
            gl.enable(glow::SCISSOR_TEST);
        }
        gl.delete_framebuffer(read);
        gl.delete_framebuffer(draw);
    }
    return true;
}

/// Releases the caller's hold on a buffer; GL deletes it once no draw still binds it.
pub fn destroy_gl_custom_buffer(buffer: GlCustomBuffer) {
    drop(buffer);
}

/// Releases the caller's hold on a pipeline.
pub fn destroy_gl_custom_render_pipeline(pipeline: GlCustomRenderPipeline) {
    drop(pipeline);
}

/// Releases the caller's hold on a sampler; GL deletes it once no draw still binds it.
pub fn destroy_gl_custom_sampler(sampler: GlCustomSampler) {
    drop(sampler);
}

/// Releases the caller's hold on a program; GL deletes it once no pipeline still holds it.
pub fn destroy_gl_custom_shader_program(program: GlCustomShaderProgram) {
    drop(program);
}

/// Releases the caller's hold on a texture; GL deletes it once no view still holds it.
pub fn destroy_gl_custom_texture(texture: GlCustomTexture) {
    drop(texture);
}

/// Releases a view; the texture it views stays alive while anything else holds it.
pub fn destroy_gl_custom_texture_view(view: GlCustomTextureView) {
    drop(view);
}

/// Draws `vertex_count` vertices of `instance_count` instances with the bound pipeline. Every
/// vertex buffer the pipeline declares must be bound, and every vertex and instance read must lie
/// inside its buffer. Returns false and draws nothing otherwise.
pub fn draw_gl_custom(
    draw: &mut GlCustomDraw<'_>,
    vertex_count: u32,
    instance_count: u32,
    first_vertex: u32,
    first_instance: u32,
) -> bool {
    if !can_draw_gl_custom(
        &draw.bindings,
        vertex_count,
        instance_count,
        first_vertex,
        first_instance,
    ) {
        return false;
    }
    return issue_gl_custom_draw(
        draw,
        GlCustomDrawRange {
            first_instance,
            first_vertex,
            instance_count,
            vertex_count,
        },
    );
}

/// Draws every range of `ranges` with the bound state and returns true (TS `drawGlCustomBatch`).
/// The bound state is checked once for the batch and each range exactly as `draw_gl_custom` checks
/// it; any refused range refuses the whole batch, which then draws nothing. `dynamic_offsets` is
/// empty, or holds one offset per bound uniform buffer (in ascending binding order) for every
/// range: before range i draws, each uniform buffer is rebound at its own offset plus that range's
/// dynamic offset, which keeps the offset alignment and the range inside the buffer. After the
/// batch the uniform buffers stay bound at the last range's offsets. An empty batch draws nothing
/// and returns true; `explain_gl_custom_draw_batch` names the first refused range.
// flight-lint: allow(conform-array) D17 borrowed slices are the native zero-copy analogue of the source range array and Uint32Array offsets
pub fn draw_gl_custom_batch(
    draw: &mut GlCustomDraw<'_>,
    ranges: &[GlCustomDrawRange],
    dynamic_offsets: &[u32],
) -> bool {
    let limits = get_gl_custom_draw_limits(draw);
    if find_refused_gl_custom_draw(&draw.bindings, &limits, ranges, dynamic_offsets).is_some() {
        return false;
    }
    for (index, range) in ranges.iter().enumerate() {
        bind_gl_custom_dynamic_offsets(draw, dynamic_offsets, index);
        issue_gl_custom_draw(draw, *range);
    }
    return true;
}

/// Draws `index_count` indices from the bound index buffer, each offset by `base_vertex`, of
/// `instance_count` instances. Every index read must lie inside the index buffer and every
/// vertex it selects inside the vertex buffers. Returns false and draws nothing otherwise.
pub fn draw_gl_custom_indexed(
    draw: &mut GlCustomDraw<'_>,
    index_count: u32,
    instance_count: u32,
    first_index: u32,
    base_vertex: i32,
    first_instance: u32,
) -> bool {
    if !can_draw_gl_custom_indexed(
        &draw.bindings,
        index_count,
        instance_count,
        first_index,
        base_vertex,
        first_instance,
    ) {
        return false;
    }
    return issue_gl_custom_indexed_draw(
        draw,
        GlCustomIndexedDrawRange {
            base_vertex,
            first_index,
            first_instance,
            index_count,
            instance_count,
        },
    );
}

/// Draws every indexed range of `ranges` with the bound state and returns true (TS
/// `drawGlCustomIndexedBatch`). The bound state is checked once for the batch and each range
/// exactly as `draw_gl_custom_indexed` checks it, including the vertices its indices read; any
/// refused range refuses the whole batch, which then draws nothing. `dynamic_offsets` follows
/// `draw_gl_custom_batch`. An empty batch draws nothing and returns true;
/// `explain_gl_custom_indexed_draw_batch` names the first refused range.
// flight-lint: allow(conform-array) D17 borrowed slices are the native zero-copy analogue of the source range array and Uint32Array offsets
pub fn draw_gl_custom_indexed_batch(
    draw: &mut GlCustomDraw<'_>,
    ranges: &[GlCustomIndexedDrawRange],
    dynamic_offsets: &[u32],
) -> bool {
    let limits = get_gl_custom_draw_limits(draw);
    if find_refused_gl_custom_indexed_draw(&draw.bindings, &limits, ranges, dynamic_offsets)
        .is_some()
    {
        return false;
    }
    for (index, range) in ranges.iter().enumerate() {
        bind_gl_custom_dynamic_offsets(draw, dynamic_offsets, index);
        issue_gl_custom_indexed_draw(draw, *range);
    }
    return true;
}

// A context that is already gone has released every name, so nothing is queued for it.
fn enqueue_gl_custom_deletion(delete_queue: &GlDeleteQueue, deletion: GlDeletion) {
    if delete_queue.1.load(std::sync::atomic::Ordering::Acquire) {
        delete_queue.0.lock().unwrap().push(deletion);
    }
}

/// Explains a batch `draw_gl_custom_batch` would refuse (TS `explainGlCustomDrawBatch`): the index
/// of the first refused range, or -1 when the batch draws. A refusal of the whole batch (no
/// pipeline, a vertex buffer the pipeline reads left unbound, or a dynamic offset count that does
/// not match) names range 0.
// flight-lint: allow(conform-array) D17 borrowed slices are the native zero-copy analogue of the source range array and Uint32Array offsets
pub fn explain_gl_custom_draw_batch(
    draw: &GlCustomDraw<'_>,
    ranges: &[GlCustomDrawRange],
    dynamic_offsets: &[u32],
) -> i64 {
    let limits = get_gl_custom_draw_limits(draw);
    return find_refused_gl_custom_draw(&draw.bindings, &limits, ranges, dynamic_offsets)
        .map_or(-1, |index| index as i64);
}

/// Explains a batch `draw_gl_custom_indexed_batch` would refuse (TS
/// `explainGlCustomIndexedDrawBatch`): the index of the first refused range, or -1 when the batch
/// draws. A refusal of the whole batch, including a missing index buffer, names range 0.
// flight-lint: allow(conform-array) D17 borrowed slices are the native zero-copy analogue of the source range array and Uint32Array offsets
pub fn explain_gl_custom_indexed_draw_batch(
    draw: &GlCustomDraw<'_>,
    ranges: &[GlCustomIndexedDrawRange],
    dynamic_offsets: &[u32],
) -> i64 {
    let limits = get_gl_custom_draw_limits(draw);
    return find_refused_gl_custom_indexed_draw(&draw.bindings, &limits, ranges, dynamic_offsets)
        .map_or(-1, |index| index as i64);
}

/// Explains whether a sampler accepts `bias` (TS `explainGlCustomSamplerLodBias`): "available" for
/// zero, "unsupported" for any other finite value, since samplers have no LOD bias on WebGL 2 or
/// WebGPU (shift the LOD clamps, or sample with an explicit bias in the shader), and "invalid" for a
/// non-finite one.
pub fn explain_gl_custom_sampler_lod_bias(bias: f32) -> String {
    let explanation = if !bias.is_finite() {
        "invalid"
    } else if bias == 0.0 {
        "available"
    } else {
        "unsupported"
    };
    return explanation.to_owned();
}

pub fn explain_gl_custom_shader_program(
    state: &GlRenderState,
    vertex_source: &str,
    fragment_source: &str,
) -> Option<String> {
    return match create_gl_program(
        &state.gl,
        vertex_source,
        fragment_source,
        Some("custom draw"),
    ) {
        Ok(program) => {
            // SAFETY: the probe program belongs to this call alone.
            unsafe { state.gl.delete_program(program) };
            None
        }
        Err(error) => Some(error),
    };
}

/// Why [`create_gl_custom_shader_program`] refuses these sources: the compile or link log, or
/// `None` when they build.
/// Explains whether `create_gl_custom_texture` would create `descriptor` on `state`'s context
/// (TS `explainGlCustomTexture`): the first rule it breaks, and the compression family a missing
/// compressed format needs.
pub fn explain_gl_custom_texture(
    state: &GlRenderState,
    descriptor: &GlCustomTextureDescriptor,
) -> GlCustomTextureExplanation {
    let explain = |status| GlCustomTextureExplanation {
        missing_compression: GlCustomTextureCompression::None,
        status,
    };
    // SAFETY: limit query on the owning thread.
    let max_size = unsafe { state.gl.get_parameter_i32(glow::MAX_TEXTURE_SIZE).max(0) as u32 };
    let layers = descriptor.depth_or_array_layers;
    let valid_shape = match descriptor.dimension {
        GlCustomTextureDimension::D2 => layers == 1,
        GlCustomTextureDimension::D2Array => layers >= 1,
        GlCustomTextureDimension::Cube => layers == 6 && descriptor.width == descriptor.height,
        GlCustomTextureDimension::D3 => layers >= 1,
    };
    if !valid_shape || layers > i32::MAX as u32 {
        return explain(GlCustomTextureStatus::InvalidShape);
    }
    if descriptor.width == 0
        || descriptor.height == 0
        || descriptor.width > max_size
        || descriptor.height > max_size
    {
        return explain(GlCustomTextureStatus::InvalidExtent);
    }
    let largest = match descriptor.dimension {
        GlCustomTextureDimension::D3 => descriptor.width.max(descriptor.height).max(layers),
        _ => descriptor.width.max(descriptor.height),
    };
    if descriptor.mip_level_count == 0 || descriptor.mip_level_count > 32 - largest.leading_zeros()
    {
        return explain(GlCustomTextureStatus::InvalidMipLevelCount);
    }
    if get_depth_stencil_format_values(descriptor.format).is_some() {
        return explain(GlCustomTextureStatus::AttachmentOnlyFormat);
    }
    let Some((block_width, block_height, _)) = get_texture_format_block(descriptor.format) else {
        return explain(GlCustomTextureStatus::Creatable);
    };
    if descriptor.dimension == GlCustomTextureDimension::D3 {
        return explain(GlCustomTextureStatus::CompressedDimension);
    }
    if descriptor.width % block_width != 0 || descriptor.height % block_height != 0 {
        return explain(GlCustomTextureStatus::UnalignedCompressedExtent);
    }
    if get_compressed_texture_internal_format(&state.gl, descriptor.format).is_none() {
        return GlCustomTextureExplanation {
            missing_compression: get_texture_format_compression(descriptor.format),
            status: GlCustomTextureStatus::MissingCompression,
        };
    }
    return explain(GlCustomTextureStatus::Creatable);
}

// The first refused range of a non-indexed batch, or None when it draws.
pub(crate) fn find_refused_gl_custom_draw(
    bindings: &GlCustomDrawBindings,
    limits: &GlCustomDrawLimits,
    ranges: &[GlCustomDrawRange],
    dynamic_offsets: &[u32],
) -> Option<usize> {
    return find_refused_gl_custom_draw_range(
        bindings,
        limits,
        ranges.len(),
        dynamic_offsets,
        false,
        |index| {
            let range = ranges[index];
            return can_draw_gl_custom(
                bindings,
                range.vertex_count,
                range.instance_count,
                range.first_vertex,
                range.first_instance,
            );
        },
    );
}

// Checks a batch: the bound state once, then each range's dynamic offsets and `can_draw` in order.
// A refusal of the whole batch names range 0.
fn find_refused_gl_custom_draw_range(
    bindings: &GlCustomDrawBindings,
    limits: &GlCustomDrawLimits,
    count: usize,
    dynamic_offsets: &[u32],
    indexed: bool,
    can_draw: impl Fn(usize) -> bool,
) -> Option<usize> {
    if count == 0 {
        return None;
    }
    let uniforms = get_sorted_gl_custom_uniform_buffers(bindings);
    let state_bound = bindings.pipeline.as_ref().is_some_and(|pipeline| {
        (0..pipeline.object.descriptor.vertex_buffers.len())
            .all(|slot| matches!(bindings.vertex_buffers.get(slot), Some(Some(_))))
    }) && (!indexed || bindings.index_buffer.is_some());
    if !state_bound
        || (!dynamic_offsets.is_empty() && dynamic_offsets.len() != count * uniforms.len())
    {
        return Some(0);
    }
    return (0..count).find(|index| {
        let offsets_fit = dynamic_offsets.is_empty()
            || uniforms
                .iter()
                .enumerate()
                .all(|(slot, (_, buffer, offset, size))| {
                    let offset = offset + dynamic_offsets[index * uniforms.len() + slot] as u64;
                    return offset.is_multiple_of(limits.uniform_offset_alignment)
                        && offset <= i32::MAX as u64
                        && offset
                            .checked_add(*size)
                            .is_some_and(|end| end <= buffer.object.size);
                });
        return !offsets_fit || !can_draw(*index);
    });
}

// The first refused range of an indexed batch, or None when it draws.
pub(crate) fn find_refused_gl_custom_indexed_draw(
    bindings: &GlCustomDrawBindings,
    limits: &GlCustomDrawLimits,
    ranges: &[GlCustomIndexedDrawRange],
    dynamic_offsets: &[u32],
) -> Option<usize> {
    return find_refused_gl_custom_draw_range(
        bindings,
        limits,
        ranges.len(),
        dynamic_offsets,
        true,
        |index| {
            let range = ranges[index];
            return can_draw_gl_custom_indexed(
                bindings,
                range.index_count,
                range.instance_count,
                range.first_index,
                range.base_vertex,
                range.first_instance,
            );
        },
    );
}

/// Renders mip levels 1 and up of every layer from level 0. The texture must have its full chain
/// and a filterable, renderable format (Rgba32Float is neither).
pub fn generate_gl_custom_texture_mipmaps(
    state: &GlRenderState,
    texture: &GlCustomTexture,
) -> bool {
    let descriptor = texture.object.descriptor;
    let Some(name) = get_texture_object_name(&texture.object) else {
        return false;
    };
    let largest = match descriptor.dimension {
        GlCustomTextureDimension::D3 => descriptor
            .width
            .max(descriptor.height)
            .max(descriptor.depth_or_array_layers),
        _ => descriptor.width.max(descriptor.height),
    };
    if descriptor.mip_level_count == 1 {
        return true;
    }
    if descriptor.mip_level_count != 32 - largest.leading_zeros()
        || descriptor.format == GlCustomTextureFormat::Rgba32Float
        || get_texture_format_block(descriptor.format).is_some()
    {
        return false;
    }
    let gl = &state.gl;
    let target = get_texture_target(descriptor.dimension);
    // SAFETY: the texture belongs to this context; the target's previous binding is restored.
    unsafe {
        let previous = gl.get_parameter_texture(get_texture_binding_query(descriptor.dimension));
        gl.bind_texture(target, Some(name));
        gl.tex_parameter_i32(target, glow::TEXTURE_BASE_LEVEL, 0);
        gl.tex_parameter_i32(
            target,
            glow::TEXTURE_MAX_LEVEL,
            descriptor.mip_level_count as i32 - 1,
        );
        gl.generate_mipmap(target);
        gl.bind_texture(target, previous);
    }
    return true;
}

fn get_address_mode_value(mode: GlCustomAddressMode) -> u32 {
    return match mode {
        GlCustomAddressMode::ClampToEdge => glow::CLAMP_TO_EDGE,
        GlCustomAddressMode::Repeat => glow::REPEAT,
        GlCustomAddressMode::MirrorRepeat => glow::MIRRORED_REPEAT,
    };
}

fn get_blend_factor_value(factor: GlCustomBlendFactor) -> u32 {
    return match factor {
        GlCustomBlendFactor::Zero => glow::ZERO,
        GlCustomBlendFactor::One => glow::ONE,
        GlCustomBlendFactor::Src => glow::SRC_COLOR,
        GlCustomBlendFactor::OneMinusSrc => glow::ONE_MINUS_SRC_COLOR,
        GlCustomBlendFactor::SrcAlpha => glow::SRC_ALPHA,
        GlCustomBlendFactor::OneMinusSrcAlpha => glow::ONE_MINUS_SRC_ALPHA,
        GlCustomBlendFactor::Dst => glow::DST_COLOR,
        GlCustomBlendFactor::OneMinusDst => glow::ONE_MINUS_DST_COLOR,
        GlCustomBlendFactor::DstAlpha => glow::DST_ALPHA,
        GlCustomBlendFactor::OneMinusDstAlpha => glow::ONE_MINUS_DST_ALPHA,
        GlCustomBlendFactor::SrcAlphaSaturated => glow::SRC_ALPHA_SATURATE,
        GlCustomBlendFactor::Constant => glow::CONSTANT_COLOR,
        GlCustomBlendFactor::OneMinusConstant => glow::ONE_MINUS_CONSTANT_COLOR,
    };
}

fn get_blend_operation_value(operation: GlCustomBlendOperation) -> u32 {
    return match operation {
        GlCustomBlendOperation::Add => glow::FUNC_ADD,
        GlCustomBlendOperation::Subtract => glow::FUNC_SUBTRACT,
        GlCustomBlendOperation::ReverseSubtract => glow::FUNC_REVERSE_SUBTRACT,
        GlCustomBlendOperation::Min => glow::MIN,
        GlCustomBlendOperation::Max => glow::MAX,
    };
}

fn get_compare_value(compare: GlCustomCompareFunction) -> u32 {
    return match compare {
        GlCustomCompareFunction::Always => glow::ALWAYS,
        GlCustomCompareFunction::Less => glow::LESS,
        GlCustomCompareFunction::LessEqual => glow::LEQUAL,
        GlCustomCompareFunction::Greater => glow::GREATER,
        GlCustomCompareFunction::GreaterEqual => glow::GEQUAL,
        GlCustomCompareFunction::Equal => glow::EQUAL,
        GlCustomCompareFunction::NotEqual => glow::NOTEQUAL,
        GlCustomCompareFunction::Never => glow::NEVER,
    };
}

// The GL internal format of a block-compressed texture format when the context reports its
// compression family; None for an uncompressed format or a missing family.
fn get_compressed_texture_internal_format(
    gl: &glow::Context,
    format: GlCustomTextureFormat,
) -> Option<u32> {
    let (container, astc_srgb) = get_texture_container_format(format)?;
    let value = if astc_srgb {
        get_gl_astc_srgb_format(gl, container)
    } else {
        get_gl_compressed_texture_format(gl, container)
    };
    return u32::try_from(value).ok();
}

fn get_delete_queue(state: &GlRenderState) -> GlDeleteQueue {
    return state
        .context_state
        .runtime_state
        .borrow()
        .delete_queue
        .clone();
}

// (internal format, whether it holds stencil) of a depth or stencil format; None for a colour one.
fn get_depth_stencil_format_values(format: GlCustomTextureFormat) -> Option<(u32, bool)> {
    return match format {
        GlCustomTextureFormat::Depth16Unorm => Some((glow::DEPTH_COMPONENT16, false)),
        GlCustomTextureFormat::Depth24Plus => Some((glow::DEPTH_COMPONENT24, false)),
        GlCustomTextureFormat::Depth24PlusStencil8 => Some((glow::DEPTH24_STENCIL8, true)),
        GlCustomTextureFormat::Depth32Float => Some((glow::DEPTH_COMPONENT32F, false)),
        GlCustomTextureFormat::Depth32FloatStencil8 => Some((glow::DEPTH32F_STENCIL8, true)),
        GlCustomTextureFormat::Stencil8 => Some((glow::STENCIL_INDEX8, true)),
        _ => None,
    };
}

fn get_filter_value(filter: GlCustomFilterMode) -> u32 {
    return match filter {
        GlCustomFilterMode::Nearest => glow::NEAREST,
        GlCustomFilterMode::Linear => glow::LINEAR,
    };
}

pub(crate) fn get_gl_custom_draw_limits(draw: &GlCustomDraw<'_>) -> GlCustomDrawLimits {
    let state = get_gl_custom_draw_render_state(draw);
    let gl = &state.gl;
    let runtime = state.gl_runtime.borrow();
    let target_size = runtime
        .current_target
        .as_ref()
        .map(|target| (target.width, target.height));
    let caller_stencil = runtime
        .current_target
        .as_ref()
        .is_some_and(|target| target.caller_stencil)
        && runtime.current_mask_depth == 0;
    // SAFETY: limit queries run on the draw's owning thread.
    unsafe {
        return GlCustomDrawLimits {
            caller_stencil,
            max_texture_units: gl
                .get_parameter_i32(glow::MAX_COMBINED_TEXTURE_IMAGE_UNITS)
                .max(0) as u32,
            max_uniform_bindings: gl
                .get_parameter_i32(glow::MAX_UNIFORM_BUFFER_BINDINGS)
                .max(0) as u32,
            max_vertex_attributes: gl.get_parameter_i32(glow::MAX_VERTEX_ATTRIBS).max(0) as u32,
            target_size,
            uniform_offset_alignment: gl
                .get_parameter_i32(glow::UNIFORM_BUFFER_OFFSET_ALIGNMENT)
                .max(1) as u64,
        };
    }
}

/// The descriptor a texture was created with.
pub fn get_gl_custom_texture_descriptor(texture: &GlCustomTexture) -> GlCustomTextureDescriptor {
    return texture.object.descriptor;
}

// The extent of a texture's mip level: width, height, and layers or (for 3D) depth.
fn get_gl_custom_texture_level_extent(
    descriptor: &GlCustomTextureDescriptor,
    mip_level: u32,
) -> [u32; 3] {
    return [
        (descriptor.width >> mip_level).max(1),
        (descriptor.height >> mip_level).max(1),
        match descriptor.dimension {
            GlCustomTextureDimension::D3 => (descriptor.depth_or_array_layers >> mip_level).max(1),
            _ => descriptor.depth_or_array_layers,
        },
    ];
}

/// The sample count a texture was created with: 1, or 4 for a multisampled attachment texture.
pub fn get_gl_custom_texture_sample_count(texture: &GlCustomTexture) -> u32 {
    return texture.object.sample_count;
}

fn get_index_format_size(format: GlCustomIndexFormat) -> u64 {
    return match format {
        GlCustomIndexFormat::Uint16 => 2,
        GlCustomIndexFormat::Uint32 => 4,
    };
}

// The bound uniform buffers in ascending binding order, the order dynamic offsets follow.
fn get_sorted_gl_custom_uniform_buffers(
    bindings: &GlCustomDrawBindings,
) -> Vec<(u32, GlCustomBuffer, u64, u64)> {
    let mut uniforms = bindings.uniform_buffers.clone();
    uniforms.sort_by_key(|(binding, _, _, _)| *binding);
    return uniforms;
}

fn get_stencil_operation_value(operation: GlCustomStencilOperation) -> u32 {
    return match operation {
        GlCustomStencilOperation::Keep => glow::KEEP,
        GlCustomStencilOperation::Zero => glow::ZERO,
        GlCustomStencilOperation::Replace => glow::REPLACE,
        GlCustomStencilOperation::Invert => glow::INVERT,
        GlCustomStencilOperation::IncrementClamp => glow::INCR,
        GlCustomStencilOperation::DecrementClamp => glow::DECR,
        GlCustomStencilOperation::IncrementWrap => glow::INCR_WRAP,
        GlCustomStencilOperation::DecrementWrap => glow::DECR_WRAP,
    };
}

fn get_texture_binding_query(dimension: GlCustomTextureDimension) -> u32 {
    return match dimension {
        GlCustomTextureDimension::D2 => glow::TEXTURE_BINDING_2D,
        GlCustomTextureDimension::D2Array => glow::TEXTURE_BINDING_2D_ARRAY,
        GlCustomTextureDimension::Cube => glow::TEXTURE_BINDING_CUBE_MAP,
        GlCustomTextureDimension::D3 => glow::TEXTURE_BINDING_3D,
    };
}

// The texture container format a block-compressed format uploads as, and whether it is the sRGB
// form of an ASTC block, which the container formats do not distinguish.
fn get_texture_container_format(
    format: GlCustomTextureFormat,
) -> Option<(TextureContainerFormat, bool)> {
    return match format {
        GlCustomTextureFormat::Bc1RgbaUnorm => Some((TextureContainerFormat::Bc1, false)),
        GlCustomTextureFormat::Bc1RgbaUnormSrgb => Some((TextureContainerFormat::Bc1Srgb, false)),
        GlCustomTextureFormat::Bc2RgbaUnorm => Some((TextureContainerFormat::Bc2, false)),
        GlCustomTextureFormat::Bc2RgbaUnormSrgb => Some((TextureContainerFormat::Bc2Srgb, false)),
        GlCustomTextureFormat::Bc3RgbaUnorm => Some((TextureContainerFormat::Bc3, false)),
        GlCustomTextureFormat::Bc3RgbaUnormSrgb => Some((TextureContainerFormat::Bc3Srgb, false)),
        GlCustomTextureFormat::Bc4RUnorm => Some((TextureContainerFormat::Bc4, false)),
        GlCustomTextureFormat::Bc4RSnorm => Some((TextureContainerFormat::Bc4Snorm, false)),
        GlCustomTextureFormat::Bc5RgUnorm => Some((TextureContainerFormat::Bc5, false)),
        GlCustomTextureFormat::Bc5RgSnorm => Some((TextureContainerFormat::Bc5Snorm, false)),
        GlCustomTextureFormat::Bc6hRgbUfloat => Some((TextureContainerFormat::Bc6hUfloat, false)),
        GlCustomTextureFormat::Bc6hRgbFloat => Some((TextureContainerFormat::Bc6hSfloat, false)),
        GlCustomTextureFormat::Bc7RgbaUnorm => Some((TextureContainerFormat::Bc7, false)),
        GlCustomTextureFormat::Bc7RgbaUnormSrgb => Some((TextureContainerFormat::Bc7Srgb, false)),
        GlCustomTextureFormat::Etc2Rgb8Unorm => Some((TextureContainerFormat::Etc2Rgb, false)),
        GlCustomTextureFormat::Etc2Rgb8UnormSrgb => {
            Some((TextureContainerFormat::Etc2RgbSrgb, false))
        }
        GlCustomTextureFormat::Etc2Rgb8A1Unorm => Some((TextureContainerFormat::Etc2RgbA1, false)),
        GlCustomTextureFormat::Etc2Rgb8A1UnormSrgb => {
            Some((TextureContainerFormat::Etc2RgbA1Srgb, false))
        }
        GlCustomTextureFormat::Etc2Rgba8Unorm => Some((TextureContainerFormat::Etc2Rgba, false)),
        GlCustomTextureFormat::Etc2Rgba8UnormSrgb => {
            Some((TextureContainerFormat::Etc2RgbaSrgb, false))
        }
        GlCustomTextureFormat::EacR11Unorm => Some((TextureContainerFormat::EacR11, false)),
        GlCustomTextureFormat::EacR11Snorm => Some((TextureContainerFormat::EacR11Snorm, false)),
        GlCustomTextureFormat::EacRg11Unorm => Some((TextureContainerFormat::EacRg11, false)),
        GlCustomTextureFormat::EacRg11Snorm => Some((TextureContainerFormat::EacRg11Snorm, false)),
        GlCustomTextureFormat::Astc4x4Unorm => Some((TextureContainerFormat::Astc4x4, false)),
        GlCustomTextureFormat::Astc4x4UnormSrgb => Some((TextureContainerFormat::Astc4x4, true)),
        GlCustomTextureFormat::Astc5x4Unorm => Some((TextureContainerFormat::Astc5x4, false)),
        GlCustomTextureFormat::Astc5x4UnormSrgb => Some((TextureContainerFormat::Astc5x4, true)),
        GlCustomTextureFormat::Astc5x5Unorm => Some((TextureContainerFormat::Astc5x5, false)),
        GlCustomTextureFormat::Astc5x5UnormSrgb => Some((TextureContainerFormat::Astc5x5, true)),
        GlCustomTextureFormat::Astc6x5Unorm => Some((TextureContainerFormat::Astc6x5, false)),
        GlCustomTextureFormat::Astc6x5UnormSrgb => Some((TextureContainerFormat::Astc6x5, true)),
        GlCustomTextureFormat::Astc6x6Unorm => Some((TextureContainerFormat::Astc6x6, false)),
        GlCustomTextureFormat::Astc6x6UnormSrgb => Some((TextureContainerFormat::Astc6x6, true)),
        GlCustomTextureFormat::Astc8x5Unorm => Some((TextureContainerFormat::Astc8x5, false)),
        GlCustomTextureFormat::Astc8x5UnormSrgb => Some((TextureContainerFormat::Astc8x5, true)),
        GlCustomTextureFormat::Astc8x6Unorm => Some((TextureContainerFormat::Astc8x6, false)),
        GlCustomTextureFormat::Astc8x6UnormSrgb => Some((TextureContainerFormat::Astc8x6, true)),
        GlCustomTextureFormat::Astc8x8Unorm => Some((TextureContainerFormat::Astc8x8, false)),
        GlCustomTextureFormat::Astc8x8UnormSrgb => Some((TextureContainerFormat::Astc8x8, true)),
        GlCustomTextureFormat::Astc10x5Unorm => Some((TextureContainerFormat::Astc10x5, false)),
        GlCustomTextureFormat::Astc10x5UnormSrgb => Some((TextureContainerFormat::Astc10x5, true)),
        GlCustomTextureFormat::Astc10x6Unorm => Some((TextureContainerFormat::Astc10x6, false)),
        GlCustomTextureFormat::Astc10x6UnormSrgb => Some((TextureContainerFormat::Astc10x6, true)),
        GlCustomTextureFormat::Astc10x8Unorm => Some((TextureContainerFormat::Astc10x8, false)),
        GlCustomTextureFormat::Astc10x8UnormSrgb => Some((TextureContainerFormat::Astc10x8, true)),
        GlCustomTextureFormat::Astc10x10Unorm => Some((TextureContainerFormat::Astc10x10, false)),
        GlCustomTextureFormat::Astc10x10UnormSrgb => {
            Some((TextureContainerFormat::Astc10x10, true))
        }
        GlCustomTextureFormat::Astc12x10Unorm => Some((TextureContainerFormat::Astc12x10, false)),
        GlCustomTextureFormat::Astc12x10UnormSrgb => {
            Some((TextureContainerFormat::Astc12x10, true))
        }
        GlCustomTextureFormat::Astc12x12Unorm => Some((TextureContainerFormat::Astc12x12, false)),
        GlCustomTextureFormat::Astc12x12UnormSrgb => {
            Some((TextureContainerFormat::Astc12x12, true))
        }
        _ => None,
    };
}

// The block width, height and byte size of a block-compressed format; None for an uncompressed one.
fn get_texture_format_block(format: GlCustomTextureFormat) -> Option<(u32, u32, u64)> {
    return match format {
        GlCustomTextureFormat::Bc1RgbaUnorm => Some((4, 4, 8)),
        GlCustomTextureFormat::Bc1RgbaUnormSrgb => Some((4, 4, 8)),
        GlCustomTextureFormat::Bc2RgbaUnorm => Some((4, 4, 16)),
        GlCustomTextureFormat::Bc2RgbaUnormSrgb => Some((4, 4, 16)),
        GlCustomTextureFormat::Bc3RgbaUnorm => Some((4, 4, 16)),
        GlCustomTextureFormat::Bc3RgbaUnormSrgb => Some((4, 4, 16)),
        GlCustomTextureFormat::Bc4RUnorm => Some((4, 4, 8)),
        GlCustomTextureFormat::Bc4RSnorm => Some((4, 4, 8)),
        GlCustomTextureFormat::Bc5RgUnorm => Some((4, 4, 16)),
        GlCustomTextureFormat::Bc5RgSnorm => Some((4, 4, 16)),
        GlCustomTextureFormat::Bc6hRgbUfloat => Some((4, 4, 16)),
        GlCustomTextureFormat::Bc6hRgbFloat => Some((4, 4, 16)),
        GlCustomTextureFormat::Bc7RgbaUnorm => Some((4, 4, 16)),
        GlCustomTextureFormat::Bc7RgbaUnormSrgb => Some((4, 4, 16)),
        GlCustomTextureFormat::Etc2Rgb8Unorm => Some((4, 4, 8)),
        GlCustomTextureFormat::Etc2Rgb8UnormSrgb => Some((4, 4, 8)),
        GlCustomTextureFormat::Etc2Rgb8A1Unorm => Some((4, 4, 8)),
        GlCustomTextureFormat::Etc2Rgb8A1UnormSrgb => Some((4, 4, 8)),
        GlCustomTextureFormat::Etc2Rgba8Unorm => Some((4, 4, 16)),
        GlCustomTextureFormat::Etc2Rgba8UnormSrgb => Some((4, 4, 16)),
        GlCustomTextureFormat::EacR11Unorm => Some((4, 4, 8)),
        GlCustomTextureFormat::EacR11Snorm => Some((4, 4, 8)),
        GlCustomTextureFormat::EacRg11Unorm => Some((4, 4, 16)),
        GlCustomTextureFormat::EacRg11Snorm => Some((4, 4, 16)),
        GlCustomTextureFormat::Astc4x4Unorm => Some((4, 4, 16)),
        GlCustomTextureFormat::Astc4x4UnormSrgb => Some((4, 4, 16)),
        GlCustomTextureFormat::Astc5x4Unorm => Some((5, 4, 16)),
        GlCustomTextureFormat::Astc5x4UnormSrgb => Some((5, 4, 16)),
        GlCustomTextureFormat::Astc5x5Unorm => Some((5, 5, 16)),
        GlCustomTextureFormat::Astc5x5UnormSrgb => Some((5, 5, 16)),
        GlCustomTextureFormat::Astc6x5Unorm => Some((6, 5, 16)),
        GlCustomTextureFormat::Astc6x5UnormSrgb => Some((6, 5, 16)),
        GlCustomTextureFormat::Astc6x6Unorm => Some((6, 6, 16)),
        GlCustomTextureFormat::Astc6x6UnormSrgb => Some((6, 6, 16)),
        GlCustomTextureFormat::Astc8x5Unorm => Some((8, 5, 16)),
        GlCustomTextureFormat::Astc8x5UnormSrgb => Some((8, 5, 16)),
        GlCustomTextureFormat::Astc8x6Unorm => Some((8, 6, 16)),
        GlCustomTextureFormat::Astc8x6UnormSrgb => Some((8, 6, 16)),
        GlCustomTextureFormat::Astc8x8Unorm => Some((8, 8, 16)),
        GlCustomTextureFormat::Astc8x8UnormSrgb => Some((8, 8, 16)),
        GlCustomTextureFormat::Astc10x5Unorm => Some((10, 5, 16)),
        GlCustomTextureFormat::Astc10x5UnormSrgb => Some((10, 5, 16)),
        GlCustomTextureFormat::Astc10x6Unorm => Some((10, 6, 16)),
        GlCustomTextureFormat::Astc10x6UnormSrgb => Some((10, 6, 16)),
        GlCustomTextureFormat::Astc10x8Unorm => Some((10, 8, 16)),
        GlCustomTextureFormat::Astc10x8UnormSrgb => Some((10, 8, 16)),
        GlCustomTextureFormat::Astc10x10Unorm => Some((10, 10, 16)),
        GlCustomTextureFormat::Astc10x10UnormSrgb => Some((10, 10, 16)),
        GlCustomTextureFormat::Astc12x10Unorm => Some((12, 10, 16)),
        GlCustomTextureFormat::Astc12x10UnormSrgb => Some((12, 10, 16)),
        GlCustomTextureFormat::Astc12x12Unorm => Some((12, 12, 16)),
        GlCustomTextureFormat::Astc12x12UnormSrgb => Some((12, 12, 16)),
        _ => None,
    };
}

fn get_texture_format_compression(format: GlCustomTextureFormat) -> GlCustomTextureCompression {
    return match format {
        GlCustomTextureFormat::Bc1RgbaUnorm => GlCustomTextureCompression::S3tc,
        GlCustomTextureFormat::Bc1RgbaUnormSrgb => GlCustomTextureCompression::S3tc,
        GlCustomTextureFormat::Bc2RgbaUnorm => GlCustomTextureCompression::S3tc,
        GlCustomTextureFormat::Bc2RgbaUnormSrgb => GlCustomTextureCompression::S3tc,
        GlCustomTextureFormat::Bc3RgbaUnorm => GlCustomTextureCompression::S3tc,
        GlCustomTextureFormat::Bc3RgbaUnormSrgb => GlCustomTextureCompression::S3tc,
        GlCustomTextureFormat::Bc4RUnorm => GlCustomTextureCompression::Rgtc,
        GlCustomTextureFormat::Bc4RSnorm => GlCustomTextureCompression::Rgtc,
        GlCustomTextureFormat::Bc5RgUnorm => GlCustomTextureCompression::Rgtc,
        GlCustomTextureFormat::Bc5RgSnorm => GlCustomTextureCompression::Rgtc,
        GlCustomTextureFormat::Bc6hRgbUfloat => GlCustomTextureCompression::Bptc,
        GlCustomTextureFormat::Bc6hRgbFloat => GlCustomTextureCompression::Bptc,
        GlCustomTextureFormat::Bc7RgbaUnorm => GlCustomTextureCompression::Bptc,
        GlCustomTextureFormat::Bc7RgbaUnormSrgb => GlCustomTextureCompression::Bptc,
        GlCustomTextureFormat::Etc2Rgb8Unorm => GlCustomTextureCompression::Etc,
        GlCustomTextureFormat::Etc2Rgb8UnormSrgb => GlCustomTextureCompression::Etc,
        GlCustomTextureFormat::Etc2Rgb8A1Unorm => GlCustomTextureCompression::Etc,
        GlCustomTextureFormat::Etc2Rgb8A1UnormSrgb => GlCustomTextureCompression::Etc,
        GlCustomTextureFormat::Etc2Rgba8Unorm => GlCustomTextureCompression::Etc,
        GlCustomTextureFormat::Etc2Rgba8UnormSrgb => GlCustomTextureCompression::Etc,
        GlCustomTextureFormat::EacR11Unorm => GlCustomTextureCompression::Etc,
        GlCustomTextureFormat::EacR11Snorm => GlCustomTextureCompression::Etc,
        GlCustomTextureFormat::EacRg11Unorm => GlCustomTextureCompression::Etc,
        GlCustomTextureFormat::EacRg11Snorm => GlCustomTextureCompression::Etc,
        GlCustomTextureFormat::Astc4x4Unorm => GlCustomTextureCompression::Astc,
        GlCustomTextureFormat::Astc4x4UnormSrgb => GlCustomTextureCompression::Astc,
        GlCustomTextureFormat::Astc5x4Unorm => GlCustomTextureCompression::Astc,
        GlCustomTextureFormat::Astc5x4UnormSrgb => GlCustomTextureCompression::Astc,
        GlCustomTextureFormat::Astc5x5Unorm => GlCustomTextureCompression::Astc,
        GlCustomTextureFormat::Astc5x5UnormSrgb => GlCustomTextureCompression::Astc,
        GlCustomTextureFormat::Astc6x5Unorm => GlCustomTextureCompression::Astc,
        GlCustomTextureFormat::Astc6x5UnormSrgb => GlCustomTextureCompression::Astc,
        GlCustomTextureFormat::Astc6x6Unorm => GlCustomTextureCompression::Astc,
        GlCustomTextureFormat::Astc6x6UnormSrgb => GlCustomTextureCompression::Astc,
        GlCustomTextureFormat::Astc8x5Unorm => GlCustomTextureCompression::Astc,
        GlCustomTextureFormat::Astc8x5UnormSrgb => GlCustomTextureCompression::Astc,
        GlCustomTextureFormat::Astc8x6Unorm => GlCustomTextureCompression::Astc,
        GlCustomTextureFormat::Astc8x6UnormSrgb => GlCustomTextureCompression::Astc,
        GlCustomTextureFormat::Astc8x8Unorm => GlCustomTextureCompression::Astc,
        GlCustomTextureFormat::Astc8x8UnormSrgb => GlCustomTextureCompression::Astc,
        GlCustomTextureFormat::Astc10x5Unorm => GlCustomTextureCompression::Astc,
        GlCustomTextureFormat::Astc10x5UnormSrgb => GlCustomTextureCompression::Astc,
        GlCustomTextureFormat::Astc10x6Unorm => GlCustomTextureCompression::Astc,
        GlCustomTextureFormat::Astc10x6UnormSrgb => GlCustomTextureCompression::Astc,
        GlCustomTextureFormat::Astc10x8Unorm => GlCustomTextureCompression::Astc,
        GlCustomTextureFormat::Astc10x8UnormSrgb => GlCustomTextureCompression::Astc,
        GlCustomTextureFormat::Astc10x10Unorm => GlCustomTextureCompression::Astc,
        GlCustomTextureFormat::Astc10x10UnormSrgb => GlCustomTextureCompression::Astc,
        GlCustomTextureFormat::Astc12x10Unorm => GlCustomTextureCompression::Astc,
        GlCustomTextureFormat::Astc12x10UnormSrgb => GlCustomTextureCompression::Astc,
        GlCustomTextureFormat::Astc12x12Unorm => GlCustomTextureCompression::Astc,
        GlCustomTextureFormat::Astc12x12UnormSrgb => GlCustomTextureCompression::Astc,
        _ => GlCustomTextureCompression::None,
    };
}

fn get_texture_format_texel_size(format: GlCustomTextureFormat) -> u64 {
    return match format {
        GlCustomTextureFormat::Rgba8Unorm | GlCustomTextureFormat::Rgba8UnormSrgb => 4,
        GlCustomTextureFormat::Rgba16Float => 8,
        GlCustomTextureFormat::Rgba32Float => 16,
        GlCustomTextureFormat::R8Unorm => 1,
        GlCustomTextureFormat::Rg8Unorm => 2,
        _ => 0,
    };
}

// (internal format, pixel format, pixel type) of an uncompressed format; None for a
// block-compressed one.
fn get_texture_format_values(format: GlCustomTextureFormat) -> Option<(u32, u32, u32)> {
    return match format {
        GlCustomTextureFormat::Rgba8Unorm => Some((glow::RGBA8, glow::RGBA, glow::UNSIGNED_BYTE)),
        GlCustomTextureFormat::Rgba8UnormSrgb => {
            Some((glow::SRGB8_ALPHA8, glow::RGBA, glow::UNSIGNED_BYTE))
        }
        GlCustomTextureFormat::Rgba16Float => Some((glow::RGBA16F, glow::RGBA, glow::HALF_FLOAT)),
        GlCustomTextureFormat::Rgba32Float => Some((glow::RGBA32F, glow::RGBA, glow::FLOAT)),
        GlCustomTextureFormat::R8Unorm => Some((glow::R8, glow::RED, glow::UNSIGNED_BYTE)),
        GlCustomTextureFormat::Rg8Unorm => Some((glow::RG8, glow::RG, glow::UNSIGNED_BYTE)),
        _ => None,
    };
}

// The GL texture of a texture object; None for one stored as a renderbuffer, which no shader samples
// and no texture command writes.
fn get_texture_object_name(object: &GlCustomTextureObject) -> Option<NativeTexture> {
    return match object.storage {
        GlCustomTextureStorage::Renderbuffer(_) => None,
        GlCustomTextureStorage::Texture(texture) => Some(texture),
    };
}

fn get_texture_target(dimension: GlCustomTextureDimension) -> u32 {
    return match dimension {
        GlCustomTextureDimension::D2 => glow::TEXTURE_2D,
        GlCustomTextureDimension::D2Array => glow::TEXTURE_2D_ARRAY,
        GlCustomTextureDimension::Cube => glow::TEXTURE_CUBE_MAP,
        GlCustomTextureDimension::D3 => glow::TEXTURE_3D,
    };
}

fn get_topology_value(topology: GlCustomPrimitiveTopology) -> u32 {
    return match topology {
        GlCustomPrimitiveTopology::TriangleList => glow::TRIANGLES,
        GlCustomPrimitiveTopology::TriangleStrip => glow::TRIANGLE_STRIP,
        GlCustomPrimitiveTopology::LineList => glow::LINES,
        GlCustomPrimitiveTopology::LineStrip => glow::LINE_STRIP,
        GlCustomPrimitiveTopology::PointList => glow::POINTS,
    };
}

fn get_vertex_format_size(format: GlCustomVertexFormat) -> u64 {
    let (size, data_type, _, _) = get_vertex_format_values(format);
    let component = match data_type {
        glow::UNSIGNED_BYTE | glow::BYTE => 1,
        glow::UNSIGNED_SHORT | glow::SHORT | glow::HALF_FLOAT => 2,
        _ => 4,
    };
    return size as u64 * component;
}

// (component count, component type, normalized, integer)
fn get_vertex_format_values(format: GlCustomVertexFormat) -> (i32, u32, bool, bool) {
    return match format {
        GlCustomVertexFormat::Float32 => (1, glow::FLOAT, false, false),
        GlCustomVertexFormat::Float32x2 => (2, glow::FLOAT, false, false),
        GlCustomVertexFormat::Float32x3 => (3, glow::FLOAT, false, false),
        GlCustomVertexFormat::Float32x4 => (4, glow::FLOAT, false, false),
        GlCustomVertexFormat::Unorm8x4 => (4, glow::UNSIGNED_BYTE, true, false),
        GlCustomVertexFormat::Uint32 => (1, glow::UNSIGNED_INT, false, true),
        GlCustomVertexFormat::Uint8 => (1, glow::UNSIGNED_BYTE, false, true),
        GlCustomVertexFormat::Uint8x2 => (2, glow::UNSIGNED_BYTE, false, true),
        GlCustomVertexFormat::Uint8x4 => (4, glow::UNSIGNED_BYTE, false, true),
        GlCustomVertexFormat::Sint8 => (1, glow::BYTE, false, true),
        GlCustomVertexFormat::Sint8x2 => (2, glow::BYTE, false, true),
        GlCustomVertexFormat::Sint8x4 => (4, glow::BYTE, false, true),
        GlCustomVertexFormat::Unorm8 => (1, glow::UNSIGNED_BYTE, true, false),
        GlCustomVertexFormat::Unorm8x2 => (2, glow::UNSIGNED_BYTE, true, false),
        GlCustomVertexFormat::Snorm8 => (1, glow::BYTE, true, false),
        GlCustomVertexFormat::Snorm8x2 => (2, glow::BYTE, true, false),
        GlCustomVertexFormat::Snorm8x4 => (4, glow::BYTE, true, false),
        GlCustomVertexFormat::Uint16 => (1, glow::UNSIGNED_SHORT, false, true),
        GlCustomVertexFormat::Uint16x2 => (2, glow::UNSIGNED_SHORT, false, true),
        GlCustomVertexFormat::Uint16x4 => (4, glow::UNSIGNED_SHORT, false, true),
        GlCustomVertexFormat::Sint16 => (1, glow::SHORT, false, true),
        GlCustomVertexFormat::Sint16x2 => (2, glow::SHORT, false, true),
        GlCustomVertexFormat::Sint16x4 => (4, glow::SHORT, false, true),
        GlCustomVertexFormat::Unorm16 => (1, glow::UNSIGNED_SHORT, true, false),
        GlCustomVertexFormat::Unorm16x2 => (2, glow::UNSIGNED_SHORT, true, false),
        GlCustomVertexFormat::Unorm16x4 => (4, glow::UNSIGNED_SHORT, true, false),
        GlCustomVertexFormat::Snorm16 => (1, glow::SHORT, true, false),
        GlCustomVertexFormat::Snorm16x2 => (2, glow::SHORT, true, false),
        GlCustomVertexFormat::Snorm16x4 => (4, glow::SHORT, true, false),
        GlCustomVertexFormat::Float16 => (1, glow::HALF_FLOAT, false, false),
        GlCustomVertexFormat::Float16x2 => (2, glow::HALF_FLOAT, false, false),
        GlCustomVertexFormat::Float16x4 => (4, glow::HALF_FLOAT, false, false),
        GlCustomVertexFormat::Uint32x2 => (2, glow::UNSIGNED_INT, false, true),
        GlCustomVertexFormat::Uint32x3 => (3, glow::UNSIGNED_INT, false, true),
        GlCustomVertexFormat::Uint32x4 => (4, glow::UNSIGNED_INT, false, true),
        GlCustomVertexFormat::Sint32 => (1, glow::INT, false, true),
        GlCustomVertexFormat::Sint32x2 => (2, glow::INT, false, true),
        GlCustomVertexFormat::Sint32x3 => (3, glow::INT, false, true),
        GlCustomVertexFormat::Sint32x4 => (4, glow::INT, false, true),
    };
}

// Whether a texture's format holds stencil.
pub(crate) fn has_gl_custom_texture_stencil(texture: &GlCustomTexture) -> bool {
    return get_depth_stencil_format_values(texture.object.descriptor.format)
        .is_some_and(|(_, stencil)| stencil);
}

// GL ignores the factors of a min or max operation and WebGPU requires them to be one, so any
// other factor is refused to keep both backends identical.
fn is_blend_component_valid(component: GlCustomBlendComponent) -> bool {
    return !matches!(
        component.operation,
        GlCustomBlendOperation::Min | GlCustomBlendOperation::Max
    ) || (component.src_factor == GlCustomBlendFactor::One
        && component.dst_factor == GlCustomBlendFactor::One);
}

// Whether a non-empty region lies inside a texture's mip level.
fn is_gl_custom_texture_region_inside(
    object: &GlCustomTextureObject,
    mip_level: u32,
    origin: [u32; 3],
    extent: [u32; 3],
) -> bool {
    if mip_level >= object.descriptor.mip_level_count || extent.contains(&0) {
        return false;
    }
    let level = get_gl_custom_texture_level_extent(&object.descriptor, mip_level);
    return (0..3).all(|axis| {
        origin[axis]
            .checked_add(extent[axis])
            .is_some_and(|end| end <= level[axis])
    });
}

// Issues one checked non-indexed draw with the bound state.
fn issue_gl_custom_draw(draw: &mut GlCustomDraw<'_>, range: GlCustomDrawRange) -> bool {
    let GlCustomDrawRange {
        vertex_count,
        instance_count,
        first_vertex,
        first_instance,
    } = range;
    let Some(pipeline) = draw.bindings.pipeline.clone() else {
        return false;
    };
    if vertex_count == 0 || instance_count == 0 {
        return true;
    }
    if !bind_gl_custom_vertex_input(draw, &pipeline, 0, first_instance) {
        return false;
    }
    let mode = get_topology_value(pipeline.object.descriptor.topology);
    // SAFETY: every attribute read was checked against its buffer above.
    unsafe {
        get_gl_custom_draw_render_state(draw)
            .gl
            .draw_arrays_instanced(
                mode,
                first_vertex as i32,
                vertex_count as i32,
                instance_count as i32,
            );
    }
    return true;
}

// Issues one checked indexed draw with the bound state.
fn issue_gl_custom_indexed_draw(
    draw: &mut GlCustomDraw<'_>,
    range: GlCustomIndexedDrawRange,
) -> bool {
    let GlCustomIndexedDrawRange {
        index_count,
        instance_count,
        first_index,
        base_vertex,
        first_instance,
    } = range;
    let (Some(pipeline), Some((index_buffer, format, offset))) = (
        draw.bindings.pipeline.clone(),
        draw.bindings.index_buffer.clone(),
    ) else {
        return false;
    };
    if index_count == 0 || instance_count == 0 {
        return true;
    }
    if !bind_gl_custom_vertex_input(draw, &pipeline, base_vertex, first_instance) {
        return false;
    }
    let byte_start = offset + first_index as u64 * get_index_format_size(format);
    let gl = &get_gl_custom_draw_render_state(draw).gl;
    let mode = get_topology_value(pipeline.object.descriptor.topology);
    let element_type = match format {
        GlCustomIndexFormat::Uint16 => glow::UNSIGNED_SHORT,
        GlCustomIndexFormat::Uint32 => glow::UNSIGNED_INT,
    };
    // SAFETY: the element buffer is bound into the draw's own vertex array, and every index and
    // the vertex it selects were checked above.
    unsafe {
        gl.bind_buffer(glow::ELEMENT_ARRAY_BUFFER, Some(index_buffer.object.buffer));
        gl.draw_elements_instanced(
            mode,
            index_count as i32,
            element_type,
            byte_start as i32,
            instance_count as i32,
        );
    }
    return true;
}

// Packs texels read as RGBA bytes or RGBA floats into a format's own texel layout.
fn pack_gl_custom_texels(format: GlCustomTextureFormat, read: &[u8], out: &mut [u8]) {
    match format {
        GlCustomTextureFormat::R8Unorm | GlCustomTextureFormat::Rg8Unorm => {
            let channels = if format == GlCustomTextureFormat::R8Unorm {
                1
            } else {
                2
            };
            for (texel, chunk) in out.chunks_exact_mut(channels).zip(read.chunks_exact(4)) {
                texel.copy_from_slice(&chunk[..channels]);
            }
        }
        GlCustomTextureFormat::Rgba16Float => {
            for (half, float) in out.chunks_exact_mut(2).zip(read.chunks_exact(4)) {
                let value = f32::from_ne_bytes([float[0], float[1], float[2], float[3]]);
                half.copy_from_slice(&convert_f32_to_f16_bits(value).to_ne_bytes());
            }
        }
        _ => out.copy_from_slice(&read[..out.len()]),
    }
}

/// Reads a `width` x `height` x `depth_or_layers` region at (`x`, `y`, `z`) of mip level
/// `mip_level` into `out`, and returns true (TS `readGlCustomTexture`). Rows are tightly packed in
/// the texture's format exactly as `write_gl_custom_texture` takes them, so a write and a read of
/// the same region round-trip; `z` is the layer, cube face or depth slice. The texture is a
/// single-sampled colour texture of an uncompressed format (read a multisampled render target
/// through its resolve texture); the region lies inside the level and `out` holds at least the
/// region. The read framebuffer binding and pack alignment it changes are restored.
// flight-lint: allow(conform-array) D17 a borrowed byte slice is the native zero-copy analogue of the source Uint8Array texel bytes
pub fn read_gl_custom_texture(
    state: &GlRenderState,
    texture: &GlCustomTexture,
    mip_level: u32,
    x: u32,
    y: u32,
    z: u32,
    width: u32,
    height: u32,
    depth_or_layers: u32,
    out: &mut [u8],
) -> bool {
    let descriptor = texture.object.descriptor;
    let Some(name) = get_texture_object_name(&texture.object) else {
        return false;
    };
    let texel_size = get_texture_format_texel_size(descriptor.format);
    let layer_size = width as u64 * height as u64 * texel_size;
    if get_texture_format_values(descriptor.format).is_none()
        || !is_gl_custom_texture_region_inside(
            &texture.object,
            mip_level,
            [x, y, z],
            [width, height, depth_or_layers],
        )
        || (out.len() as u64) < layer_size * depth_or_layers as u64
    {
        return false;
    }
    // RGBA with unsigned out or floats is the read every GL and WebGL 2 context takes; narrower
    // formats are read through it and packed.
    let float = matches!(
        descriptor.format,
        GlCustomTextureFormat::Rgba16Float | GlCustomTextureFormat::Rgba32Float
    );
    let read_texel_size: u64 = if float { 16 } else { 4 };
    let mut scratch = vec![0u8; (width as u64 * height as u64 * read_texel_size) as usize];
    let gl = &state.gl;
    // SAFETY: the framebuffer is created, used and deleted here on the owning thread; the read
    // framebuffer binding and pack alignment are restored, and the region was checked above.
    unsafe {
        let Ok(framebuffer) = gl.create_framebuffer() else {
            return false;
        };
        let previous = gl.get_parameter_framebuffer(glow::READ_FRAMEBUFFER_BINDING);
        let alignment = gl.get_parameter_i32(glow::PACK_ALIGNMENT);
        gl.pixel_store_i32(glow::PACK_ALIGNMENT, 1);
        gl.bind_framebuffer(glow::READ_FRAMEBUFFER, Some(framebuffer));
        for layer in 0..depth_or_layers {
            attach_gl_custom_texture_layer(
                gl,
                glow::READ_FRAMEBUFFER,
                name,
                &descriptor,
                mip_level,
                z + layer,
            );
            gl.read_pixels(
                x as i32,
                y as i32,
                width as i32,
                height as i32,
                glow::RGBA,
                if float {
                    glow::FLOAT
                } else {
                    glow::UNSIGNED_BYTE
                },
                glow::PixelPackData::Slice(Some(&mut scratch)),
            );
            let start = (layer as u64 * layer_size) as usize;
            pack_gl_custom_texels(
                descriptor.format,
                &scratch,
                &mut out[start..start + layer_size as usize],
            );
        }
        gl.bind_framebuffer(glow::READ_FRAMEBUFFER, previous);
        gl.pixel_store_i32(glow::PACK_ALIGNMENT, alignment);
        gl.delete_framebuffer(framebuffer);
    }
    return true;
}

// Records a uniform buffer binding in a draw's or recorder's bindings, replacing the binding's
// previous buffer, so a batch knows the uniform buffers its dynamic offsets apply to.
pub(crate) fn record_gl_custom_uniform_buffer(
    bindings: &mut GlCustomDrawBindings,
    binding: u32,
    buffer: &GlCustomBuffer,
    offset: u64,
    size: u64,
) {
    bindings
        .uniform_buffers
        .retain(|(known, _, _, _)| *known != binding);
    bindings
        .uniform_buffers
        .push((binding, buffer.clone(), offset, size));
}

/// Restores the bindings a custom draw's commands made outside Flight's tracked bracket: sampler
/// objects, uniform buffer bindings, non-2D texture targets, the array buffer, a set blend constant
/// and a set depth range, and deletes the draw's vertex array. Runs before the bracket restores Flight's tracked state.
pub(crate) fn restore_gl_custom_draw_bindings(
    gl: &glow::Context,
    bindings: &mut GlCustomDrawBindings,
    delete_queue: &GlDeleteQueue,
) {
    // SAFETY: every restored value was saved from this context by the draw's commands.
    unsafe {
        for unit in bindings.touched_sampler_units.drain(..) {
            gl.bind_sampler(unit, None);
        }
        for binding in bindings.touched_uniform_bindings.drain(..) {
            gl.bind_buffer_base(glow::UNIFORM_BUFFER, binding, None);
        }
        if !bindings.saved_texture_bindings.is_empty() {
            let active = gl.get_parameter_i32(glow::ACTIVE_TEXTURE) as u32;
            for (unit, target, texture) in bindings.saved_texture_bindings.drain(..) {
                gl.active_texture(glow::TEXTURE0 + unit);
                gl.bind_texture(target, texture);
            }
            gl.active_texture(active);
        }
        if let Some(buffer) = bindings.saved_array_buffer.take() {
            gl.bind_buffer(glow::ARRAY_BUFFER, buffer);
        }
        if bindings.touched_blend_constant {
            gl.blend_color(0.0, 0.0, 0.0, 0.0);
        }
        if bindings.touched_depth_range {
            gl.depth_range_f32(0.0, 1.0);
        }
    }
    if let Some(vertex_array) = bindings.vertex_array.take() {
        enqueue_gl_custom_deletion(delete_queue, GlDeletion::VertexArray(vertex_array));
    }
    *bindings = GlCustomDrawBindings::default();
}

/// Sets the colour the constant blend factors read for later draws and returns true (TS
/// `setGlCustomDrawBlendConstant`). Flight sets no blend constant of its own, so the draw's end
/// resets it to GL's initial zero. A non-finite channel returns false and sets nothing.
pub fn set_gl_custom_draw_blend_constant(
    draw: &mut GlCustomDraw<'_>,
    red: f32,
    green: f32,
    blue: f32,
    alpha: f32,
) -> bool {
    if !can_set_gl_custom_blend_constant(red, green, blue, alpha) {
        return false;
    }
    let gl = &get_gl_custom_draw_render_state(draw).gl;
    // SAFETY: the blend constant is reset when the custom draw ends.
    unsafe {
        gl.blend_color(red, green, blue, alpha);
    }
    draw.bindings.touched_blend_constant = true;
    return true;
}

/// Binds `buffer` from `offset` as the index buffer of later indexed draws. The buffer needs index
/// usage and `offset` is aligned to the index size inside the buffer.
pub fn set_gl_custom_draw_index_buffer(
    draw: &mut GlCustomDraw<'_>,
    buffer: &GlCustomBuffer,
    format: GlCustomIndexFormat,
    offset: u64,
) -> bool {
    if !can_bind_gl_custom_index_buffer(buffer, format, offset) {
        return false;
    }
    draw.bindings.index_buffer = Some((buffer.clone(), format, offset));
    return true;
}

/// Applies `pipeline`'s program and fixed-function state for later draws.
pub fn set_gl_custom_draw_pipeline(
    draw: &mut GlCustomDraw<'_>,
    pipeline: &GlCustomRenderPipeline,
) -> bool {
    let limits = get_gl_custom_draw_limits(draw);
    if !can_set_gl_custom_pipeline(&limits, pipeline) {
        return false;
    }
    let gl = get_gl_custom_draw_render_state(draw).gl.clone();
    let object = &pipeline.object;
    let descriptor = &object.descriptor;
    let program = descriptor.program.object.program;
    // SAFETY: the program belongs to this context; every state this sets is restored by the
    // custom draw's bracket when it ends.
    unsafe {
        gl.use_program(Some(program));
        for (index, binding) in &object.uniform_block_indices {
            gl.uniform_block_binding(program, *index, *binding);
        }
        for (location, unit) in &object.sampler_locations {
            gl.uniform_1_i32(Some(location), *unit as i32);
        }
        match descriptor.cull_mode {
            GlCustomCullMode::None => gl.disable(glow::CULL_FACE),
            GlCustomCullMode::Front => {
                gl.enable(glow::CULL_FACE);
                gl.cull_face(glow::FRONT);
            }
            GlCustomCullMode::Back => {
                gl.enable(glow::CULL_FACE);
                gl.cull_face(glow::BACK);
            }
        }
        gl.front_face(match descriptor.front_face {
            GlCustomFrontFace::Ccw => glow::CCW,
            GlCustomFrontFace::Cw => glow::CW,
        });
        if descriptor.depth_write || descriptor.depth_compare != GlCustomCompareFunction::Always {
            gl.enable(glow::DEPTH_TEST);
        } else {
            gl.disable(glow::DEPTH_TEST);
        }
        gl.depth_func(get_compare_value(descriptor.depth_compare));
        gl.depth_mask(descriptor.depth_write);
        match descriptor.blend {
            None => gl.disable(glow::BLEND),
            Some(blend) => {
                gl.enable(glow::BLEND);
                gl.blend_func_separate(
                    get_blend_factor_value(blend.color.src_factor),
                    get_blend_factor_value(blend.color.dst_factor),
                    get_blend_factor_value(blend.alpha.src_factor),
                    get_blend_factor_value(blend.alpha.dst_factor),
                );
                gl.blend_equation_separate(
                    get_blend_operation_value(blend.color.operation),
                    get_blend_operation_value(blend.alpha.operation),
                );
            }
        }
        let mask = descriptor.color_write_mask;
        gl.color_mask(mask & 1 != 0, mask & 2 != 0, mask & 4 != 0, mask & 8 != 0);
        // In Flight's pass the stencil holds the clip and is left alone; on a caller stencil
        // target a pipeline without a stencil test turns the previous one off.
        if uses_gl_custom_stencil(descriptor) {
            apply_gl_custom_stencil(&gl, descriptor, draw.bindings.stencil_reference);
        } else if limits.caller_stencil {
            gl.disable(glow::STENCIL_TEST);
        }
    }
    draw.bindings.pipeline = Some(pipeline.clone());
    return true;
}

/// Sets a scissor rectangle in physical pixels from the target's top-left corner for later draws.
/// It must lie inside the target and replaces the scissor of the clip the draw sits inside.
pub fn set_gl_custom_draw_scissor_rect(
    draw: &mut GlCustomDraw<'_>,
    x: u32,
    y: u32,
    width: u32,
    height: u32,
) -> bool {
    let limits = get_gl_custom_draw_limits(draw);
    let Some((_, target_height)) = limits.target_size else {
        return false;
    };
    if !can_set_gl_custom_scissor_rect(&limits, x, y, width, height) {
        return false;
    }
    let gl = &get_gl_custom_draw_render_state(draw).gl;
    // SAFETY: scissor state is restored by the custom draw's bracket.
    unsafe {
        gl.enable(glow::SCISSOR_TEST);
        gl.scissor(
            x as i32,
            (target_height - y - height) as i32,
            width as i32,
            height as i32,
        );
    }
    return true;
}

/// Sets the stencil reference later draws compare against and replace with, and returns true (TS
/// `setGlCustomDrawStencilReference`). Only a draw on a caller-owned target with a stencil
/// attachment and no active clip takes one; in Flight's own pass the reference is the clip's. A
/// reference above 0xff, or a draw that takes none, returns false and sets nothing.
pub fn set_gl_custom_draw_stencil_reference(draw: &mut GlCustomDraw<'_>, reference: u32) -> bool {
    if !can_set_gl_custom_stencil_reference(&get_gl_custom_draw_limits(draw), reference) {
        return false;
    }
    draw.bindings.stencil_reference = reference;
    if let Some(pipeline) = draw.bindings.pipeline.clone() {
        let descriptor = &pipeline.object.descriptor;
        if uses_gl_custom_stencil(descriptor) {
            let gl = get_gl_custom_draw_render_state(draw).gl.clone();
            apply_gl_custom_stencil(&gl, descriptor, reference);
        }
    }
    return true;
}

/// Binds `view` sampled through `sampler` at texture unit `unit` for later draws.
pub fn set_gl_custom_draw_texture(
    draw: &mut GlCustomDraw<'_>,
    unit: u32,
    view: &GlCustomTextureView,
    sampler: &GlCustomSampler,
) -> bool {
    if !can_bind_gl_custom_texture(&get_gl_custom_draw_limits(draw), unit) {
        return false;
    }
    let gl = get_gl_custom_draw_render_state(draw).gl.clone();
    let dimension = view.texture.descriptor.dimension;
    let target = get_texture_target(dimension);
    let bindings = &mut draw.bindings;
    // SAFETY: the texture and sampler belong to this context; the unit's previous binding of a
    // non-2D target is saved once and restored when the draw ends, and its sampler unbound.
    unsafe {
        let active = gl.get_parameter_i32(glow::ACTIVE_TEXTURE) as u32;
        gl.active_texture(glow::TEXTURE0 + unit);
        if dimension != GlCustomTextureDimension::D2
            && !bindings
                .saved_texture_bindings
                .iter()
                .any(|(known, known_target, _)| *known == unit && *known_target == target)
        {
            let previous = gl.get_parameter_texture(get_texture_binding_query(dimension));
            bindings
                .saved_texture_bindings
                .push((unit, target, previous));
        }
        gl.bind_texture(target, get_texture_object_name(&view.texture));
        gl.tex_parameter_i32(target, glow::TEXTURE_BASE_LEVEL, view.base_mip_level as i32);
        gl.tex_parameter_i32(
            target,
            glow::TEXTURE_MAX_LEVEL,
            (view.base_mip_level + view.mip_level_count - 1) as i32,
        );
        gl.bind_sampler(unit, Some(sampler.object.sampler));
        gl.active_texture(active);
    }
    if !bindings.touched_sampler_units.contains(&unit) {
        bindings.touched_sampler_units.push(unit);
    }
    bindings.textures.retain(|(known, _, _)| *known != unit);
    bindings
        .textures
        .push((unit, view.clone(), sampler.clone()));
    return true;
}

/// Binds `size` bytes of `buffer` from `offset` to uniform block binding `binding` for later draws.
/// The buffer needs uniform usage; `offset` is a multiple of the context's uniform offset
/// alignment and the range lies inside the buffer.
pub fn set_gl_custom_draw_uniform_buffer(
    draw: &mut GlCustomDraw<'_>,
    binding: u32,
    buffer: &GlCustomBuffer,
    offset: u64,
    size: u64,
) -> bool {
    if !can_bind_gl_custom_uniform_buffer(
        &get_gl_custom_draw_limits(draw),
        binding,
        buffer,
        offset,
        size,
    ) {
        return false;
    }
    let gl = get_gl_custom_draw_render_state(draw).gl.clone();
    // SAFETY: the buffer belongs to this context and the range was checked above.
    unsafe {
        gl.bind_buffer_range(
            glow::UNIFORM_BUFFER,
            binding,
            Some(buffer.object.buffer),
            offset as i32,
            size as i32,
        );
    }
    record_gl_custom_uniform_buffer(&mut draw.bindings, binding, buffer, offset, size);
    let bindings = &mut draw.bindings;
    if !bindings.touched_uniform_bindings.contains(&binding) {
        bindings.touched_uniform_bindings.push(binding);
    }
    return true;
}

/// Binds `buffer` from `offset` at vertex buffer `slot` for later draws. The buffer needs vertex
/// usage and `offset` is a multiple of 4 inside the buffer.
pub fn set_gl_custom_draw_vertex_buffer(
    draw: &mut GlCustomDraw<'_>,
    slot: u32,
    buffer: &GlCustomBuffer,
    offset: u64,
) -> bool {
    if !can_bind_gl_custom_vertex_buffer(&get_gl_custom_draw_limits(draw), slot, buffer, offset) {
        return false;
    }
    let slots = &mut draw.bindings.vertex_buffers;
    if slots.len() <= slot as usize {
        slots.resize(slot as usize + 1, None);
    }
    slots[slot as usize] = Some((buffer.clone(), offset));
    return true;
}

/// Sets the viewport in physical pixels from the target's top-left corner and its depth range
/// for later draws. Depths lie in 0..=1 with `min_depth <= max_depth`.
pub fn set_gl_custom_draw_viewport(
    draw: &mut GlCustomDraw<'_>,
    x: f32,
    y: f32,
    width: f32,
    height: f32,
    min_depth: f32,
    max_depth: f32,
) -> bool {
    let limits = get_gl_custom_draw_limits(draw);
    let Some((_, target_height)) = limits.target_size else {
        return false;
    };
    if !can_set_gl_custom_viewport(&limits, x, y, width, height, min_depth, max_depth) {
        return false;
    }
    let gl = &get_gl_custom_draw_render_state(draw).gl;
    let bottom = target_height as f32 - y - height;
    // SAFETY: viewport state is restored by the custom draw's bracket; a depth range set here is
    // reset to Flight's 0..1 when the draw ends.
    unsafe {
        gl.viewport(
            x.round() as i32,
            bottom.round() as i32,
            width.round() as i32,
            height.round() as i32,
        );
        gl.depth_range_f32(min_depth, max_depth);
    }
    draw.bindings.touched_depth_range = true;
    return true;
}

/// Blends a pipeline descriptor's colour channels as `color_operation(source * color_src_factor,
/// destination * color_dst_factor)` and its alpha channel likewise, and returns true (TS
/// `setGlCustomRenderPipelineBlend`). A min or max operation takes one as both factors; any other
/// factor with it returns false and leaves the descriptor as it was.
pub fn set_gl_custom_render_pipeline_blend(
    descriptor: &mut GlCustomRenderPipelineDescriptor,
    color_src_factor: GlCustomBlendFactor,
    color_dst_factor: GlCustomBlendFactor,
    color_operation: GlCustomBlendOperation,
    alpha_src_factor: GlCustomBlendFactor,
    alpha_dst_factor: GlCustomBlendFactor,
    alpha_operation: GlCustomBlendOperation,
) -> bool {
    let color = GlCustomBlendComponent {
        dst_factor: color_dst_factor,
        operation: color_operation,
        src_factor: color_src_factor,
    };
    let alpha = GlCustomBlendComponent {
        dst_factor: alpha_dst_factor,
        operation: alpha_operation,
        src_factor: alpha_src_factor,
    };
    if !is_blend_component_valid(color) || !is_blend_component_valid(alpha) {
        return false;
    }
    descriptor.blend = Some(GlCustomBlendState { alpha, color });
    return true;
}

/// Sets the colour channels a pipeline descriptor writes and returns true (TS
/// `setGlCustomRenderPipelineColorWriteMask`): bits 1 red, 2 green, 4 blue, 8 alpha. Any other bit
/// returns false and leaves the descriptor as it was.
pub fn set_gl_custom_render_pipeline_color_write_mask(
    descriptor: &mut GlCustomRenderPipelineDescriptor,
    mask: u32,
) -> bool {
    if mask & !COLOR_WRITE_ALL != 0 {
        return false;
    }
    descriptor.color_write_mask = mask;
    return true;
}

/// Sets a pipeline descriptor's depth test and returns true (TS `setGlCustomRenderPipelineDepth`).
/// Draws share the depth of Flight's pass, so a depth test sees what earlier draws in the pass
/// wrote.
pub fn set_gl_custom_render_pipeline_depth(
    descriptor: &mut GlCustomRenderPipelineDescriptor,
    write: bool,
    compare: GlCustomCompareFunction,
) -> bool {
    descriptor.depth_compare = compare;
    descriptor.depth_write = write;
    return true;
}

/// Sets a pipeline descriptor's primitive state and returns true (TS
/// `setGlCustomRenderPipelinePrimitive`).
pub fn set_gl_custom_render_pipeline_primitive(
    descriptor: &mut GlCustomRenderPipelineDescriptor,
    topology: GlCustomPrimitiveTopology,
    cull_mode: GlCustomCullMode,
    front_face: GlCustomFrontFace,
) -> bool {
    descriptor.cull_mode = cull_mode;
    descriptor.front_face = front_face;
    descriptor.topology = topology;
    return true;
}

/// Sets the stencil test of a pipeline descriptor's `face` and returns true (TS
/// `setGlCustomRenderPipelineStencilFace`). A pipeline with a stencil test draws only on a
/// caller-owned target with a stencil attachment and no active clip; in Flight's own pass the
/// stencil holds the clip, and setting such a pipeline is refused.
pub fn set_gl_custom_render_pipeline_stencil_face(
    descriptor: &mut GlCustomRenderPipelineDescriptor,
    face: GlCustomStencilFace,
    compare: GlCustomCompareFunction,
    fail_operation: GlCustomStencilOperation,
    depth_fail_operation: GlCustomStencilOperation,
    pass_operation: GlCustomStencilOperation,
) -> bool {
    let state = GlCustomStencilFaceState {
        compare,
        depth_fail_operation,
        fail_operation,
        pass_operation,
    };
    if face != GlCustomStencilFace::Back {
        descriptor.stencil_front = state;
    }
    if face != GlCustomStencilFace::Front {
        descriptor.stencil_back = state;
    }
    return true;
}

/// Sets the bits of the stored stencil value a pipeline descriptor's test reads and its operations
/// write, and returns true (TS `setGlCustomRenderPipelineStencilMasks`). A mask above 0xff returns
/// false and leaves the descriptor as it was.
pub fn set_gl_custom_render_pipeline_stencil_masks(
    descriptor: &mut GlCustomRenderPipelineDescriptor,
    read_mask: u32,
    write_mask: u32,
) -> bool {
    if read_mask > 0xff || write_mask > 0xff {
        return false;
    }
    descriptor.stencil_read_mask = read_mask;
    descriptor.stencil_write_mask = write_mask;
    return true;
}

/// Sets the address mode of each axis and returns true (TS
/// `setGlCustomSamplerDescriptorAddressModes`).
pub fn set_gl_custom_sampler_descriptor_address_modes(
    descriptor: &mut GlCustomSamplerDescriptor,
    u: GlCustomAddressMode,
    v: GlCustomAddressMode,
    w: GlCustomAddressMode,
) -> bool {
    descriptor.address_mode_u = u;
    descriptor.address_mode_v = v;
    descriptor.address_mode_w = w;
    return true;
}

/// Sets the magnification, minification and mipmap filters and returns true (TS
/// `setGlCustomSamplerDescriptorFilters`).
pub fn set_gl_custom_sampler_descriptor_filters(
    descriptor: &mut GlCustomSamplerDescriptor,
    mag_filter: GlCustomFilterMode,
    min_filter: GlCustomFilterMode,
    mipmap_filter: GlCustomFilterMode,
) -> bool {
    descriptor.mag_filter = mag_filter;
    descriptor.min_filter = min_filter;
    descriptor.mipmap_filter = mipmap_filter;
    return true;
}

/// Accepts only a zero LOD bias, which leaves the descriptor as it is (TS
/// `setGlCustomSamplerDescriptorLodBias`). Samplers have no LOD bias on WebGL 2 or WebGPU, so any
/// other value returns false; `explain_gl_custom_sampler_lod_bias` says why.
pub fn set_gl_custom_sampler_descriptor_lod_bias(
    _descriptor: &mut GlCustomSamplerDescriptor,
    bias: f32,
) -> bool {
    return bias == 0.0;
}

/// Sets the lowest and highest mip level the sampler reaches and returns true (TS
/// `setGlCustomSamplerDescriptorLodClamps`). A negative or non-finite minimum, or a maximum that is
/// NaN or below the minimum, returns false without a change; an infinite maximum is allowed.
pub fn set_gl_custom_sampler_descriptor_lod_clamps(
    descriptor: &mut GlCustomSamplerDescriptor,
    min: f32,
    max: f32,
) -> bool {
    if !can_set_gl_custom_sampler_lod_clamps(min, max) {
        return false;
    }
    descriptor.lod_min_clamp = min;
    descriptor.lod_max_clamp = max;
    return true;
}

/// Sets the maximum anisotropy, 1 to 16, and returns true (TS
/// `setGlCustomSamplerDescriptorMaxAnisotropy`); above 1 the sampler needs every filter linear when
/// it is created. Any other value returns false without a change.
pub fn set_gl_custom_sampler_descriptor_max_anisotropy(
    descriptor: &mut GlCustomSamplerDescriptor,
    max_anisotropy: u16,
) -> bool {
    if !(1..=16).contains(&max_anisotropy) {
        return false;
    }
    descriptor.max_anisotropy = max_anisotropy;
    return true;
}

// Whether a pipeline descriptor sets a stencil test, rather than the default that uses no stencil.
fn uses_gl_custom_stencil(descriptor: &GlCustomRenderPipelineDescriptor) -> bool {
    return descriptor.stencil_front != GL_CUSTOM_STENCIL_FACE_UNUSED
        || descriptor.stencil_back != GL_CUSTOM_STENCIL_FACE_UNUSED
        || descriptor.stencil_write_mask != 0;
}

/// Copies `bytes` into `buffer` at `offset`. `offset` and the byte length are multiples of 4 and
/// stay inside the buffer; an empty write is refused.
// flight-lint: allow(conform-array) D17 a borrowed byte slice is the native zero-copy analogue of the source Uint8Array buffer bytes
pub fn write_gl_custom_buffer(
    state: &GlRenderState,
    buffer: &GlCustomBuffer,
    offset: u64,
    bytes: &[u8],
) -> bool {
    let length = bytes.len() as u64;
    if length == 0
        || !offset.is_multiple_of(4)
        || !length.is_multiple_of(4)
        || offset
            .checked_add(length)
            .is_none_or(|end| end > buffer.object.size)
    {
        return false;
    }
    let gl = &state.gl;
    // SAFETY: the copy-write target leaves vertex array and array buffer bindings untouched, and
    // its previous binding is restored.
    unsafe {
        let previous = gl.get_parameter_buffer(glow::COPY_WRITE_BUFFER_BINDING);
        gl.bind_buffer(glow::COPY_WRITE_BUFFER, Some(buffer.object.buffer));
        gl.buffer_sub_data_u8_slice(glow::COPY_WRITE_BUFFER, offset as i32, bytes);
        gl.bind_buffer(glow::COPY_WRITE_BUFFER, previous);
    }
    if let Some(shadow) = &buffer.object.shadow {
        shadow.borrow_mut()[offset as usize..(offset + length) as usize].copy_from_slice(bytes);
    }
    return true;
}

// Writes whole blocks of a block-compressed texture; see write_gl_custom_texture.
fn write_gl_custom_compressed_texture(
    state: &GlRenderState,
    texture: &GlCustomTexture,
    mip_level: u32,
    origin: [u32; 3],
    extent: [u32; 3],
    level: (u32, u32, u32),
    block: (u32, u32, u64),
    bytes: &[u8],
) -> bool {
    let descriptor = texture.object.descriptor;
    let Some(name) = get_texture_object_name(&texture.object) else {
        return false;
    };
    let (block_width, block_height, block_size) = block;
    let (level_width, level_height, level_depth) = level;
    let [x, y, z] = origin;
    let [width, height, depth] = extent;
    let padded_width = level_width.div_ceil(block_width) * block_width;
    let padded_height = level_height.div_ceil(block_height) * block_height;
    if [x, width].iter().any(|value| value % block_width != 0)
        || [y, height].iter().any(|value| value % block_height != 0)
        || x.checked_add(width).is_none_or(|end| end > padded_width)
        || y.checked_add(height).is_none_or(|end| end > padded_height)
        || z.checked_add(depth).is_none_or(|end| end > level_depth)
    {
        return false;
    }
    let layer_size = (width / block_width) as u64 * (height / block_height) as u64 * block_size;
    if bytes.len() as u64 != layer_size * depth as u64 {
        return false;
    }
    let gl = &state.gl;
    let Some(internal_format) = get_compressed_texture_internal_format(gl, descriptor.format)
    else {
        return false;
    };
    let target = get_texture_target(descriptor.dimension);
    // GL takes the written size clipped to the level, so a region ending in a partial block names
    // the level's edge.
    let gl_width = width.min(level_width - x) as i32;
    let gl_height = height.min(level_height - y) as i32;
    // SAFETY: the texture belongs to this context; the target binding is restored, and the region
    // was checked against the level above.
    unsafe {
        let previous = gl.get_parameter_texture(get_texture_binding_query(descriptor.dimension));
        gl.bind_texture(target, Some(name));
        match descriptor.dimension {
            GlCustomTextureDimension::D2 => gl.compressed_tex_sub_image_2d(
                target,
                mip_level as i32,
                x as i32,
                y as i32,
                gl_width,
                gl_height,
                internal_format,
                glow::CompressedPixelUnpackData::Slice(bytes),
            ),
            GlCustomTextureDimension::Cube => {
                for face in 0..depth {
                    let start = (face as u64 * layer_size) as usize;
                    gl.compressed_tex_sub_image_2d(
                        glow::TEXTURE_CUBE_MAP_POSITIVE_X + z + face,
                        mip_level as i32,
                        x as i32,
                        y as i32,
                        gl_width,
                        gl_height,
                        internal_format,
                        glow::CompressedPixelUnpackData::Slice(
                            &bytes[start..start + layer_size as usize],
                        ),
                    );
                }
            }
            GlCustomTextureDimension::D2Array | GlCustomTextureDimension::D3 => gl
                .compressed_tex_sub_image_3d(
                    target,
                    mip_level as i32,
                    x as i32,
                    y as i32,
                    z as i32,
                    gl_width,
                    gl_height,
                    depth as i32,
                    internal_format,
                    glow::CompressedPixelUnpackData::Slice(bytes),
                ),
        }
        gl.bind_texture(target, previous);
    }
    return true;
}

/// Writes a `width` x `height` x `depth_or_layers` region at (`x`, `y`, `z`) of mip level
/// `mip_level`. Rows are tightly packed in the texture's format; `z` is the layer, cube face or
/// depth slice. The region must lie inside the level and `bytes` must hold it exactly. A
/// block-compressed texture is written in whole blocks: `x`, `y`, `width` and `height` are
/// multiples of the block size, a level whose side is not is rounded up to whole blocks, and
/// `bytes` holds the region's blocks row by row.
// flight-lint: allow(conform-array) D17 a borrowed byte slice is the native zero-copy analogue of the source Uint8Array texel bytes
pub fn write_gl_custom_texture(
    state: &GlRenderState,
    texture: &GlCustomTexture,
    mip_level: u32,
    origin: [u32; 3],
    extent: [u32; 3],
    bytes: &[u8],
) -> bool {
    let descriptor = texture.object.descriptor;
    let Some(name) = get_texture_object_name(&texture.object) else {
        return false;
    };
    if mip_level >= descriptor.mip_level_count || extent.contains(&0) {
        return false;
    }
    let level_width = (descriptor.width >> mip_level).max(1);
    let level_height = (descriptor.height >> mip_level).max(1);
    let level_depth = match descriptor.dimension {
        GlCustomTextureDimension::D3 => (descriptor.depth_or_array_layers >> mip_level).max(1),
        _ => descriptor.depth_or_array_layers,
    };
    let [x, y, z] = origin;
    let [width, height, depth] = extent;
    if let Some(block) = get_texture_format_block(descriptor.format) {
        return write_gl_custom_compressed_texture(
            state,
            texture,
            mip_level,
            origin,
            extent,
            (level_width, level_height, level_depth),
            block,
            bytes,
        );
    }
    if x.checked_add(width).is_none_or(|end| end > level_width)
        || y.checked_add(height).is_none_or(|end| end > level_height)
        || z.checked_add(depth).is_none_or(|end| end > level_depth)
    {
        return false;
    }
    let Some((_, format, ty)) = get_texture_format_values(descriptor.format) else {
        return false;
    };
    let texel_size = get_texture_format_texel_size(descriptor.format);
    let layer_size = width as u64 * height as u64 * texel_size;
    if bytes.len() as u64 != layer_size * depth as u64 {
        return false;
    }
    let gl = &state.gl;
    let target = get_texture_target(descriptor.dimension);
    // SAFETY: the texture belongs to this context; the target binding and unpack alignment are
    // restored, and the region was checked against the level above.
    unsafe {
        let previous = gl.get_parameter_texture(get_texture_binding_query(descriptor.dimension));
        let alignment = gl.get_parameter_i32(glow::UNPACK_ALIGNMENT);
        gl.pixel_store_i32(glow::UNPACK_ALIGNMENT, 1);
        gl.bind_texture(target, Some(name));
        match descriptor.dimension {
            GlCustomTextureDimension::D2 => gl.tex_sub_image_2d(
                target,
                mip_level as i32,
                x as i32,
                y as i32,
                width as i32,
                height as i32,
                format,
                ty,
                glow::PixelUnpackData::Slice(Some(bytes)),
            ),
            GlCustomTextureDimension::Cube => {
                for face in 0..depth {
                    let start = (face as u64 * layer_size) as usize;
                    gl.tex_sub_image_2d(
                        glow::TEXTURE_CUBE_MAP_POSITIVE_X + z + face,
                        mip_level as i32,
                        x as i32,
                        y as i32,
                        width as i32,
                        height as i32,
                        format,
                        ty,
                        glow::PixelUnpackData::Slice(Some(
                            &bytes[start..start + layer_size as usize],
                        )),
                    );
                }
            }
            GlCustomTextureDimension::D2Array | GlCustomTextureDimension::D3 => gl
                .tex_sub_image_3d(
                    target,
                    mip_level as i32,
                    x as i32,
                    y as i32,
                    z as i32,
                    width as i32,
                    height as i32,
                    depth as i32,
                    format,
                    ty,
                    glow::PixelUnpackData::Slice(Some(bytes)),
                ),
        }
        gl.bind_texture(target, previous);
        gl.pixel_store_i32(glow::UNPACK_ALIGNMENT, alignment);
    }
    return true;
}

// flight-lint: allow(sugar-delegates) D17 a dropped GL name is queued for deletion on the GL thread, like the crate's render targets
impl Drop for GlCustomBufferObject {
    fn drop(&mut self) {
        enqueue_gl_custom_deletion(&self.delete_queue, GlDeletion::Buffer(self.buffer));
    }
}

// flight-lint: allow(sugar-delegates) D17 a dropped GL name is queued for deletion on the GL thread, like the crate's render targets
impl Drop for GlCustomProgramObject {
    fn drop(&mut self) {
        enqueue_gl_custom_deletion(&self.delete_queue, GlDeletion::Program(self.program));
    }
}

// flight-lint: allow(sugar-delegates) D17 a dropped GL name is queued for deletion on the GL thread, like the crate's render targets
impl Drop for GlCustomSamplerObject {
    fn drop(&mut self) {
        enqueue_gl_custom_deletion(&self.delete_queue, GlDeletion::Sampler(self.sampler));
    }
}

// flight-lint: allow(sugar-delegates) D17 a dropped GL name is queued for deletion on the GL thread, like the crate's render targets
impl Drop for GlCustomTextureObject {
    fn drop(&mut self) {
        let deletion = match self.storage {
            GlCustomTextureStorage::Renderbuffer(renderbuffer) => {
                GlDeletion::Renderbuffer(renderbuffer)
            }
            GlCustomTextureStorage::Texture(texture) => GlDeletion::Texture(texture),
        };
        enqueue_gl_custom_deletion(&self.delete_queue, deletion);
    }
}

const COLOR_WRITE_ALL: u32 = 15;
// The stencil face state of a pipeline that uses no stencil.
const GL_CUSTOM_STENCIL_FACE_UNUSED: GlCustomStencilFaceState = GlCustomStencilFaceState {
    compare: GlCustomCompareFunction::Always,
    depth_fail_operation: GlCustomStencilOperation::Keep,
    fail_operation: GlCustomStencilOperation::Keep,
    pass_operation: GlCustomStencilOperation::Keep,
};
const USAGE_INDEX: u32 = 2;
const USAGE_UNIFORM: u32 = 4;
const USAGE_VERTEX: u32 = 1;
