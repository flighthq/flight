//! flight-compiler: target-native

//! The 2D batch pipeline for CustomShaderMaterial on GL (TS `glCustomShaderBatch.ts`), shared by
//! QuadBatch and TriangleBatch: one GLSL hook source per shader key composed into a program Flight
//! writes around it. A batch whose material cannot draw draws nothing;
//! `explain_gl_custom_shader_batch` reports why and `enable_gl_custom_shader_batch_guards` warns once
//! per key.

// flight-lint: allow-file(contract-vocabulary) D17 the custom batch draw takes glow native handles and thread-bound render-gl state

use std::collections::HashMap;
use std::sync::Arc;

use flight_materials::{CustomShaderMaterial, ShaderAttribute, UniformValue};
use flight_node::NodeRef;
use flight_quadbatch::QuadBatch;
use flight_registry::{KindMap, with_kind_map_entry};
use flight_render::contract::{
    compact_render_triangle_indices, get_render_triangles_draw_index_count,
    resolve_render_triangle_cull_face,
};
use flight_render::{RenderTriangleCullFace, RenderTrianglesLike, SCENE2D_WORKING_COLOR_SPACE};
use flight_render_gl::contract::ensure_gl_triangles_resources;
use flight_render_gl::{
    GlBoundShader, GlCustomBatchShaderSource, GlRenderState, GlTextureRealization,
    bind_gl_texture_realization, create_gl_program, register_gl_context_teardown,
    resolve_gl_texture,
};
use flight_texture::has_texture_source;
use flight_trianglebatch::TriangleBatch;
use glow::HasContext;

use crate::gl_quad_batch_common::current_gl_straight_alpha;
use crate::scene2d_gl_runtime::ensure_scene2d_gl_context_runtime;
use crate::types::{
    GlCustomBatchProgram, GlCustomShaderBatchExplanation, GlCustomShaderBatchStatus,
};

