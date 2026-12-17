//! flight-compiler: target-native

//! The 2D batch pipeline for CustomShaderMaterial on WebGPU (TS `wgpuCustomShaderBatch.ts`), shared
//! by QuadBatch and TriangleBatch: one WGSL hook source per shader key composed into a module Flight
//! writes around it. A batch whose material cannot draw draws nothing; `explain_wgpu_custom_shader_batch`
//! reports why and `enable_wgpu_custom_shader_batch_guards` warns once per key.

// flight-lint: allow-file(contract-vocabulary) D17 the custom batch draw takes native wgpu buffers, bind groups and the live render pass

use std::collections::HashMap;
use std::sync::Arc;

use flight_materials::{BlendMode, CustomShaderMaterial, ShaderAttribute, UniformValue};
use flight_node::NodeRef;
use flight_quadbatch::QuadBatch;
use flight_registry::{KindMap, with_kind_map_entry};
use flight_render::contract::{
    compact_render_triangle_indices, get_render_triangles_draw_index_count,
    resolve_render_triangle_cull_face,
};
use flight_render::{RenderTriangleCullFace, RenderTrianglesLike, SCENE2D_WORKING_COLOR_SPACE};
use flight_render_wgpu::contract::{
    draw_wgpu_render_pass_indexed, resolve_wgpu_texture_sampler_bind_group,
    set_wgpu_render_pass_bind_group, set_wgpu_render_pass_index_buffer,
    set_wgpu_render_pass_pipeline, set_wgpu_render_pass_vertex_buffer, write_wgpu_buffer_recorded,
    write_wgpu_texture_recorded,
};
use flight_render_wgpu::{
    WgpuCustomBatchProgram, WgpuCustomBatchResources, WgpuCustomBatchShaderSource, WgpuRenderState,
    get_wgpu_blend_realization_key, get_wgpu_render_state_device_resources,
    get_wgpu_render_state_native_device, get_wgpu_render_state_runtime,
    get_wgpu_render_state_runtime_mut, resolve_wgpu_blend_realization, resolve_wgpu_texture,
    retire_wgpu_buffer, to_wgpu_blend_state,
};
use flight_texture::{TextureUvTransform, has_texture_source};
use flight_trianglebatch::TriangleBatch;

use crate::types::{
    WgpuCustomShaderBatchBuffers, WgpuCustomShaderBatchExplanation, WgpuCustomShaderBatchStatus,
};

/// An empty per-node buffer set for a custom-shaded batch (TS `createWgpuCustomShaderBatchBuffers`).
pub fn create_wgpu_custom_shader_batch_buffers() -> WgpuCustomShaderBatchBuffers {
    return WgpuCustomShaderBatchBuffers::default();
}

