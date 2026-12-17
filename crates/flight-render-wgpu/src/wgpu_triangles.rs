//! flight-compiler: target-native

//! The shared indexed-triangle draw on WebGPU (TS `wgpuTriangles.ts`): one `draw_indexed` for a 2D
//! triangle list, under TriangleBatch and, later, stored shapes and skinned meshes.

// flight-lint: allow-file(contract-vocabulary) D17 the triangle draw takes native wgpu buffers, bind groups and the live render pass

use std::collections::HashMap;

use flight_materials::BlendMode;
use flight_render::contract::{
    compact_render_triangle_indices, get_render_triangles_draw_index_count,
    resolve_render_triangle_cull_face,
};
use flight_render::{RenderTriangleCullFace, RenderTrianglesLike};

use crate::types::*;
use crate::wgpu_blend_mode::{
    get_wgpu_blend_realization_key, resolve_wgpu_blend_realization, to_wgpu_blend_state,
};
use crate::wgpu_command_observer::{
    WgpuCommandRecord, WgpuRenderPipelineRecord, draw_wgpu_render_pass_indexed,
    record_wgpu_command, set_wgpu_render_pass_bind_group, set_wgpu_render_pass_index_buffer,
    set_wgpu_render_pass_pipeline, set_wgpu_render_pass_vertex_buffer, write_wgpu_buffer_recorded,
    write_wgpu_texture_recorded,
};
use crate::wgpu_frame::retire_wgpu_buffer;
use crate::wgpu_render_state::{
    get_wgpu_render_state_device_resources, get_wgpu_render_state_native_device,
    get_wgpu_render_state_runtime, get_wgpu_render_state_runtime_mut,
};

/// An empty buffer set for one triangle list (TS `createWgpuTrianglesBuffers`); buffers are
/// allocated by the first draw.
pub fn create_wgpu_triangles_buffers() -> WgpuTrianglesBuffers {
    return WgpuTrianglesBuffers::default();
}

/// Retires every buffer of `buffers` (an in-flight submit may still read them) and empties the set
/// (TS `disposeWgpuTrianglesBuffers`).
pub fn dispose_wgpu_triangles_buffers(
    state: &mut WgpuRenderState,
    buffers: &mut WgpuTrianglesBuffers,
) {
    let owned = std::mem::take(buffers);
    for buffer in [
        owned.color_buffer,
        owned.index_buffer,
        owned.position_buffer,
        owned.uniform_buffer,
        owned.uv_buffer,
    ]
    .into_iter()
    .flatten()
    {
        retire_wgpu_buffer(state, buffer);
    }
}