/// Composes the vertex and fragment GLSL for one batch hook source and stream/texture layout (TS
/// `composeGlCustomBatchShaderSource`), returned as `(vertex, fragment)`.
pub fn compose_gl_custom_batch_shader_source(
    source: &GlCustomBatchShaderSource,
    attributes: &[(String, usize)],
    textures: &[String],
) -> (String, String) {
    let varyings: Vec<String> = attributes
        .iter()
        .map(|(name, components)| format!("{} v_{name};", get_glsl_float_type(*components)))
        .collect();
    let mut vertex: Vec<String> = vec![
        "#version 300 es".into(),
        "precision highp float;".into(),
        "layout(location = 0) in vec2 a_position;".into(),
        "layout(location = 1) in vec3 a_texCoord;".into(),
        "layout(location = 2) in uint a_color;".into(),
    ];
    for (i, (name, components)) in attributes.iter().enumerate() {
        vertex.push(format!(
            "layout(location = {}) in {} a_{name};",
            FIRST_ATTRIBUTE_LOCATION as usize + i,
            get_glsl_float_type(*components)
        ));
    }
    vertex.push("uniform mat3 u_matrix;".into());
    vertex.push("out vec2 v_texCoord;".into());
    vertex.push("out vec4 v_color;".into());
    for line in &varyings {
        vertex.push(format!("out {line}"));
    }
    vertex.push(source.vertex.clone().unwrap_or_default());
    vertex.push("void main() {".into());
    vertex.push("  v_texCoord = a_texCoord.xy;".into());
    vertex.push(
        "  v_color = vec4(float((a_color >> 24u) & 255u), float((a_color >> 16u) & 255u),".into(),
    );
    vertex.push("    float((a_color >> 8u) & 255u), float(a_color & 255u)) / 255.0;".into());
    for (name, _) in attributes {
        vertex.push(format!("  v_{name} = a_{name};"));
    }
    vertex.push(if source.vertex.is_some() {
        "  flightCustomVertex();".into()
    } else {
        String::new()
    });
    // Written after the hook from the batch geometry: a hook cannot move a vertex.
    vertex.push("  vec3 clip = u_matrix * vec3(a_position, 1.0);".into());
    vertex.push("  gl_Position = vec4(clip.xy, 0.0, 1.0);".into());
    vertex.push("}".into());

    let mut fragment: Vec<String> = vec![
        "#version 300 es".into(),
        "precision highp float;".into(),
        "in vec2 v_texCoord;".into(),
        "in vec4 v_color;".into(),
    ];
    for line in &varyings {
        fragment.push(format!("in {line}"));
    }
    fragment.push("uniform sampler2D u_flightNodeTexture;".into());
    fragment.push("uniform bool u_flightTextured;".into());
    fragment.push("uniform bool u_flightStraightTextureAlpha;".into());
    for name in textures {
        fragment.push(format!("uniform sampler2D u_{name};"));
        fragment.push(format!("uniform bool u_flightStraight_{name};"));
    }
    for line in [
        "uniform float u_alpha;",
        "uniform float u_flightAlphaCutoff;",
        "uniform bool u_colorMatrixEnabled;",
        "uniform vec4 u_colorRow0;",
        "uniform vec4 u_colorRow1;",
        "uniform vec4 u_colorRow2;",
        "uniform vec4 u_colorRow3;",
        "uniform vec4 u_colorBias;",
        "out vec4 fragColor;",
        "vec4 flightSampleNodeTexture(vec2 uv) {",
        "  if (!u_flightTextured) return vec4(1.0);",
        "  vec4 sampled = texture(u_flightNodeTexture, uv);",
        "  if (u_flightStraightTextureAlpha) sampled.rgb *= sampled.a;",
        "  return sampled;",
        "}",
    ] {
        fragment.push(line.into());
    }
    for name in textures {
        fragment.push(format!("vec4 flightSampleTexture_{name}(vec2 uv) {{"));
        fragment.push(format!("  vec4 sampled = texture(u_{name}, uv);"));
        fragment.push(format!(
            "  if (u_flightStraight_{name}) sampled.rgb *= sampled.a;"
        ));
        fragment.push("  return sampled;".into());
        fragment.push("}".into());
    }
    fragment.push(source.fragment.clone());
    for line in [
        "void main() {",
        "  vec4 color = vec4(v_color.rgb * v_color.a, v_color.a) * flightSampleNodeTexture(v_texCoord);",
        "  color = flightCustomFragment(color);",
        "  if (u_colorMatrixEnabled) {",
        "    vec4 straight = color.a > 0.0 ? vec4(color.rgb / color.a, color.a) : vec4(0.0);",
        "    straight = clamp(vec4(dot(u_colorRow0, straight), dot(u_colorRow1, straight), dot(u_colorRow2, straight),",
        "      dot(u_colorRow3, straight)) + u_colorBias, vec4(0.0), vec4(1.0));",
        "    color = vec4(straight.rgb * straight.a, straight.a);",
        "  }",
        "  color *= clamp(u_alpha, 0.0, 1.0);",
        "  if (color.a <= 0.0) discard;",
        "  fragColor = color;",
        "}",
    ] {
        fragment.push(line.into());
    }
    return (vertex.join("\n"), fragment.join("\n"));
}