/// Composes the WGSL module for one batch hook source and stream/uniform/texture layout (TS
/// `composeWgpuCustomBatchShaderSource`).
pub fn compose_wgpu_custom_batch_shader_source(
    source: &WgpuCustomBatchShaderSource,
    attributes: &[(String, usize)],
    uniforms: &[String],
    textures: &[String],
) -> String {
    let mut lines: Vec<String> = [
        "struct FlightUniforms {",
        "  matrix : mat3x3f,",
        "  colorRow0 : vec4f,",
        "  colorRow1 : vec4f,",
        "  colorRow2 : vec4f,",
        "  colorRow3 : vec4f,",
        "  colorBias : vec4f,",
        "  alpha : f32,",
        "  flags : u32,",
        "  alphaCutoff : f32,",
        "}",
        "@group(0) @binding(0) var<uniform> flight : FlightUniforms;",
        "struct FlightCustomUniforms {",
    ]
    .iter()
    .map(|line| line.to_string())
    .collect();
    if uniforms.is_empty() {
        lines.push("  flightUnused : vec4f,".to_string());
    }
    for name in uniforms {
        lines.push(format!("  {name} : vec4f,"));
    }
    lines.push("}".to_string());
    lines.push("@group(0) @binding(1) var<uniform> custom : FlightCustomUniforms;".to_string());
    lines.push("@group(1) @binding(0) var flightNodeTexture : texture_2d<f32>;".to_string());
    lines.push("@group(1) @binding(1) var flightNodeSampler : sampler;".to_string());
    for (i, name) in textures.iter().enumerate() {
        lines.push(format!(
            "@group({}) @binding(0) var flightTexture_{name} : texture_2d<f32>;",
            2 + i
        ));
        lines.push(format!(
            "@group({}) @binding(1) var flightSampler_{name} : sampler;",
            2 + i
        ));
    }
    lines.push("struct FlightVertex {".to_string());
    lines.push("  @builtin(position) position : vec4f,".to_string());
    lines.push("  @location(0) texCoord : vec2f,".to_string());
    lines.push("  @location(1) color : vec4f,".to_string());
    for (i, (name, components)) in attributes.iter().enumerate() {
        lines.push(format!(
            "  @location({}) {name} : {},",
            2 + i,
            get_wgsl_float_type(*components)
        ));
    }
    lines.push("}".to_string());
    lines.push("fn flightSampleNodeTexture(uv : vec2f) -> vec4f {".to_string());
    lines.push(
        "  var sampled = textureSample(flightNodeTexture, flightNodeSampler, uv);".to_string(),
    );
    lines.push(
        "  if ((flight.flags & 2u) != 0u) { sampled = vec4f(sampled.rgb * sampled.a, sampled.a); }"
            .to_string(),
    );
    lines.push("  if ((flight.flags & 1u) == 0u) { sampled = vec4f(1.0); }".to_string());
    lines.push("  return sampled;".to_string());
    lines.push("}".to_string());
    for (i, name) in textures.iter().enumerate() {
        lines.push(format!(
            "fn flightSampleTexture_{name}(uv : vec2f) -> vec4f {{"
        ));
        lines.push(format!(
            "  var sampled = textureSample(flightTexture_{name}, flightSampler_{name}, uv);"
        ));
        lines.push(format!(
            "  if ((flight.flags & {}u) != 0u) {{ sampled = vec4f(sampled.rgb * sampled.a, sampled.a); }}",
            16_u32 << i
        ));
        lines.push("  return sampled;".to_string());
        lines.push("}".to_string());
    }
    lines.push(source.vertex.clone().unwrap_or_default());
    lines.push(source.fragment.clone());
    lines.push("@vertex fn vs_main(".to_string());
    lines.push("  @location(0) position : vec2f,".to_string());
    lines.push("  @location(1) uvw : vec3f,".to_string());
    lines.push("  @location(2) packed : u32,".to_string());
    for (i, (name, components)) in attributes.iter().enumerate() {
        lines.push(format!(
            "  @location({}) attribute_{name} : {},",
            3 + i,
            get_wgsl_float_type(*components)
        ));
    }
    lines.push(") -> FlightVertex {".to_string());
    lines.push("  var v : FlightVertex;".to_string());
    lines.push("  v.texCoord = uvw.xy;".to_string());
    lines.push("  v.color = vec4f(1.0);".to_string());
    lines.push("  if ((flight.flags & 8u) != 0u) {".to_string());
    lines.push(
        "    v.color = vec4f(f32((packed >> 24u) & 255u), f32((packed >> 16u) & 255u),".to_string(),
    );
    lines.push("      f32((packed >> 8u) & 255u), f32(packed & 255u)) / 255.0;".to_string());
    lines.push("  }".to_string());
    for (name, _) in attributes {
        lines.push(format!("  v.{name} = attribute_{name};"));
    }
    lines.push(if source.vertex.is_some() {
        "  v = flightCustomVertex(v);".to_string()
    } else {
        String::new()
    });
    // Written after the hook from the batch geometry: a hook cannot move a vertex.
    lines.push("  let clip = flight.matrix * vec3f(position, 1.0);".to_string());
    lines.push("  v.position = vec4f(clip.xy, 0.0, 1.0);".to_string());
    lines.push("  return v;".to_string());
    lines.push("}".to_string());
    for line in [
        "@fragment fn fs_main(v : FlightVertex) -> @location(0) vec4f {",
        "  var color = vec4f(v.color.rgb * v.color.a, v.color.a) * flightSampleNodeTexture(v.texCoord);",
        "  color = flightCustomFragment(color, v);",
        "  if ((flight.flags & 4u) != 0u) {",
        "    var straight = vec4f(0.0);",
        "    if (color.a > 0.0) { straight = vec4f(color.rgb / color.a, color.a); }",
        "    straight = clamp(vec4f(dot(flight.colorRow0, straight), dot(flight.colorRow1, straight),",
        "      dot(flight.colorRow2, straight), dot(flight.colorRow3, straight)) + flight.colorBias, vec4f(0.0), vec4f(1.0));",
        "    color = vec4f(straight.rgb * straight.a, straight.a);",
        "  }",
        "  color = color * clamp(flight.alpha, 0.0, 1.0);",
        "  if (color.a <= 0.0) { discard; }",
        "  return color;",
        "}",
    ] {
        lines.push(line.to_string());
    }
    return lines.join("\n");
}