/// Draws an indexed 2D triangle list in one `draw_indexed` on the open render pass (TS
/// `drawWgpuTriangles`). `buffers` is the list's own buffer set; `matrix` is the column-major
/// local-to-clip mat3. `texture_bind_group` is a group(1) texture/sampler bind group the caller
/// resolved against the device texture layout (sampling comes from the texture's own sampler), and
/// `straight_alpha` reports its alpha interpretation; `None` draws vertex colors alone. Packed
/// 0xRRGGBBAA vertex colors are unpacked in the shader from a uint32 attribute; a list without
/// colors draws white. `alpha` multiplies the result; `color_matrix`, when given, is the node's 4x5
/// row-major color matrix (bias in 0..1), applied in straight alpha. `blend_mode` selects the baked
/// fixed-function blend, and the fill is gated by any active contour clip.
///
/// Triangles rasterize in index order with no depth test, so overlapping translucent triangles
/// composite in draw order. Culling maps local winding through the sign of the matrix determinant,
/// and index data naming a vertex past `vertex_count` is compacted so only whole, in-range
/// triangles draw. Batched draws pending on the state are flushed first.
// flight-lint: allow(f64) the f32 clip determinant widens into the shared f64 cull-face helper, which reads only its sign
pub fn draw_wgpu_triangles(
    state: &mut WgpuRenderState,
    triangles: &RenderTrianglesLike<'_>,
    buffers: &mut WgpuTrianglesBuffers,
    texture_bind_group: Option<&wgpu::BindGroup>,
    straight_alpha: bool,
    matrix: &[f32; 9],
    alpha: f32,
    color_matrix: Option<&[f32; 20]>,
    blend_mode: Option<&BlendMode>,
) {
    let draw_index_count = get_render_triangles_draw_index_count(triangles);
    if draw_index_count == Some(0) || alpha <= 0.0 {
        return;
    }
    if let Some(flush) = get_wgpu_render_state_runtime(state).flush_pending_draws {
        flush(state);
    }
    if get_wgpu_render_state_runtime(state).render_pass.is_none() {
        return;
    }
    let mut resources = ensure_wgpu_triangles_resources(state);
    let indices: &[u32] = match draw_index_count {
        Some(count) => &triangles.indices[..count],
        None => {
            compact_render_triangle_indices(&mut resources.compacted_indices, triangles);
            &resources.compacted_indices
        }
    };
    if !indices.is_empty() {
        let cull_face = resolve_render_triangle_cull_face(
            triangles.culling,
            f64::from(matrix[0] * matrix[4] - matrix[3] * matrix[1]),
        );
        let pipeline = ensure_wgpu_triangles_pipeline(state, blend_mode, cull_face);
        submit_wgpu_triangles(
            state,
            &resources,
            &pipeline,
            triangles,
            indices,
            buffers,
            texture_bind_group,
            straight_alpha,
            matrix,
            alpha,
            color_matrix,
        );
    }
    let context = get_wgpu_render_state_runtime(state).context.clone();
    if let Some(slot) = context.write().unwrap().triangles_resources.as_mut() {
        slot.compacted_indices = resources.compacted_indices;
    }
}