/// Draws an indexed triangle list through the material's batch hook source in one `draw_elements`
/// (TS `drawGlCustomShaderTriangles`): the custom-shaded counterpart of `draw_gl_triangles`, plus the
/// batch's named attribute streams. Draws nothing when the material cannot draw or a named texture has
/// no source yet.
// flight-lint: allow(f64) the f32 clip determinant widens into the shared f64 cull-face helper, which reads only its sign
pub fn draw_gl_custom_shader_triangles(
    state: &mut GlRenderState,
    triangles: &RenderTrianglesLike<'_>,
    attributes: Option<&[(String, ShaderAttribute)]>,
    material: &CustomShaderMaterial,
    texture: Option<GlTextureRealization>,
    matrix: &[f32; 9],
    alpha: f32,
    color_matrix: Option<&[f32; 20]>,
) {
    let status =
        get_gl_custom_shader_batch_status(state, material, attributes, triangles.vertex_count);
    if status != GlCustomShaderBatchStatus::Ready {
        report_gl_custom_shader_batch(state, &material.shader_key, status);
        return;
    }
    let draw_index_count = get_render_triangles_draw_index_count(triangles);
    if draw_index_count == Some(0) || alpha <= 0.0 {
        return;
    }
    let flush = state.gl_runtime.borrow().flush_pending_draws;
    if let Some(flush) = flush {
        flush(state);
    }
    let streams = attributes.unwrap_or(&[]);
    let Some(program) = ensure_gl_custom_batch_program(state, material, streams) else {
        report_gl_custom_shader_batch(
            state,
            &material.shader_key,
            GlCustomShaderBatchStatus::CompileFailed,
        );
        return;
    };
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

    // Named textures resolve before the program binds, so a texture still loading skips the draw.
    let mut named = Vec::new();
    for (_, named_texture) in material.textures.iter().flatten() {
        let named_texture = named_texture.read().unwrap();
        if !has_texture_source(&*named_texture) {
            return;
        }
        let Some(handle) = resolve_gl_texture(
            state,
            &*named_texture,
            Some(true),
            Some(SCENE2D_WORKING_COLOR_SPACE),
        ) else {
            return;
        };
        named.push(GlTextureRealization {
            straight_alpha: current_gl_straight_alpha(state),
            texture: handle,
        });
    }
    let resources = ensure_gl_triangles_resources(state);
    let gl = std::rc::Rc::clone(&state.gl);
    let location = |name: &str| {
        // SAFETY: the location query reads this context's linked program on its GL thread.
        return unsafe { gl.get_uniform_location(program.program, name) };
    };
    // SAFETY: the program belongs to this context and binding occurs on the GL thread.
    unsafe { gl.use_program(Some(program.program)) };
    state.context_state.runtime_state.borrow_mut().binding = Some(GlBoundShader {
        locations: None,
        program: program.program,
    });
    for (i, realization) in named.iter().enumerate() {
        let unit = FIRST_NAMED_TEXTURE_UNIT + i as u32;
        // SAFETY: texture-unit selection occurs on the GL thread.
        unsafe { gl.active_texture(glow::TEXTURE0 + unit) };
        bind_gl_texture_realization(state, Some(*realization));
        let name = &program.texture_names[i];
        // SAFETY: uniform locations belong to the bound program on this GL thread.
        unsafe {
            gl.uniform_1_i32(location(&format!("u_{name}")).as_ref(), unit as i32);
            gl.uniform_1_i32(
                location(&format!("u_flightStraight_{name}")).as_ref(),
                i32::from(realization.straight_alpha),
            );
        }
    }
    // SAFETY: texture-unit selection and uniforms occur on the GL thread for the bound program.
    unsafe {
        gl.active_texture(glow::TEXTURE0);
        gl.uniform_matrix_3_f32_slice(location("u_matrix").as_ref(), false, matrix);
        gl.uniform_1_f32(location("u_alpha").as_ref(), alpha);
        gl.uniform_1_f32(
            location("u_flightAlphaCutoff").as_ref(),
            material.alpha_cutoff,
        );
    }
    let textured = texture.is_some();
    let straight_alpha = texture.as_ref().is_some_and(|value| value.straight_alpha);
    if textured {
        bind_gl_texture_realization(state, texture);
    }
    // SAFETY: uniform locations belong to the bound program on this GL thread.
    unsafe {
        gl.uniform_1_i32(location("u_flightNodeTexture").as_ref(), 0);
        gl.uniform_1_i32(location("u_flightTextured").as_ref(), i32::from(textured));
        gl.uniform_1_i32(
            location("u_flightStraightTextureAlpha").as_ref(),
            i32::from(straight_alpha),
        );
        for (name, value) in material.uniforms.iter().flatten() {
            let Some(uniform) = location(&format!("u_{name}")) else {
                continue;
            };
            match value {
                UniformValue::Scalar(value) => gl.uniform_1_f32(Some(&uniform), *value),
                UniformValue::Array(values) if values.len() == 2 => {
                    gl.uniform_2_f32_slice(Some(&uniform), values)
                }
                UniformValue::Array(values) if values.len() == 3 => {
                    gl.uniform_3_f32_slice(Some(&uniform), values)
                }
                UniformValue::Array(values) if values.len() == 4 => {
                    gl.uniform_4_f32_slice(Some(&uniform), values)
                }
                UniformValue::Array(values) => gl.uniform_1_f32_slice(Some(&uniform), values),
            }
        }
        gl.uniform_1_i32(
            location("u_colorMatrixEnabled").as_ref(),
            i32::from(color_matrix.is_some()),
        );
        if let Some(values) = color_matrix {
            for row in 0..4 {
                let offset = row * 5;
                gl.uniform_4_f32(
                    location(&format!("u_colorRow{row}")).as_ref(),
                    values[offset],
                    values[offset + 1],
                    values[offset + 2],
                    values[offset + 3],
                );
            }
            gl.uniform_4_f32(
                location("u_colorBias").as_ref(),
                values[4],
                values[9],
                values[14],
                values[19],
            );
        }
    }

    let vertex_count = triangles.vertex_count;
    let cull_face = resolve_render_triangle_cull_face(
        triangles.culling,
        f64::from(matrix[0] * matrix[4] - matrix[3] * matrix[1]),
    );
    // SAFETY: the vertex array and buffers belong to this context; uploads and the draw occur on
    // the GL thread, and the slices outlive each upload call.
    unsafe {
        let previous_vao = gl.get_parameter_vertex_array(glow::VERTEX_ARRAY_BINDING);
        gl.bind_vertex_array(Some(resources.vertex_array));
        gl.bind_buffer(glow::ARRAY_BUFFER, Some(resources.position_buffer));
        gl.buffer_data_u8_slice(
            glow::ARRAY_BUFFER,
            get_gl_custom_batch_bytes(&triangles.positions[..vertex_count * 2]),
            glow::STREAM_DRAW,
        );
        gl.enable_vertex_attrib_array(0);
        gl.vertex_attrib_pointer_f32(0, 2, glow::FLOAT, false, 0, 0);
        gl.vertex_attrib_divisor(0, 0);
        gl.bind_buffer(glow::ARRAY_BUFFER, Some(resources.uv_buffer));
        gl.buffer_data_u8_slice(
            glow::ARRAY_BUFFER,
            get_gl_custom_batch_bytes(&triangles.uvs[..vertex_count * 3]),
            glow::STREAM_DRAW,
        );
        gl.enable_vertex_attrib_array(1);
        gl.vertex_attrib_pointer_f32(1, 3, glow::FLOAT, false, 0, 0);
        gl.vertex_attrib_divisor(1, 0);
        if let Some(colors) = triangles.colors {
            gl.bind_buffer(glow::ARRAY_BUFFER, Some(resources.color_buffer));
            gl.buffer_data_u8_slice(
                glow::ARRAY_BUFFER,
                get_gl_custom_batch_bytes(&colors[..vertex_count]),
                glow::STREAM_DRAW,
            );
            gl.enable_vertex_attrib_array(2);
            gl.vertex_attrib_pointer_i32(2, 1, glow::UNSIGNED_INT, 0, 0);
            gl.vertex_attrib_divisor(2, 0);
        } else {
            gl.disable_vertex_attrib_array(2);
            gl.vertex_attrib_4_u32(2, WHITE, 0, 0, 0);
        }
        for (i, (_, stream)) in streams.iter().enumerate() {
            let location = FIRST_ATTRIBUTE_LOCATION + i as u32;
            gl.bind_buffer(glow::ARRAY_BUFFER, Some(program.attribute_buffers[i]));
            gl.buffer_data_u8_slice(
                glow::ARRAY_BUFFER,
                get_gl_custom_batch_bytes(&stream.values[..vertex_count * stream.components]),
                glow::STREAM_DRAW,
            );
            gl.enable_vertex_attrib_array(location);
            gl.vertex_attrib_pointer_f32(
                location,
                stream.components as i32,
                glow::FLOAT,
                false,
                0,
                0,
            );
            gl.vertex_attrib_divisor(location, 0);
        }
        gl.bind_buffer(glow::ELEMENT_ARRAY_BUFFER, Some(resources.index_buffer));
        gl.buffer_data_u8_slice(
            glow::ELEMENT_ARRAY_BUFFER,
            get_gl_custom_batch_bytes(indices),
            glow::STREAM_DRAW,
        );
        if cull_face != RenderTriangleCullFace::None {
            gl.enable(glow::CULL_FACE);
            gl.front_face(glow::CCW);
            gl.cull_face(if cull_face == RenderTriangleCullFace::Front {
                glow::FRONT
            } else {
                glow::BACK
            });
        }
        gl.draw_elements(glow::TRIANGLES, indices.len() as i32, glow::UNSIGNED_INT, 0);
        if cull_face != RenderTriangleCullFace::None {
            gl.disable(glow::CULL_FACE);
        }
        for location in 0..FIRST_ATTRIBUTE_LOCATION + streams.len() as u32 {
            gl.disable_vertex_attrib_array(location);
        }
        gl.bind_vertex_array(previous_vao);
    }
}