/// Retires every buffer of `buffers` and empties the set (TS `disposeWgpuCustomShaderBatchBuffers`).
// flight-lint: allow(hashmap-iteration) every buffer is retired; the order has no observable effect
pub fn dispose_wgpu_custom_shader_batch_buffers(
    state: &mut WgpuRenderState,
    buffers: &mut WgpuCustomShaderBatchBuffers,
) {
    let owned = std::mem::take(buffers);
    for (_, (buffer, _)) in owned.buffers {
        retire_wgpu_buffer(state, buffer);
    }
}

/// Draws an indexed triangle list through the material's batch hook source in one `draw_indexed` on
/// the open render pass (TS `drawWgpuCustomShaderTriangles`): the custom-shaded counterpart of
/// `draw_wgpu_triangles`, plus the batch's named attribute streams. Draws nothing when the material
/// cannot draw or a named texture has no source yet.
// flight-lint: allow(f64) the f32 clip determinant widens into the shared f64 cull-face helper, which reads only its sign
pub fn draw_wgpu_custom_shader_triangles(
    state: &mut WgpuRenderState,
    triangles: &RenderTrianglesLike<'_>,
    attributes: Option<&[(String, ShaderAttribute)]>,
    material: &CustomShaderMaterial,
    buffers: &mut WgpuCustomShaderBatchBuffers,
    texture_bind_group: Option<&wgpu::BindGroup>,
    straight_alpha: bool,
    matrix: &[f32; 9],
    alpha: f32,
    color_matrix: Option<&[f32; 20]>,
    blend_mode: Option<&BlendMode>,
) {
    let status =
        get_wgpu_custom_shader_batch_status(state, material, attributes, triangles.vertex_count);
    if status != WgpuCustomShaderBatchStatus::Ready {
        if let Some(guard) = get_wgpu_render_state_runtime(state)
            .registries
            .custom_batch_shader_guard
        {
            guard(
                state,
                &material.shader_key,
                get_wgpu_custom_shader_batch_status_name(status),
            );
        }
        return;
    }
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
    let mut compacted = Vec::new();
    let indices: &[u32] = match draw_index_count {
        Some(count) => &triangles.indices[..count],
        None => {
            compact_render_triangle_indices(&mut compacted, triangles);
            &compacted
        }
    };
    if indices.is_empty() {
        return;
    }

    // Named textures resolve before anything is written, so a texture still loading skips the draw.
    let mut flags = u32::from(texture_bind_group.is_some())
        | if texture_bind_group.is_some() && straight_alpha {
            2
        } else {
            0
        };
    let mut named_groups = Vec::new();
    let texture_names = get_wgpu_custom_batch_texture_names(material);
    for (i, (_, texture)) in material.textures.iter().flatten().enumerate() {
        let texture = texture.read().unwrap();
        if !has_texture_source(&*texture) {
            return;
        }
        let Some(entry) = resolve_wgpu_texture(
            state,
            &*texture,
            Some(true),
            Some(SCENE2D_WORKING_COLOR_SPACE),
        ) else {
            return;
        };
        if entry.read().unwrap().straight_alpha.unwrap_or(false) {
            flags |= 16 << i;
        }
        named_groups.push(resolve_wgpu_texture_sampler_bind_group(
            state,
            &entry,
            &texture.texture_fields().sampler,
        ));
    }

    let native = get_wgpu_render_state_native_device(state);
    let vertex_count = triangles.vertex_count;
    let positions = &triangles.positions[..vertex_count * 2];
    let uvs = &triangles.uvs[..vertex_count * 3];
    let position_buffer = write_wgpu_custom_batch_buffer(
        state,
        buffers,
        "position",
        get_wgpu_custom_batch_bytes(positions),
        wgpu::BufferUsages::VERTEX,
    );
    let uv_buffer = write_wgpu_custom_batch_buffer(
        state,
        buffers,
        "uv",
        get_wgpu_custom_batch_bytes(uvs),
        wgpu::BufferUsages::VERTEX,
    );
    let index_buffer = write_wgpu_custom_batch_buffer(
        state,
        buffers,
        "index",
        get_wgpu_custom_batch_bytes(indices),
        wgpu::BufferUsages::INDEX,
    );
    let color_buffer = match triangles.colors {
        Some(colors) => {
            flags |= 8;
            write_wgpu_custom_batch_buffer(
                state,
                buffers,
                "color",
                get_wgpu_custom_batch_bytes(&colors[..vertex_count]),
                wgpu::BufferUsages::VERTEX,
            )
        }
        None => uv_buffer.clone(),
    };
    let streams = attributes.unwrap_or(&[]);
    let stream_buffers: Vec<wgpu::Buffer> = streams
        .iter()
        .map(|(name, stream)| {
            return write_wgpu_custom_batch_buffer(
                state,
                buffers,
                &format!("stream:{name}"),
                get_wgpu_custom_batch_bytes(&stream.values[..vertex_count * stream.components]),
                wgpu::BufferUsages::VERTEX,
            );
        })
        .collect();

    let uniform_names = get_wgpu_custom_batch_uniform_names(material);
    let layout: Vec<(String, usize)> = streams
        .iter()
        .map(|(name, stream)| (name.clone(), stream.components))
        .collect();
    let (program_key, program) =
        ensure_wgpu_custom_batch_program(state, material, &layout, &uniform_names, &texture_names);
    let flight_uniforms =
        get_wgpu_custom_batch_uniforms(matrix, alpha, color_matrix, flags, material.alpha_cutoff);
    let flight_buffer = write_wgpu_custom_batch_buffer(
        state,
        buffers,
        "uniform:flight",
        get_wgpu_custom_batch_bytes(&flight_uniforms),
        wgpu::BufferUsages::UNIFORM,
    );
    let mut custom_values = vec![0.0_f32; uniform_names.len().max(1) * 4];
    for (i, name) in uniform_names.iter().enumerate() {
        match material
            .uniforms
            .as_ref()
            .and_then(|uniforms| uniforms.get(name))
        {
            Some(UniformValue::Scalar(value)) => custom_values[i * 4] = *value,
            Some(UniformValue::Array(values)) => {
                for (k, value) in values.iter().take(4).enumerate() {
                    custom_values[i * 4 + k] = *value;
                }
            }
            None => {}
        }
    }
    let custom_bytes = (custom_values.len() * 4) as u64;
    let custom_buffer = write_wgpu_custom_batch_buffer(
        state,
        buffers,
        "uniform:custom",
        get_wgpu_custom_batch_bytes(&custom_values),
        wgpu::BufferUsages::UNIFORM,
    );
    if buffers.uniform_bind_group.is_none() || buffers.custom_uniform_bytes != custom_bytes {
        buffers.custom_uniform_bytes = custom_bytes;
        let resources = get_wgpu_custom_batch_resources(state);
        buffers.uniform_bind_group =
            Some(native.device.create_bind_group(&wgpu::BindGroupDescriptor {
                label: None,
                layout: &resources.uniform_bind_group_layout,
                entries: &[
                    wgpu::BindGroupEntry {
                        binding: 0,
                        resource: flight_buffer.as_entire_binding(),
                    },
                    wgpu::BindGroupEntry {
                        binding: 1,
                        resource: custom_buffer.as_entire_binding(),
                    },
                ],
            }));
    }
    let uniform_bind_group = buffers
        .uniform_bind_group
        .clone()
        .expect("the uniform bind group was just ensured");

    let cull_face = resolve_render_triangle_cull_face(
        triangles.culling,
        f64::from(matrix[0] * matrix[4] - matrix[3] * matrix[1]),
    );
    let pipeline =
        ensure_wgpu_custom_batch_pipeline(state, &program_key, &program, blend_mode, cull_face);
    let white_bind_group = get_wgpu_custom_batch_resources(state).white_bind_group;
    set_wgpu_render_pass_pipeline(state, &pipeline);
    let runtime = get_wgpu_render_state_runtime_mut(state);
    let mask_depth = runtime.current_mask_depth;
    if let Some(pass) = runtime.render_pass.as_mut() {
        pass.set_stencil_reference(mask_depth);
    }
    set_wgpu_render_pass_bind_group(state, 0, &uniform_bind_group, &[]);
    set_wgpu_render_pass_bind_group(
        state,
        1,
        texture_bind_group.unwrap_or(&white_bind_group),
        &[],
    );
    for (i, group) in named_groups.iter().enumerate() {
        set_wgpu_render_pass_bind_group(state, 2 + i as u32, group, &[]);
    }
    set_wgpu_render_pass_vertex_buffer(state, 0, &position_buffer);
    set_wgpu_render_pass_vertex_buffer(state, 1, &uv_buffer);
    // A list without colors binds its uv stream in the color slot; the shader ignores it.
    set_wgpu_render_pass_vertex_buffer(state, 2, &color_buffer);
    for (i, buffer) in stream_buffers.iter().enumerate() {
        set_wgpu_render_pass_vertex_buffer(state, 3 + i as u32, buffer);
    }
    set_wgpu_render_pass_index_buffer(state, &index_buffer, wgpu::IndexFormat::Uint32);
    draw_wgpu_render_pass_indexed(state, indices.len() as u32, 1, 0, 0, 0);
}