fn ensure_wgpu_triangles_pipeline(
    state: &WgpuRenderState,
    blend_mode: Option<&BlendMode>,
    cull_face: RenderTriangleCullFace,
) -> wgpu::RenderPipeline {
    let format = get_wgpu_render_state_runtime(state)
        .current_color_format
        .unwrap_or(state.format);
    let realization = resolve_wgpu_blend_realization(state, blend_mode);
    let key = format!(
        "{:?}|{}|{:?}",
        format,
        get_wgpu_blend_realization_key(&realization),
        cull_face
    );
    let context = get_wgpu_render_state_runtime(state).context.clone();
    let resources = {
        let guard = context.read().unwrap();
        let resources = guard
            .triangles_resources
            .as_ref()
            .expect("ensure_wgpu_triangles_resources installs the triangle resources");
        if let Some(existing) = resources.pipelines.get(&key) {
            return existing.clone();
        }
        (resources.module.clone(), resources.pipeline_layout.clone())
    };
    let (module, layout) = resources;
    let native = get_wgpu_render_state_native_device(state);
    let targets = [Some(wgpu::ColorTargetState {
        format,
        blend: Some(to_wgpu_blend_state(&realization)),
        write_mask: wgpu::ColorWrites::ALL,
    })];
    let stencil_face = wgpu::StencilFaceState {
        compare: wgpu::CompareFunction::Equal,
        fail_op: wgpu::StencilOperation::Keep,
        depth_fail_op: wgpu::StencilOperation::Keep,
        pass_op: wgpu::StencilOperation::Keep,
    };
    let depth_stencil = wgpu::DepthStencilState {
        format: wgpu::TextureFormat::Depth24PlusStencil8,
        depth_write_enabled: Some(false),
        depth_compare: Some(wgpu::CompareFunction::Always),
        stencil: wgpu::StencilState {
            front: stencil_face,
            back: stencil_face,
            read_mask: 0xff,
            write_mask: 0x00,
        },
        bias: wgpu::DepthBiasState::default(),
    };
    let pipeline = native
        .device
        .create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: None,
            layout: Some(&layout),
            vertex: wgpu::VertexState {
                module: &module,
                entry_point: Some("vs_main"),
                compilation_options: wgpu::PipelineCompilationOptions::default(),
                buffers: &[
                    Some(wgpu::VertexBufferLayout {
                        array_stride: 8,
                        step_mode: wgpu::VertexStepMode::Vertex,
                        attributes: &[wgpu::VertexAttribute {
                            format: wgpu::VertexFormat::Float32x2,
                            offset: 0,
                            shader_location: 0,
                        }],
                    }),
                    Some(wgpu::VertexBufferLayout {
                        array_stride: 12,
                        step_mode: wgpu::VertexStepMode::Vertex,
                        attributes: &[wgpu::VertexAttribute {
                            format: wgpu::VertexFormat::Float32x3,
                            offset: 0,
                            shader_location: 1,
                        }],
                    }),
                    Some(wgpu::VertexBufferLayout {
                        array_stride: 4,
                        step_mode: wgpu::VertexStepMode::Vertex,
                        attributes: &[wgpu::VertexAttribute {
                            format: wgpu::VertexFormat::Uint32,
                            offset: 0,
                            shader_location: 2,
                        }],
                    }),
                ],
            },
            fragment: Some(wgpu::FragmentState {
                module: &module,
                entry_point: Some("fs_main"),
                compilation_options: wgpu::PipelineCompilationOptions::default(),
                targets: &targets,
            }),
            primitive: wgpu::PrimitiveState {
                topology: wgpu::PrimitiveTopology::TriangleList,
                front_face: wgpu::FrontFace::Ccw,
                cull_mode: match cull_face {
                    RenderTriangleCullFace::Back => Some(wgpu::Face::Back),
                    RenderTriangleCullFace::Front => Some(wgpu::Face::Front),
                    RenderTriangleCullFace::None => None,
                },
                ..wgpu::PrimitiveState::default()
            },
            depth_stencil: Some(depth_stencil.clone()),
            multisample: wgpu::MultisampleState::default(),
            multiview_mask: None,
            cache: None,
        });
    record_wgpu_command(&native, || {
        return WgpuCommandRecord::CreateRenderPipeline(WgpuRenderPipelineRecord {
            depth_stencil: Some(depth_stencil.clone()),
            pipeline: pipeline.clone(),
            targets: targets.to_vec(),
        });
    });
    if let Some(resources) = context.write().unwrap().triangles_resources.as_mut() {
        resources.pipelines.insert(key, pipeline.clone());
    }
    return pipeline;
}