fn ensure_gl_custom_batch_program(
    state: &GlRenderState,
    material: &CustomShaderMaterial,
    streams: &[(String, ShaderAttribute)],
) -> Option<GlCustomBatchProgram> {
    let layout: Vec<(String, usize)> = streams
        .iter()
        .map(|(name, stream)| (name.clone(), stream.components))
        .collect();
    let texture_names: Vec<String> = material
        .textures
        .iter()
        .flatten()
        .map(|(name, _)| name.clone())
        .collect();
    let key = format!(
        "{}|{}|{}",
        material.shader_key,
        layout
            .iter()
            .map(|(name, n)| format!("{name}:{n}"))
            .collect::<Vec<_>>()
            .join(","),
        texture_names.join(",")
    );
    if let Some(cached) = ensure_scene2d_gl_context_runtime(state)
        .custom_batch_programs
        .get(&key)
    {
        return cached.clone();
    }
    let source = state
        .gl_registries
        .custom_batch_shaders
        .as_ref()
        .and_then(|table| table.entries.get(&material.shader_key).cloned())?;
    let (vertex, fragment) =
        compose_gl_custom_batch_shader_source(&source, &layout, &texture_names);
    let gl = &state.gl;
    let entry = create_gl_program(gl, &vertex, &fragment, Some("CustomBatch"))
        .ok()
        .map(|program| {
            // SAFETY: buffer allocation occurs on this context's GL thread.
            let attribute_buffers = layout
                .iter()
                .map(|_| unsafe { gl.create_buffer() }.expect("GL buffer allocation"))
                .collect();
            return GlCustomBatchProgram {
                attribute_buffers,
                program,
                texture_names: texture_names.clone(),
            };
        });
    if let Some(owned) = entry.clone() {
        register_gl_context_teardown(
            &state.context_state,
            Box::new(move |gl| {
                // SAFETY: these resources are released on their owning context's GL thread.
                unsafe {
                    gl.delete_program(owned.program);
                    for buffer in owned.attribute_buffers {
                        gl.delete_buffer(buffer);
                    }
                }
            }),
        );
    }
    ensure_scene2d_gl_context_runtime(state)
        .custom_batch_programs
        .insert(key, entry.clone());
    return entry;
}