fn ensure_wgpu_custom_batch_pipeline(
    state: &WgpuRenderState,
    program_key: &str,
    program: &WgpuCustomBatchProgram,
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
    if let Some(existing) = program.pipelines.get(&key) {
        return existing.clone();
    }
    let native = get_wgpu_render_state_native_device(state);
    let stencil_face = wgpu::StencilFaceState {
        compare: wgpu::CompareFunction::Equal,
        fail_op: wgpu::StencilOperation::Keep,
        depth_fail_op: wgpu::StencilOperation::Keep,
        pass_op: wgpu::StencilOperation::Keep,
    };
    let stream_attributes: Vec<[wgpu::VertexAttribute; 1]> = program
        .stream_components
        .iter()
        .enumerate()
        .map(|(i, components)| {
            return [wgpu::VertexAttribute {
                format: match components {
                    1 => wgpu::VertexFormat::Float32,
                    2 => wgpu::VertexFormat::Float32x2,
                    3 => wgpu::VertexFormat::Float32x3,
                    _ => wgpu::VertexFormat::Float32x4,
                },
                offset: 0,
                shader_location: 3 + i as u32,
            }];
        })
        .collect();
    let stock = [
        (8, wgpu::VertexFormat::Float32x2),
        (12, wgpu::VertexFormat::Float32x3),
        (4, wgpu::VertexFormat::Uint32),
    ]
    .iter()
    .enumerate()
    .map(|(i, (stride, format))| {
        return (
            *stride,
            [wgpu::VertexAttribute {
                format: *format,
                offset: 0,
                shader_location: i as u32,
            }],
        );
    })
    .collect::<Vec<_>>();
    let mut vertex_buffers: Vec<Option<wgpu::VertexBufferLayout<'_>>> = stock
        .iter()
        .map(|(stride, attributes)| {
            return Some(wgpu::VertexBufferLayout {
                array_stride: *stride,
                step_mode: wgpu::VertexStepMode::Vertex,
                attributes,
            });
        })
        .collect();
    for (attributes, components) in stream_attributes.iter().zip(&program.stream_components) {
        vertex_buffers.push(Some(wgpu::VertexBufferLayout {
            array_stride: (*components * 4) as u64,
            step_mode: wgpu::VertexStepMode::Vertex,
            attributes,
        }));
    }
    let pipeline = native
        .device
        .create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: None,
            layout: Some(&program.pipeline_layout),
            vertex: wgpu::VertexState {
                module: &program.module,
                entry_point: Some("vs_main"),
                compilation_options: wgpu::PipelineCompilationOptions::default(),
                buffers: &vertex_buffers,
            },
            fragment: Some(wgpu::FragmentState {
                module: &program.module,
                entry_point: Some("fs_main"),
                compilation_options: wgpu::PipelineCompilationOptions::default(),
                targets: &[Some(wgpu::ColorTargetState {
                    format,
                    blend: Some(to_wgpu_blend_state(&realization)),
                    write_mask: wgpu::ColorWrites::ALL,
                })],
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
            depth_stencil: Some(wgpu::DepthStencilState {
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
            }),
            multisample: wgpu::MultisampleState::default(),
            multiview_mask: None,
            cache: None,
        });
    let context = get_wgpu_render_state_runtime(state).context.clone();
    if let Some(resources) = context.write().unwrap().custom_batch_resources.as_mut()
        && let Some(entry) = resources.programs.get_mut(program_key)
    {
        entry.pipelines.insert(key, pipeline.clone());
    }
    return pipeline;
}