/// The triangle shader, layouts, white fallback texture and pipeline cache for the state's device
/// (TS `ensureWgpuTrianglesResources`), created on first use. Returns a copy of the handles.
pub fn ensure_wgpu_triangles_resources(state: &WgpuRenderState) -> WgpuTrianglesResources {
    let context = get_wgpu_render_state_runtime(state).context.clone();
    if let Some(existing) = &context.read().unwrap().triangles_resources {
        return existing.clone();
    }
    let native = get_wgpu_render_state_native_device(state);
    let device = &native.device;
    let device_resources = get_wgpu_render_state_device_resources(state);
    let uniform_bind_group_layout =
        device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: None,
            entries: &[wgpu::BindGroupLayoutEntry {
                binding: 0,
                visibility: wgpu::ShaderStages::VERTEX | wgpu::ShaderStages::FRAGMENT,
                ty: wgpu::BindingType::Buffer {
                    ty: wgpu::BufferBindingType::Uniform,
                    has_dynamic_offset: false,
                    min_binding_size: None,
                },
                count: None,
            }],
        });
    let white_texture = device.create_texture(&wgpu::TextureDescriptor {
        label: None,
        size: wgpu::Extent3d {
            width: 1,
            height: 1,
            depth_or_array_layers: 1,
        },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: wgpu::TextureFormat::Rgba8Unorm,
        usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
        view_formats: &[],
    });
    write_wgpu_texture_recorded(
        &native,
        white_texture.as_image_copy(),
        &[255, 255, 255, 255],
        wgpu::TexelCopyBufferLayout {
            offset: 0,
            bytes_per_row: Some(4),
            rows_per_image: None,
        },
        wgpu::Extent3d {
            width: 1,
            height: 1,
            depth_or_array_layers: 1,
        },
    );
    let white_view = white_texture.create_view(&wgpu::TextureViewDescriptor::default());
    let resources = WgpuTrianglesResources {
        compacted_indices: Vec::new(),
        module: device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: None,
            source: wgpu::ShaderSource::Wgsl(TRIANGLES_WGSL.into()),
        }),
        pipeline_layout: device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: None,
            bind_group_layouts: &[
                Some(&uniform_bind_group_layout),
                Some(&device_resources.texture_bind_group_layout),
            ],
            immediate_size: 0,
        }),
        pipelines: HashMap::new(),
        uniform_bind_group_layout,
        white_bind_group: device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: None,
            layout: &device_resources.texture_bind_group_layout,
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: wgpu::BindingResource::TextureView(&white_view),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: wgpu::BindingResource::Sampler(&device_resources.nearest_sampler),
                },
            ],
        }),
        white_texture,
    };
    context.write().unwrap().triangles_resources = Some(resources.clone());
    return resources;
}

