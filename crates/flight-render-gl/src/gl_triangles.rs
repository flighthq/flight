//! flight-compiler: target-native

//! The shared indexed-triangle draw: one `draw_elements` for a 2D triangle list, under
//! TriangleBatch and, later, stored shapes and skinned meshes.

// flight-lint: allow-file(contract-vocabulary) D17 the triangle draw takes glow native handles and thread-bound render-gl state

use flight_entity::throw_error;
use flight_render::contract::{
    compact_render_triangle_indices, get_render_triangles_draw_index_count,
    resolve_render_triangle_cull_face,
};
use flight_render::{RenderTriangleCullFace, RenderTrianglesLike};
use glow::HasContext;

use crate::{
    GlBoundShader, GlRenderState, GlTextureRealization, GlTrianglesResources,
    bind_gl_texture_realization, create_gl_program, register_gl_context_teardown,
};

/// Draws an indexed 2D triangle list in one call (TS `drawGlTriangles`). `matrix` is the
/// column-major local-to-clip mat3; `texture` is a realization the caller resolved (sampling comes
/// from the texture's own sampler), or `None` to draw vertex colors alone. Packed 0xRRGGBBAA
/// vertex colors are unpacked in the shader from a uint attribute, so byte order never depends on
/// the platform; a list without colors draws white. `alpha` multiplies the result, and
/// `color_matrix`, when given, is the node's 4x5 row-major color matrix (bias in 0..1), applied in
/// straight alpha before the result is premultiplied for the caller's ONE / ONE_MINUS_SRC_ALPHA
/// blend.
///
/// Triangles rasterize in index order with no depth test, so overlapping translucent triangles
/// composite in draw order. Culling maps the list's local winding through the sign of the matrix
/// determinant. Index data naming a vertex past `vertex_count` is compacted so only whole,
/// in-range triangles draw. Batched draws pending on the state are flushed first.
// flight-lint: allow(f64) alpha is the render proxy's JS Number opacity; it narrows at its uniform write
pub fn draw_gl_triangles(
    state: &mut GlRenderState,
    triangles: &RenderTrianglesLike<'_>,
    texture: Option<GlTextureRealization>,
    matrix: &[f32; 9],
    alpha: f64,
    color_matrix: Option<&[f32; 20]>,
) {
    let draw_index_count = get_render_triangles_draw_index_count(triangles);
    if draw_index_count == Some(0) || alpha <= 0.0 {
        return;
    }
    let flush = state.gl_runtime.borrow().flush_pending_draws;
    if let Some(flush) = flush {
        flush(state);
    }
    let resources = ensure_gl_triangles_resources(state);
    let mut compacted = std::mem::take(
        &mut state
            .context_state
            .runtime_state
            .borrow_mut()
            .triangles_resources
            .as_mut()
            .expect("ensure_gl_triangles_resources installs the triangle resources")
            .compacted_indices,
    );
    let indices: &[u32] = match draw_index_count {
        Some(count) => &triangles.indices[..count],
        None => {
            compact_render_triangle_indices(&mut compacted, triangles);
            &compacted
        }
    };
    if !indices.is_empty() {
        submit_gl_triangles(
            state,
            &resources,
            triangles,
            indices,
            texture,
            matrix,
            alpha,
            color_matrix,
        );
    }
    if let Some(slot) = state
        .context_state
        .runtime_state
        .borrow_mut()
        .triangles_resources
        .as_mut()
    {
        slot.compacted_indices = compacted;
    }
}