fn ensure_wgpu_custom_batch_program(
    state: &WgpuRenderState,
    material: &CustomShaderMaterial,
    layout: &[(String, usize)],
    uniform_names: &[String],
    texture_names: &[String],
) -> (String, WgpuCustomBatchProgram) {
    let resources = get_wgpu_custom_batch_resources(state);
    let key = format!(
        "{}|{}|{}|{}",
        material.shader_key,
        layout
            .iter()
            .map(|(name, n)| format!("{name}:{n}"))
            .collect::<Vec<_>>()
            .join(","),
        uniform_names.join(","),
        texture_names.join(",")
    );
    if let Some(existing) = resources.programs.get(&key) {
        return (key, existing.clone());
    }
    let source = get_wgpu_render_state_runtime(state)
        .registries
        .custom_batch_shaders
        .as_ref()
        .and_then(|table| table.entries.get(&material.shader_key).cloned())
        .expect("explain_wgpu_custom_shader_batch reported a registered source");
    let native = get_wgpu_render_state_native_device(state);
    let device_resources = get_wgpu_render_state_device_resources(state);
    let texture_layout = &device_resources.texture_bind_group_layout;
    let mut group_layouts = vec![
        Some(&resources.uniform_bind_group_layout),
        Some(texture_layout),
    ];
    for _ in texture_names {
        group_layouts.push(Some(texture_layout));
    }
    let program = WgpuCustomBatchProgram {
        module: native
            .device
            .create_shader_module(wgpu::ShaderModuleDescriptor {
                label: None,
                source: wgpu::ShaderSource::Wgsl(
                    compose_wgpu_custom_batch_shader_source(
                        &source,
                        layout,
                        uniform_names,
                        texture_names,
                    )
                    .into(),
                ),
            }),
        pipeline_layout: native
            .device
            .create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
                label: None,
                bind_group_layouts: &group_layouts,
                immediate_size: 0,
            }),
        pipelines: HashMap::new(),
        stream_components: layout.iter().map(|(_, n)| *n).collect(),
    };
    let context = get_wgpu_render_state_runtime(state).context.clone();
    if let Some(slot) = context.write().unwrap().custom_batch_resources.as_mut() {
        slot.programs.insert(key.clone(), program.clone());
    }
    return (key, program);
}