fn ensure_wgpu_triangles_stream(
    state: &mut WgpuRenderState,
    buffer: &mut Option<wgpu::Buffer>,
    capacity: &mut u64,
    byte_length: u64,
    usage: wgpu::BufferUsages,
) -> wgpu::Buffer {
    if let Some(existing) = buffer.as_ref()
        && *capacity >= byte_length
    {
        return existing.clone();
    }
    if let Some(existing) = buffer.take() {
        retire_wgpu_buffer(state, existing);
    }
    let size = 16.max(byte_length).max(*capacity * 2);
    let created = get_wgpu_render_state_native_device(state)
        .device
        .create_buffer(&wgpu::BufferDescriptor {
            label: None,
            size,
            usage: usage | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
    *buffer = Some(created.clone());
    *capacity = size;
    return created;
}

fn get_wgpu_triangles_bytes<T: Copy>(values: &[T]) -> &[u8] {
    // SAFETY: u8 has alignment one, T is a plain scalar, and the view shares the input lifetime.
    return unsafe {
        std::slice::from_raw_parts(values.as_ptr().cast::<u8>(), std::mem::size_of_val(values))
    };
}

// Uniform layout: mat3x3f matrix as three padded columns (words 0..11), four color-matrix rows
// (12..27), the color bias (28..31), alpha (32) and a flag word (33: 1 textured, 2 straight texture
// alpha, 4 color matrix, 8 vertex colors), padded to 144 bytes. Every word is a native 32-bit value
// written as raw bits, so the f32 fields and the u32 flag word share one array.
fn get_wgpu_triangles_uniforms(
    matrix: &[f32; 9],
    alpha: f32,
    color_matrix: Option<&[f32; 20]>,
    textured: bool,
    straight_alpha: bool,
    colored: bool,
) -> [u32; TRIANGLES_UNIFORM_WORDS] {
    let mut out = [0_u32; TRIANGLES_UNIFORM_WORDS];
    for column in 0..3 {
        for row in 0..3 {
            out[column * 4 + row] = matrix[column * 3 + row].to_bits();
        }
    }
    if let Some(values) = color_matrix {
        for row in 0..4 {
            for column in 0..4 {
                out[12 + row * 4 + column] = values[row * 5 + column].to_bits();
            }
            out[28 + row] = values[row * 5 + 4].to_bits();
        }
    }
    out[32] = (alpha).to_bits();
    out[33] = u32::from(textured)
        | if textured && straight_alpha { 2 } else { 0 }
        | if color_matrix.is_some() { 4 } else { 0 }
        | if colored { 8 } else { 0 };
    return out;
}

fn submit_wgpu_triangles(
    state: &mut WgpuRenderState,
    resources: &WgpuTrianglesResources,
    pipeline: &wgpu::RenderPipeline,
    triangles: &RenderTrianglesLike<'_>,
    indices: &[u32],
    buffers: &mut WgpuTrianglesBuffers,
    texture_bind_group: Option<&wgpu::BindGroup>,
    straight_alpha: bool,
    matrix: &[f32; 9],
    alpha: f32,
    color_matrix: Option<&[f32; 20]>,
) {
    let native = get_wgpu_render_state_native_device(state);
    let vertex_count = triangles.vertex_count;
    let positions = &triangles.positions[..vertex_count * 2];
    let uvs = &triangles.uvs[..vertex_count * 3];
    let position_buffer = ensure_wgpu_triangles_stream(
        state,
        &mut buffers.position_buffer,
        &mut buffers.position_capacity,
        std::mem::size_of_val(positions) as u64,
        wgpu::BufferUsages::VERTEX,
    );
    let uv_buffer = ensure_wgpu_triangles_stream(
        state,
        &mut buffers.uv_buffer,
        &mut buffers.uv_capacity,
        std::mem::size_of_val(uvs) as u64,
        wgpu::BufferUsages::VERTEX,
    );
    let index_buffer = ensure_wgpu_triangles_stream(
        state,
        &mut buffers.index_buffer,
        &mut buffers.index_capacity,
        std::mem::size_of_val(indices) as u64,
        wgpu::BufferUsages::INDEX,
    );
    write_wgpu_buffer_recorded(
        &native,
        &position_buffer,
        0,
        get_wgpu_triangles_bytes(positions),
    );
    write_wgpu_buffer_recorded(&native, &uv_buffer, 0, get_wgpu_triangles_bytes(uvs));
    write_wgpu_buffer_recorded(&native, &index_buffer, 0, get_wgpu_triangles_bytes(indices));
    // A list without colors binds its uv stream in the color slot (12 bytes per vertex covers the
    // 4-byte reads); the shader ignores it and draws white.
    let color_buffer = match triangles.colors {
        Some(colors) => {
            let colors = &colors[..vertex_count];
            let buffer = ensure_wgpu_triangles_stream(
                state,
                &mut buffers.color_buffer,
                &mut buffers.color_capacity,
                std::mem::size_of_val(colors) as u64,
                wgpu::BufferUsages::VERTEX,
            );
            write_wgpu_buffer_recorded(&native, &buffer, 0, get_wgpu_triangles_bytes(colors));
            buffer
        }
        None => uv_buffer.clone(),
    };

    let uniforms = get_wgpu_triangles_uniforms(
        matrix,
        alpha,
        color_matrix,
        texture_bind_group.is_some(),
        straight_alpha,
        triangles.colors.is_some(),
    );
    if buffers.uniform_buffer.is_none() {
        let uniform_buffer = native.device.create_buffer(&wgpu::BufferDescriptor {
            label: None,
            size: TRIANGLES_UNIFORM_BYTES,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        buffers.uniform_bind_group =
            Some(native.device.create_bind_group(&wgpu::BindGroupDescriptor {
                label: None,
                layout: &resources.uniform_bind_group_layout,
                entries: &[wgpu::BindGroupEntry {
                    binding: 0,
                    resource: uniform_buffer.as_entire_binding(),
                }],
            }));
        buffers.uniform_buffer = Some(uniform_buffer);
    }
    let uniform_buffer = buffers
        .uniform_buffer
        .clone()
        .expect("the uniform buffer was just ensured");
    write_wgpu_buffer_recorded(
        &native,
        &uniform_buffer,
        0,
        get_wgpu_triangles_bytes(&uniforms),
    );

    let uniform_bind_group = buffers
        .uniform_bind_group
        .clone()
        .expect("the uniform bind group was just ensured");
    let texture_bind_group = texture_bind_group
        .unwrap_or(&resources.white_bind_group)
        .clone();
    set_wgpu_render_pass_pipeline(state, pipeline);
    let runtime = get_wgpu_render_state_runtime_mut(state);
    let mask_depth = runtime.current_mask_depth;
    if let Some(pass) = runtime.render_pass.as_mut() {
        pass.set_stencil_reference(mask_depth);
    }
    set_wgpu_render_pass_bind_group(state, 0, &uniform_bind_group, &[]);
    set_wgpu_render_pass_bind_group(state, 1, &texture_bind_group, &[]);
    set_wgpu_render_pass_vertex_buffer(state, 0, &position_buffer);
    set_wgpu_render_pass_vertex_buffer(state, 1, &uv_buffer);
    set_wgpu_render_pass_vertex_buffer(state, 2, &color_buffer);
    set_wgpu_render_pass_index_buffer(state, &index_buffer, wgpu::IndexFormat::Uint32);
    draw_wgpu_render_pass_indexed(state, indices.len() as u32, 1, 0, 0, 0);
}

const TRIANGLES_UNIFORM_BYTES: u64 = 144;
const TRIANGLES_UNIFORM_WORDS: usize = 36;

// The third texture coordinate is carried for the reserved perspective slot and not read yet. The
// texture is sampled unconditionally (uniform control flow); an untextured list samples white.
const TRIANGLES_WGSL: &str = r"
struct TrianglesUniforms {
  matrix : mat3x3f,
  colorRow0 : vec4f,
  colorRow1 : vec4f,
  colorRow2 : vec4f,
  colorRow3 : vec4f,
  colorBias : vec4f,
  alpha : f32,
  flags : u32,
}
@group(0) @binding(0) var<uniform> u : TrianglesUniforms;
@group(1) @binding(0) var tex : texture_2d<f32>;
@group(1) @binding(1) var smp : sampler;
struct VertexOut {
  @builtin(position) position : vec4f,
  @location(0) uv : vec2f,
  @location(1) color : vec4f,
}
@vertex fn vs_main(@location(0) position : vec2f, @location(1) uvw : vec3f, @location(2) packed : u32) -> VertexOut {
  var out : VertexOut;
  let clip = u.matrix * vec3f(position, 1.0);
  out.position = vec4f(clip.xy, 0.0, 1.0);
  out.uv = uvw.xy;
  out.color = vec4f(1.0);
  if ((u.flags & 8u) != 0u) {
    out.color = vec4f(
      f32((packed >> 24u) & 255u),
      f32((packed >> 16u) & 255u),
      f32((packed >> 8u) & 255u),
      f32(packed & 255u)
    ) / 255.0;
  }
  return out;
}
@fragment fn fs_main(in : VertexOut) -> @location(0) vec4f {
  var sampled = textureSample(tex, smp, in.uv);
  var color = vec4f(in.color.rgb * in.color.a, in.color.a);
  if ((u.flags & 1u) != 0u) {
    if ((u.flags & 2u) != 0u) { sampled = vec4f(sampled.rgb * sampled.a, sampled.a); }
    color = color * sampled;
  }
  if ((u.flags & 4u) != 0u) {
    var straight = vec4f(0.0);
    if (color.a > 0.0) { straight = vec4f(color.rgb / color.a, color.a); }
    straight = clamp(vec4f(dot(u.colorRow0, straight), dot(u.colorRow1, straight), dot(u.colorRow2, straight),
      dot(u.colorRow3, straight)) + u.colorBias, vec4f(0.0), vec4f(1.0));
    color = vec4f(straight.rgb * straight.a, straight.a);
  }
  color = color * clamp(u.alpha, 0.0, 1.0);
  if (color.a <= 0.0) { discard; }
  return color;
}
";