/// Why `material` would or would not draw on the QuadBatch or TriangleBatch `source` on this state
/// (TS `explainGlCustomShaderBatch`): `Ready`, or the first blocking reason. The batch's streams and
/// element count (quads or vertices) are read from the node; `CompileFailed` is known only after a
/// draw attempted the program.
// flight-lint: allow(conform-params) D5 the TS streams and element count are read from the batch node they belong to, which is what crosses the C surface
pub fn explain_gl_custom_shader_batch(
    state: &GlRenderState,
    material: &CustomShaderMaterial,
    source: &NodeRef,
) -> GlCustomShaderBatchExplanation {
    let node = source.read().unwrap();
    let any = node.as_any();
    let (attributes, element_count) = if let Some(batch) = any.downcast_ref::<TriangleBatch>() {
        (batch.data.attributes.clone(), batch.data.vertex_count)
    } else if let Some(batch) = any.downcast_ref::<QuadBatch>() {
        (batch.data.attributes.clone(), batch.data.instance_count)
    } else {
        (None, 0)
    };
    return GlCustomShaderBatchExplanation {
        status: get_gl_custom_shader_batch_status(
            state,
            material,
            attributes.as_deref(),
            element_count,
        ),
    };
}

fn get_gl_custom_batch_bytes<T: Copy>(values: &[T]) -> &[u8] {
    // SAFETY: u8 has alignment one, T is a plain scalar, and the view shares the input lifetime.
    return unsafe {
        std::slice::from_raw_parts(values.as_ptr().cast::<u8>(), std::mem::size_of_val(values))
    };
}