/// Why `material` would or would not draw on the QuadBatch or TriangleBatch `source` on this state
/// (TS `explainWgpuCustomShaderBatch`): `Ready`, or the first blocking reason. The batch's streams and
/// element count (quads or vertices) are read from the node.
// flight-lint: allow(conform-params) D5 the TS streams and element count are read from the batch node they belong to, which is what crosses the C surface
pub fn explain_wgpu_custom_shader_batch(
    state: &WgpuRenderState,
    material: &CustomShaderMaterial,
    source: &NodeRef,
) -> WgpuCustomShaderBatchExplanation {
    let node = source.read().unwrap();
    let any = node.as_any();
    let (attributes, element_count) = if let Some(batch) = any.downcast_ref::<TriangleBatch>() {
        (batch.data.attributes.clone(), batch.data.vertex_count)
    } else if let Some(batch) = any.downcast_ref::<QuadBatch>() {
        (batch.data.attributes.clone(), batch.data.instance_count)
    } else {
        (None, 0)
    };
    return WgpuCustomShaderBatchExplanation {
        status: get_wgpu_custom_shader_batch_status(
            state,
            material,
            attributes.as_deref(),
            element_count,
        ),
    };
}

fn get_wgpu_custom_batch_bytes<T: Copy>(values: &[T]) -> &[u8] {
    // SAFETY: u8 has alignment one, T is a plain scalar, and the view shares the input lifetime.
    return unsafe {
        std::slice::from_raw_parts(values.as_ptr().cast::<u8>(), std::mem::size_of_val(values))
    };
}

