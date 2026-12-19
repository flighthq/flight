#![cfg(feature = "wgpu-effects")]

use flight_glsl_to_wgsl::{
    explain_wgpu_custom_shader_gl_source, get_wgpu_custom_shader_gl_bindings,
};

// The GLSL ES 3.00 source the GL runner compiles, with two bitmap inputs around the primary one and
// every supported numeric uniform kind, including two declared together.
const GL_SOURCE: &str = "#version 300 es
precision highp float;
// The input and two named bitmaps.
in vec2 v_texCoord;
uniform sampler2D u_mask;
uniform sampler2D u_texture0;
uniform highp float u_gain;
uniform vec2 u_offset;
uniform vec4 u_tint;
uniform float u_taps[5];
uniform sampler2D u_detail;
uniform float u_a, u_b;
out vec4 o_color;
/* A helper between declarations. */
float mask_at(vec2 uv) { return texture(u_mask, uv).r; }
void main() {
  vec4 base = texture(u_texture0, v_texCoord);
  vec4 detail = texture(u_detail, v_texCoord);
  o_color = base * u_gain * u_tint + vec4(u_offset, u_taps[3], u_a + u_b) * mask_at(v_texCoord) + detail;
}";

fn uniform_layout(source: &str) -> Vec<(String, u32, u32, u32)> {
    let bindings = get_wgpu_custom_shader_gl_bindings(source).unwrap();
    return bindings
        .uniforms
        .iter()
        .map(|uniform| {
            (
                uniform.name.clone(),
                uniform.byte_offset,
                uniform.value_count,
                uniform.byte_stride,
            )
        })
        .collect();
}

mod explain_wgpu_custom_shader_gl_source {
    use super::*;

    #[test]
    fn accepts_the_gl_runner_s_source() {
        assert_eq!(explain_wgpu_custom_shader_gl_source(GL_SOURCE), None);
        let passthrough = "#version 300 es\nprecision highp float;\nin vec2 v_texCoord;\nuniform sampler2D u_texture0;\nout vec4 o_color;\nvoid main() { o_color = texture(u_texture0, v_texCoord); }";
        assert_eq!(explain_wgpu_custom_shader_gl_source(passthrough), None);
    }

    #[test]
    fn explains_a_source_it_cannot_serve() {
        for (source, phrase) in [
            ("#version 450\nvoid main() {}", "#version 300 es"),
            ("", "empty"),
            (
                "#version 300 es\nuniform mat3 m;\nout vec4 o;\nvoid main() { o = vec4(m[0], 1.0); }",
                "mat3",
            ),
            (
                "#version 300 es\nuniform int i;\nout vec4 o;\nvoid main() { o = vec4(float(i)); }",
                "int",
            ),
            (
                "#version 300 es\nuniform vec2 v[2];\nout vec4 o;\nvoid main() { o = vec4(v[0], v[1]); }",
                "only float uniforms may be arrays",
            ),
            (
                "#version 300 es\nout vec4 o;\nvoid main() { o = undefined_name; }",
                "undefined_name",
            ),
        ] {
            let explanation = explain_wgpu_custom_shader_gl_source(source).unwrap();
            assert!(explanation.contains(phrase), "{phrase}: {explanation}");
        }
    }
}

mod get_wgpu_custom_shader_gl_bindings {
    use super::*;

    #[test]
    fn reflects_bitmap_inputs_in_declaration_order_without_the_primary_input() {
        let bindings = get_wgpu_custom_shader_gl_bindings(GL_SOURCE).unwrap();
        assert_eq!(bindings.bitmap_inputs, ["u_mask", "u_detail"]);
    }

    #[test]
    fn reflects_each_uniform_at_its_std140_offset() {
        // std140: a float at 0, a vec2 at 8, a vec4 at 16, a float array on a 16-byte stride at 32,
        // then two floats after its 80 bytes; the block rounds up to 16.
        assert_eq!(
            uniform_layout(GL_SOURCE),
            [
                ("u_gain".to_string(), 0, 1, 4),
                ("u_offset".to_string(), 8, 2, 4),
                ("u_tint".to_string(), 16, 4, 4),
                ("u_taps".to_string(), 32, 5, 16),
                ("u_a".to_string(), 112, 1, 4),
                ("u_b".to_string(), 116, 1, 4),
            ]
        );
        let bindings = get_wgpu_custom_shader_gl_bindings(GL_SOURCE).unwrap();
        assert_eq!(bindings.uniform_byte_size, 128);
    }

    #[test]
    fn has_no_uniform_block_without_numeric_uniforms() {
        let source = "#version 300 es\nprecision mediump float;\nin vec2 v_texCoord;\nuniform sampler2D u_texture0;\nout vec4 o_color;\nvoid main() { o_color = texture(u_texture0, v_texCoord); }";
        let bindings = get_wgpu_custom_shader_gl_bindings(source).unwrap();
        assert_eq!(bindings.uniform_byte_size, 0);
        assert!(bindings.uniforms.is_empty() && bindings.bitmap_inputs.is_empty());
    }

    #[test]
    fn keeps_a_struct_and_a_constant_sized_array_in_place() {
        let source = "#version 300 es
precision highp float;
const int TAPS = 3;
struct Pair { float a; float b; };
uniform float u_weights[TAPS];
out vec4 o_color;
void main() { Pair p = Pair(u_weights[0], u_weights[2]); o_color = vec4(p.a, p.b, 0.0, 1.0); }";
        assert_eq!(
            uniform_layout(source),
            [("u_weights".to_string(), 0, 3, 16)]
        );
    }
}