/// The triangle program, vertex array and buffers for the state's context (TS
/// `ensureGlTrianglesResources`), compiled on first use and released when the context is torn
/// down. Returns a copy of the handles; the scratch index stream stays in the context.
pub fn ensure_gl_triangles_resources(state: &GlRenderState) -> GlTrianglesResources {
    if let Some(resources) = &state
        .context_state
        .runtime_state
        .borrow()
        .triangles_resources
    {
        return GlTrianglesResources {
            compacted_indices: Vec::new(),
            ..resources.clone()
        };
    }
    let gl = &state.gl;
    let program = create_gl_program(gl, TRIANGLES_VS, TRIANGLES_FS, Some("Triangles"))
        .unwrap_or_else(|error| throw_error(&error));
    let create_buffer = || {
        // SAFETY: buffer allocation occurs on this context's GL thread.
        return unsafe { gl.create_buffer() }
            .unwrap_or_else(|error| throw_error(&format!("ensureGlTrianglesResources: {error}")));
    };
    // SAFETY: allocation and location queries occur on the GL thread for this context's program.
    let resources = unsafe {
        GlTrianglesResources {
            color_buffer: create_buffer(),
            compacted_indices: Vec::new(),
            index_buffer: create_buffer(),
            loc_alpha: gl.get_uniform_location(program, "u_alpha"),
            loc_color_bias: gl.get_uniform_location(program, "u_colorBias"),
            loc_color_matrix_enabled: gl.get_uniform_location(program, "u_colorMatrixEnabled"),
            loc_color_rows: [
                gl.get_uniform_location(program, "u_colorRow0"),
                gl.get_uniform_location(program, "u_colorRow1"),
                gl.get_uniform_location(program, "u_colorRow2"),
                gl.get_uniform_location(program, "u_colorRow3"),
            ],
            loc_matrix: gl.get_uniform_location(program, "u_matrix"),
            loc_straight_texture_alpha: gl.get_uniform_location(program, "u_straightTextureAlpha"),
            loc_texture: gl.get_uniform_location(program, "u_texture"),
            loc_textured: gl.get_uniform_location(program, "u_textured"),
            position_buffer: create_buffer(),
            program,
            uv_buffer: create_buffer(),
            vertex_array: gl.create_vertex_array().unwrap_or_else(|error| {
                throw_error(&format!("ensureGlTrianglesResources: {error}"))
            }),
        }
    };
    let owned = resources.clone();
    register_gl_context_teardown(
        &state.context_state,
        Box::new(move |gl| {
            // SAFETY: these resources are released on their owning context's GL thread.
            unsafe {
                gl.delete_vertex_array(owned.vertex_array);
                gl.delete_buffer(owned.position_buffer);
                gl.delete_buffer(owned.uv_buffer);
                gl.delete_buffer(owned.color_buffer);
                gl.delete_buffer(owned.index_buffer);
                gl.delete_program(owned.program);
            }
        }),
    );
    state
        .context_state
        .runtime_state
        .borrow_mut()
        .triangles_resources = Some(resources.clone());
    return resources;
}

fn get_gl_triangles_bytes<T: Copy>(values: &[T]) -> &[u8] {
    // SAFETY: u8 has alignment one, T is a plain scalar, and the view shares the input lifetime.
    return unsafe {
        std::slice::from_raw_parts(values.as_ptr().cast::<u8>(), std::mem::size_of_val(values))
    };
}