fn get_wgpu_custom_batch_resources(state: &WgpuRenderState) -> WgpuCustomBatchResources {
    let context = get_wgpu_render_state_runtime(state).context.clone();
    if let Some(existing) = &context.read().unwrap().custom_batch_resources {
        return existing.clone();
    }
    let native = get_wgpu_render_state_native_device(state);
    let device = &native.device;
    let device_resources = get_wgpu_render_state_device_resources(state);
    let uniform_entry = |binding: u32| {
        return wgpu::BindGroupLayoutEntry {
            binding,
            visibility: wgpu::ShaderStages::VERTEX | wgpu::ShaderStages::FRAGMENT,
            ty: wgpu::BindingType::Buffer {
                ty: wgpu::BufferBindingType::Uniform,
                has_dynamic_offset: false,
                min_binding_size: None,
            },
            count: None,
        };
    };
    let one = wgpu::Extent3d {
        width: 1,
        height: 1,
        depth_or_array_layers: 1,
    };
    let white_texture = device.create_texture(&wgpu::TextureDescriptor {
        label: None,
        size: one,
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
        one,
    );
    let white_view = white_texture.create_view(&wgpu::TextureViewDescriptor::default());
    let resources = WgpuCustomBatchResources {
        programs: HashMap::new(),
        uniform_bind_group_layout: device.create_bind_group_layout(
            &wgpu::BindGroupLayoutDescriptor {
                label: None,
                entries: &[uniform_entry(0), uniform_entry(1)],
            },
        ),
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
    };
    context.write().unwrap().custom_batch_resources = Some(resources.clone());
    return resources;
}

fn get_wgpu_custom_batch_texture_names(material: &CustomShaderMaterial) -> Vec<String> {
    return material
        .textures
        .iter()
        .flatten()
        .map(|(name, _)| name.clone())
        .collect();
}

// Rust keeps the material's uniforms in a map, so the members are ordered by name; WGSL reads them by
// name, so a hook source is the same on both sides.
fn get_wgpu_custom_batch_uniform_names(material: &CustomShaderMaterial) -> Vec<String> {
    let mut names: Vec<String> = material
        .uniforms
        .iter()
        .flat_map(|uniforms| uniforms.keys().cloned())
        .collect();
    names.sort();
    return names;
}

// Flight's uniform block: mat3x3f matrix as three padded columns (words 0..11), four color-matrix
// rows (12..27), the color bias (28..31), alpha (32), the flag word (33: 1 textured, 2 straight node
// texture alpha, 4 color matrix, 8 vertex colors, 16 << i straight alpha of named texture i) and the
// material's alpha cutoff (34), padded to 144 bytes.
fn get_wgpu_custom_batch_uniforms(
    matrix: &[f32; 9],
    alpha: f32,
    color_matrix: Option<&[f32; 20]>,
    flags: u32,
    alpha_cutoff: f32,
) -> [u32; FLIGHT_UNIFORM_WORDS] {
    let mut out = [0_u32; FLIGHT_UNIFORM_WORDS];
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
    out[32] = alpha.to_bits();
    out[33] = flags | if color_matrix.is_some() { 4 } else { 0 };
    out[34] = alpha_cutoff.to_bits();
    return out;
}

fn get_wgpu_custom_shader_batch_status(
    state: &WgpuRenderState,
    material: &CustomShaderMaterial,
    attributes: Option<&[(String, ShaderAttribute)]>,
    element_count: usize,
) -> WgpuCustomShaderBatchStatus {
    if material.shader_key.is_empty() {
        return WgpuCustomShaderBatchStatus::EmptyKey;
    }
    let registered = get_wgpu_render_state_runtime(state)
        .registries
        .custom_batch_shaders
        .as_ref()
        .is_some_and(|table| table.entries.get(&material.shader_key).is_some());
    if !registered {
        return WgpuCustomShaderBatchStatus::MissingSource;
    }
    let streams = attributes.unwrap_or(&[]);
    if streams.len() > MAX_ATTRIBUTE_STREAMS {
        return WgpuCustomShaderBatchStatus::TooManyAttributes;
    }
    for (name, stream) in streams {
        if !is_wgsl_identifier(name)
            || !(1..=4).contains(&stream.components)
            || stream.values.len() < element_count * stream.components
        {
            return WgpuCustomShaderBatchStatus::InvalidAttribute;
        }
    }
    for (name, value) in material.uniforms.iter().flatten() {
        let too_wide = matches!(value, UniformValue::Array(values) if values.len() > 4);
        if !is_wgsl_identifier(name) || too_wide {
            return WgpuCustomShaderBatchStatus::InvalidUniform;
        }
    }
    let texture_names = get_wgpu_custom_batch_texture_names(material);
    if texture_names.len() > MAX_NAMED_TEXTURES {
        return WgpuCustomShaderBatchStatus::TooManyTextures;
    }
    if !texture_names.iter().all(|name| is_wgsl_identifier(name)) {
        return WgpuCustomShaderBatchStatus::InvalidTexture;
    }
    return WgpuCustomShaderBatchStatus::Ready;
}

/// The TS string spelling of a status, as the guard reports it.
fn get_wgpu_custom_shader_batch_status_name(status: WgpuCustomShaderBatchStatus) -> &'static str {
    return match status {
        WgpuCustomShaderBatchStatus::EmptyKey => "empty-key",
        WgpuCustomShaderBatchStatus::InvalidAttribute => "invalid-attribute",
        WgpuCustomShaderBatchStatus::InvalidTexture => "invalid-texture",
        WgpuCustomShaderBatchStatus::InvalidUniform => "invalid-uniform",
        WgpuCustomShaderBatchStatus::MissingSource => "missing-source",
        WgpuCustomShaderBatchStatus::Ready => "ready",
        WgpuCustomShaderBatchStatus::TooManyAttributes => "too-many-attributes",
        WgpuCustomShaderBatchStatus::TooManyTextures => "too-many-textures",
    };
}