fn get_gl_custom_shader_batch_status(
    state: &GlRenderState,
    material: &CustomShaderMaterial,
    attributes: Option<&[(String, ShaderAttribute)]>,
    element_count: usize,
) -> GlCustomShaderBatchStatus {
    if material.shader_key.is_empty() {
        return GlCustomShaderBatchStatus::EmptyKey;
    }
    let registered = state
        .gl_registries
        .custom_batch_shaders
        .as_ref()
        .is_some_and(|table| table.entries.contains_key(&material.shader_key));
    if !registered {
        return GlCustomShaderBatchStatus::MissingSource;
    }
    let streams = attributes.unwrap_or(&[]);
    if streams.len() > MAX_ATTRIBUTE_STREAMS {
        return GlCustomShaderBatchStatus::TooManyAttributes;
    }
    for (name, stream) in streams {
        if !is_glsl_identifier(name)
            || !(1..=4).contains(&stream.components)
            || stream.values.len() < element_count * stream.components
        {
            return GlCustomShaderBatchStatus::InvalidAttribute;
        }
    }
    let textures: Vec<&String> = material
        .textures
        .iter()
        .flatten()
        .map(|(name, _)| name)
        .collect();
    if textures.len() > MAX_NAMED_TEXTURES {
        return GlCustomShaderBatchStatus::TooManyTextures;
    }
    if !textures.iter().all(|name| is_glsl_identifier(name)) {
        return GlCustomShaderBatchStatus::InvalidTexture;
    }
    return GlCustomShaderBatchStatus::Ready;
}

fn get_glsl_float_type(components: usize) -> String {
    return if components == 1 {
        "float".to_string()
    } else {
        format!("vec{components}")
    };
}

fn is_glsl_identifier(name: &str) -> bool {
    let mut chars = name.chars();
    return chars
        .next()
        .is_some_and(|first| first.is_ascii_alphabetic())
        && chars.all(|character| character.is_ascii_alphanumeric() || character == '_');
}

/// Registers the batch-pipeline GLSL hook source for `shader_key` on this state (TS
/// `registerGlCustomBatchShader`); QuadBatch and TriangleBatch nodes whose CustomShaderMaterial names
/// the key draw with it. A program compiles on first draw and is kept per key and layout, so register
/// edited source under a new key to recompile.
// flight-lint: allow(conform-params) D5 the TS source record crosses as its two strings, the shape the C surface carries
pub fn register_gl_custom_batch_shader(
    state: &mut GlRenderState,
    shader_key: &str,
    fragment: &str,
    vertex: Option<&str>,
) {
    let source = GlCustomBatchShaderSource {
        fragment: fragment.to_string(),
        vertex: vertex.map(str::to_string),
    };
    let current = state.gl_registries.custom_batch_shaders.take().map_or_else(
        || KindMap {
            entries: HashMap::new(),
            key_order: Vec::new(),
        },
        |table| (*table).clone(),
    );
    state.gl_registries.custom_batch_shaders = Some(Arc::new(with_kind_map_entry(
        &current,
        shader_key.to_string(),
        source,
    )));
}

// Passes a batch that drew nothing to the state's guard, if one is installed, with the TS status name.
fn report_gl_custom_shader_batch(
    state: &GlRenderState,
    shader_key: &str,
    status: GlCustomShaderBatchStatus,
) {
    let guard = state.gl_registries.custom_batch_shader_guard;
    let Some(guard) = guard else {
        return;
    };
    let name = match status {
        GlCustomShaderBatchStatus::CompileFailed => "compile-failed",
        GlCustomShaderBatchStatus::EmptyKey => "empty-key",
        GlCustomShaderBatchStatus::InvalidAttribute => "invalid-attribute",
        GlCustomShaderBatchStatus::InvalidTexture => "invalid-texture",
        GlCustomShaderBatchStatus::MissingSource => "missing-source",
        GlCustomShaderBatchStatus::Ready => "ready",
        GlCustomShaderBatchStatus::TooManyAttributes => "too-many-attributes",
        GlCustomShaderBatchStatus::TooManyTextures => "too-many-textures",
    };
    guard(state, shader_key, name);
}

// Positions, texture coordinates and colors take locations 0-2; WebGL 2 guarantees 16 vertex inputs.
const FIRST_ATTRIBUTE_LOCATION: u32 = 3;
// The node texture keeps unit 0; named textures take the units after it.
const FIRST_NAMED_TEXTURE_UNIT: u32 = 1;
const MAX_ATTRIBUTE_STREAMS: usize = 13;
const MAX_NAMED_TEXTURES: usize = 8;
const WHITE: u32 = 0xffff_ffff;