// flight-lint: allow(f64) alpha is the render proxy's JS Number opacity; it narrows at its uniform write
fn submit_gl_triangles(
    state: &mut GlRenderState,
    resources: &GlTrianglesResources,
    triangles: &RenderTrianglesLike<'_>,
    indices: &[u32],
    texture: Option<GlTextureRealization>,
    matrix: &[f32; 9],
    alpha: f64,
    color_matrix: Option<&[f32; 20]>,
) {
    let gl = std::rc::Rc::clone(&state.gl);
    // SAFETY: the program belongs to this context and binding occurs on the GL thread.
    unsafe { gl.use_program(Some(resources.program)) };
    state.context_state.runtime_state.borrow_mut().binding = Some(GlBoundShader {
        locations: None,
        program: resources.program,
    });
    // SAFETY: uniform locations belong to the bound program on this GL thread.
    unsafe {
        gl.uniform_matrix_3_f32_slice(resources.loc_matrix.as_ref(), false, matrix);
        gl.uniform_1_f32(resources.loc_alpha.as_ref(), alpha as f32);
        gl.active_texture(glow::TEXTURE0);
    }
    let straight_alpha = texture.as_ref().is_some_and(|value| value.straight_alpha);
    let textured = texture.is_some();
    if textured {
        bind_gl_texture_realization(state, texture);
    }
    // SAFETY: uniform locations belong to the bound program on this GL thread.
    unsafe {
        gl.uniform_1_i32(resources.loc_texture.as_ref(), 0);
        gl.uniform_1_i32(resources.loc_textured.as_ref(), i32::from(textured));
        gl.uniform_1_i32(
            resources.loc_straight_texture_alpha.as_ref(),
            i32::from(straight_alpha),
        );
        gl.uniform_1_i32(
            resources.loc_color_matrix_enabled.as_ref(),
            i32::from(color_matrix.is_some()),
        );
        if let Some(values) = color_matrix {
            for (row, location) in resources.loc_color_rows.iter().enumerate() {
                let offset = row * 5;
                gl.uniform_4_f32(
                    location.as_ref(),
                    values[offset],
                    values[offset + 1],
                    values[offset + 2],
                    values[offset + 3],
                );
            }
            gl.uniform_4_f32(
                resources.loc_color_bias.as_ref(),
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
            get_gl_triangles_bytes(&triangles.positions[..vertex_count * 2]),
            glow::STREAM_DRAW,
        );
        gl.enable_vertex_attrib_array(POSITION_LOCATION);
        gl.vertex_attrib_pointer_f32(POSITION_LOCATION, 2, glow::FLOAT, false, 0, 0);
        gl.vertex_attrib_divisor(POSITION_LOCATION, 0);
        gl.bind_buffer(glow::ARRAY_BUFFER, Some(resources.uv_buffer));
        gl.buffer_data_u8_slice(
            glow::ARRAY_BUFFER,
            get_gl_triangles_bytes(&triangles.uvs[..vertex_count * 3]),
            glow::STREAM_DRAW,
        );
        gl.enable_vertex_attrib_array(UV_LOCATION);
        gl.vertex_attrib_pointer_f32(UV_LOCATION, 3, glow::FLOAT, false, 0, 0);
        gl.vertex_attrib_divisor(UV_LOCATION, 0);
        if let Some(colors) = triangles.colors {
            gl.bind_buffer(glow::ARRAY_BUFFER, Some(resources.color_buffer));
            gl.buffer_data_u8_slice(
                glow::ARRAY_BUFFER,
                get_gl_triangles_bytes(&colors[..vertex_count]),
                glow::STREAM_DRAW,
            );
            gl.enable_vertex_attrib_array(COLOR_LOCATION);
            gl.vertex_attrib_pointer_i32(COLOR_LOCATION, 1, glow::UNSIGNED_INT, 0, 0);
            gl.vertex_attrib_divisor(COLOR_LOCATION, 0);
        } else {
            gl.disable_vertex_attrib_array(COLOR_LOCATION);
            gl.vertex_attrib_4_u32(COLOR_LOCATION, WHITE, 0, 0, 0);
        }
        gl.bind_buffer(glow::ELEMENT_ARRAY_BUFFER, Some(resources.index_buffer));
        gl.buffer_data_u8_slice(
            glow::ELEMENT_ARRAY_BUFFER,
            get_gl_triangles_bytes(indices),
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
        gl.disable_vertex_attrib_array(POSITION_LOCATION);
        gl.disable_vertex_attrib_array(UV_LOCATION);
        gl.disable_vertex_attrib_array(COLOR_LOCATION);
        gl.bind_vertex_array(previous_vao);
    }
}

const POSITION_LOCATION: u32 = 0;
const UV_LOCATION: u32 = 1;
const COLOR_LOCATION: u32 = 2;
const WHITE: u32 = 0xffff_ffff;

// The third texture coordinate is carried for the reserved perspective slot and not read yet.
const TRIANGLES_VS: &str = "#version 300 es
precision highp float;
layout(location = 0) in vec2 a_position;
layout(location = 1) in vec3 a_texCoord;
layout(location = 2) in uint a_color;
uniform mat3 u_matrix;
out vec2 v_texCoord;
out vec4 v_color;
void main() {
  vec3 clip = u_matrix * vec3(a_position, 1.0);
  gl_Position = vec4(clip.xy, 0.0, 1.0);
  v_texCoord = a_texCoord.xy;
  v_color = vec4(
    float((a_color >> 24u) & 255u),
    float((a_color >> 16u) & 255u),
    float((a_color >> 8u) & 255u),
    float(a_color & 255u)
  ) / 255.0;
}";

const TRIANGLES_FS: &str = "#version 300 es
precision highp float;
in vec2 v_texCoord;
in vec4 v_color;
uniform sampler2D u_texture;
uniform bool u_textured;
uniform bool u_straightTextureAlpha;
uniform float u_alpha;
uniform bool u_colorMatrixEnabled;
uniform vec4 u_colorRow0;
uniform vec4 u_colorRow1;
uniform vec4 u_colorRow2;
uniform vec4 u_colorRow3;
uniform vec4 u_colorBias;
out vec4 fragColor;
void main() {
  vec4 color = vec4(v_color.rgb * v_color.a, v_color.a);
  if (u_textured) {
    vec4 sampled = texture(u_texture, v_texCoord);
    if (u_straightTextureAlpha) sampled.rgb *= sampled.a;
    color *= sampled;
  }
  if (u_colorMatrixEnabled) {
    vec4 straight = color.a > 0.0 ? vec4(color.rgb / color.a, color.a) : vec4(0.0);
    straight = clamp(vec4(dot(u_colorRow0, straight), dot(u_colorRow1, straight), dot(u_colorRow2, straight),
      dot(u_colorRow3, straight)) + u_colorBias, vec4(0.0), vec4(1.0));
    color = vec4(straight.rgb * straight.a, straight.a);
  }
  color *= clamp(u_alpha, 0.0, 1.0);
  if (color.a <= 0.0) discard;
  fragColor = color;
}";
