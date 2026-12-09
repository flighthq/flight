//! flight-compiler: target-native

use flight_entity::Ref;
use flight_materials::{CustomShaderMaterial, ShaderAttribute, create_custom_shader_material};
use flight_node::NodeRef;
use flight_render::{RenderTriangleCulling, RenderTrianglesLike};
use flight_render_gl::GlCustomBatchShaderSource;
use flight_scene2d_gl::contract::*;
use flight_trianglebatch::{
    TriangleBatch, create_triangle_batch, resize_triangle_batch, set_triangle_batch_index_range,
    set_triangle_batch_position_range,
};

use crate::gl_test_helper::{calls_with, create_gl_state};

const FRAGMENT: &str = "vec4 flightCustomFragment(vec4 color) { return color; }";
const IDENTITY: [f32; 9] = [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0];

fn square() -> Ref<TriangleBatch> {
    let batch = create_triangle_batch();
    {
        let mut b = batch.write().unwrap();
        resize_triangle_batch(&mut b, 4, 6);
        set_triangle_batch_position_range(&mut b, 0, &[0.0, 0.0, 10.0, 0.0, 10.0, 10.0, 0.0, 10.0]);
        set_triangle_batch_index_range(&mut b, 0, &[0, 1, 2, 0, 2, 3]);
    }
    return batch;
}

fn material(shader_key: &str) -> CustomShaderMaterial {
    let mut material = create_custom_shader_material();
    material.shader_key = shader_key.to_string();
    return material;
}

fn draw(
    state: &mut flight_render_gl::GlRenderState,
    shader_key: &str,
    streams: Option<&[(String, ShaderAttribute)]>,
) {
    let batch = square();
    let batch = batch.read().unwrap();
    let data = &batch.data;
    let triangles = RenderTrianglesLike {
        colors: None,
        culling: RenderTriangleCulling::None,
        index_count: data.index_count,
        indices: &data.indices,
        positions: &data.positions,
        uvs: &data.uvs,
        vertex_count: data.vertex_count,
    };
    draw_gl_custom_shader_triangles(
        state,
        &triangles,
        streams,
        &material(shader_key),
        None,
        &IDENTITY,
        1.0,
        None,
    );
}

mod compose_gl_custom_batch_shader_source {
    use super::*;

    #[test]
    fn writes_gl_position_from_the_geometry_after_the_vertex_hook() {
        let source = GlCustomBatchShaderSource {
            fragment: FRAGMENT.to_string(),
            vertex: Some("void flightCustomVertex() { gl_Position = vec4(9.0); }".to_string()),
        };
        let (vertex, fragment) = compose_gl_custom_batch_shader_source(
            &source,
            &[("wave".to_string(), 2)],
            &["mask".to_string()],
        );
        assert!(vertex.contains("layout(location = 3) in vec2 a_wave;"));
        let hook = vertex.find("  flightCustomVertex();").unwrap();
        assert!(
            vertex
                .find("  gl_Position = vec4(clip.xy, 0.0, 1.0);")
                .unwrap()
                > hook
        );
        assert!(fragment.contains("vec4 flightSampleNodeTexture(vec2 uv)"));
        assert!(fragment.contains("vec4 flightSampleTexture_mask(vec2 uv)"));
    }
}

mod draw_gl_custom_shader_triangles {
    use super::*;

    #[test]
    fn draws_once_through_a_registered_key_and_nothing_without_one() {
        let mut state = create_gl_state();
        draw(&mut state, "absent", None);
        assert!(calls_with("draw_elements").is_empty());
        register_gl_custom_batch_shader(&mut state, "k", FRAGMENT, None);
        let streams = vec![(
            "wave".to_string(),
            ShaderAttribute {
                components: 1,
                values: vec![0.0; 4],
            },
        )];
        draw(&mut state, "k", Some(&streams));
        assert_eq!(calls_with("draw_elements").len(), 1);
    }
}

mod explain_gl_custom_shader_batch {
    use super::*;

    #[test]
    fn names_the_first_blocking_reason_for_the_batch_node() {
        let mut state = create_gl_state();
        let node: NodeRef = square();
        let explain = |state: &flight_render_gl::GlRenderState, material: &CustomShaderMaterial| {
            return explain_gl_custom_shader_batch(state, material, &node).status;
        };
        assert_eq!(
            explain(&state, &material("")),
            GlCustomShaderBatchStatus::EmptyKey
        );
        assert_eq!(
            explain(&state, &material("k")),
            GlCustomShaderBatchStatus::MissingSource
        );
        register_gl_custom_batch_shader(&mut state, "k", FRAGMENT, None);
        assert_eq!(
            explain(&state, &material("k")),
            GlCustomShaderBatchStatus::Ready
        );
        node.write()
            .unwrap()
            .as_any_mut()
            .downcast_mut::<TriangleBatch>()
            .unwrap()
            .data
            .attributes = Some(vec![(
            "wave".to_string(),
            ShaderAttribute {
                components: 1,
                values: vec![0.0],
            },
        )]);
        assert_eq!(
            explain(&state, &material("k")),
            GlCustomShaderBatchStatus::InvalidAttribute
        );
    }
}

mod register_gl_custom_batch_shader {
    use super::*;

    #[test]
    fn creates_the_batch_source_table_on_first_registration_only() {
        let mut state = create_gl_state();
        assert!(state.gl_registries.custom_batch_shaders.is_none());
        register_gl_custom_batch_shader(
            &mut state,
            "a",
            FRAGMENT,
            Some("void flightCustomVertex() {}"),
        );
        let table = state.gl_registries.custom_batch_shaders.clone().unwrap();
        assert_eq!(
            table.entries["a"].vertex.as_deref(),
            Some("void flightCustomVertex() {}")
        );
    }
}