fn get_wgsl_float_type(components: usize) -> String {
    return if components == 1 {
        "f32".to_string()
    } else {
        format!("vec{components}f")
    };
}

fn is_wgsl_identifier(name: &str) -> bool {
    let mut chars = name.chars();
    return chars
        .next()
        .is_some_and(|first| first.is_ascii_alphabetic())
        && chars.all(|character| character.is_ascii_alphanumeric() || character == '_');
}

/// Registers the batch-pipeline WGSL hook source for `shader_key` on this state (TS
/// `registerWgpuCustomBatchShader`); QuadBatch and TriangleBatch nodes whose CustomShaderMaterial names
/// the key draw with it. A module is built on first draw and kept per key and layout, so register
/// edited source under a new key to rebuild.
// flight-lint: allow(conform-params) D5 the TS source record crosses as its two strings, the shape the C surface carries
pub fn register_wgpu_custom_batch_shader(
    state: &mut WgpuRenderState,
    shader_key: &str,
    fragment: &str,
    vertex: Option<&str>,
) {
    let source = WgpuCustomBatchShaderSource {
        fragment: fragment.to_string(),
        vertex: vertex.map(str::to_string),
    };
    let registries = &mut get_wgpu_render_state_runtime_mut(state).registries;
    let current = registries.custom_batch_shaders.take().map_or_else(
        || KindMap {
            entries: HashMap::new(),
            key_order: Vec::new(),
        },
        |table| (*table).clone(),
    );
    registries.custom_batch_shaders = Some(Arc::new(with_kind_map_entry(
        &current,
        shader_key.to_string(),
        source,
    )));
}

fn write_wgpu_custom_batch_buffer(
    state: &mut WgpuRenderState,
    buffers: &mut WgpuCustomShaderBatchBuffers,
    name: &str,
    bytes: &[u8],
    usage: wgpu::BufferUsages,
) -> wgpu::Buffer {
    let byte_length = bytes.len() as u64;
    let buffer = match buffers.buffers.get(name) {
        Some((existing, capacity)) if *capacity >= byte_length => existing.clone(),
        previous => {
            let previous_capacity = previous.map_or(0, |(_, capacity)| *capacity);
            if let Some((existing, _)) = buffers.buffers.remove(name) {
                retire_wgpu_buffer(state, existing);
            }
            let capacity = 16.max(byte_length).max(previous_capacity * 2);
            let created = get_wgpu_render_state_native_device(state)
                .device
                .create_buffer(&wgpu::BufferDescriptor {
                    label: None,
                    size: capacity,
                    usage: usage | wgpu::BufferUsages::COPY_DST,
                    mapped_at_creation: false,
                });
            buffers
                .buffers
                .insert(name.to_string(), (created.clone(), capacity));
            // A uniform buffer changing identity invalidates the bind group that names it.
            if name.starts_with("uniform:") {
                buffers.uniform_bind_group = None;
            }
            created
        }
    };
    write_wgpu_buffer_recorded(
        &get_wgpu_render_state_native_device(state),
        &buffer,
        0,
        bytes,
    );
    return buffer;
}

const FLIGHT_UNIFORM_WORDS: usize = 36;
// Positions, texture coordinates and colors take buffers 0-2; WebGPU guarantees 8 vertex buffers.
const MAX_ATTRIBUTE_STREAMS: usize = 5;
// Groups 0 and 1 are Flight's; WebGPU guarantees 4 bind groups.
const MAX_NAMED_TEXTURES: usize = 2;
