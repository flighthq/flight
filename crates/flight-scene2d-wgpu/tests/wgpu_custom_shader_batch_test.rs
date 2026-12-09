//! flight-compiler: target-native

use flight_materials::{CustomShaderMaterial, ShaderAttribute, create_custom_shader_material};
use flight_node::NodeRef;
use flight_render_wgpu::WgpuCustomBatchShaderSource;
use flight_scene2d_wgpu::contract::*;
use flight_trianglebatch::{create_triangle_batch, resize_triangle_batch};

use crate::support::*;

const FRAGMENT: &str =
    "fn flightCustomFragment(color : vec4f, v : FlightVertex) -> vec4f { return color; }";

fn material(shader_key: &str) -> CustomShaderMaterial {
    let mut material = create_custom_shader_material();
    material.shader_key = shader_key.to_string();
    return material;
}

mod compose_wgpu_custom_batch_shader_source {
    use super::*;

    #[test]
    fn sets_the_clip_position_from_the_geometry_after_the_vertex_hook() {
        let source = WgpuCustomBatchShaderSource {
            fragment: FRAGMENT.to_string(),
            vertex: Some(
                "fn flightCustomVertex(v : FlightVertex) -> FlightVertex { return v; }".to_string(),
            ),
        };
        let code = compose_wgpu_custom_batch_shader_source(
            &source,
            &[("wave".to_string(), 2)],
            &["time".to_string()],
            &["mask".to_string()],
        );
        assert!(code.contains("@location(3) attribute_wave : vec2f,"));
        assert!(code.contains("fn flightSampleTexture_mask(uv : vec2f) -> vec4f {"));
        let hook = code.find("  v = flightCustomVertex(v);").unwrap();
        assert!(
            code.find("  v.position = vec4f(clip.xy, 0.0, 1.0);")
                .unwrap()
                > hook
        );
    }
}

mod create_wgpu_custom_shader_batch_buffers {
    use super::*;

    #[test]
    fn starts_empty() {
        let buffers = create_wgpu_custom_shader_batch_buffers();
        assert!(buffers.buffers.is_empty() && buffers.uniform_bind_group.is_none());
    }
}

mod dispose_wgpu_custom_shader_batch_buffers {
    use super::*;

    #[test]
    fn leaves_an_empty_set() {
        let mut state = create_wgpu_render_state_for_test(None);
        let mut buffers = create_wgpu_custom_shader_batch_buffers();
        dispose_wgpu_custom_shader_batch_buffers(&mut state, &mut buffers);
        assert!(buffers.buffers.is_empty());
    }
}

mod draw_wgpu_custom_shader_triangles {
    use super::*;

    #[test]
    fn draws_nothing_without_an_open_pass() {
        let mut state = create_wgpu_render_state_for_test(None);
        register_wgpu_custom_batch_shader(&mut state, "k", FRAGMENT, None);
        let mut buffers = create_wgpu_custom_shader_batch_buffers();
        let triangles = flight_render::RenderTrianglesLike {
            colors: None,
            culling: flight_render::RenderTriangleCulling::None,
            index_count: 3,
            indices: &[0, 1, 2],
            positions: &[0.0; 6],
            uvs: &[0.0; 9],
            vertex_count: 3,
        };
        let identity = [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0];
        draw_wgpu_custom_shader_triangles(
            &mut state,
            &triangles,
            None,
            &material("k"),
            &mut buffers,
            None,
            false,
            &identity,
            1.0,
            None,
            None,
        );
        assert!(buffers.buffers.is_empty());
    }
}

mod explain_wgpu_custom_shader_batch {
    use super::*;

    #[test]
    fn names_the_first_blocking_reason_for_the_batch_node() {
        let mut state = create_wgpu_render_state_for_test(None);
        let batch = create_triangle_batch();
        resize_triangle_batch(&mut batch.write().unwrap(), 3, 3);
        let node: NodeRef = batch.clone();
        let explain = |state: &flight_render_wgpu::WgpuRenderState,
                       material: &CustomShaderMaterial| {
            return explain_wgpu_custom_shader_batch(state, material, &node).status;
        };
        assert_eq!(
            explain(&state, &material("")),
            WgpuCustomShaderBatchStatus::EmptyKey
        );
        assert_eq!(
            explain(&state, &material("k")),
            WgpuCustomShaderBatchStatus::MissingSource
        );
        register_wgpu_custom_batch_shader(&mut state, "k", FRAGMENT, None);
        assert_eq!(
            explain(&state, &material("k")),
            WgpuCustomShaderBatchStatus::Ready
        );
        batch.write().unwrap().data.attributes = Some(
            (0..6)
                .map(|i| {
                    (
                        format!("s{i}"),
                        ShaderAttribute {
                            components: 1,
                            values: vec![0.0; 3],
                        },
                    )
                })
                .collect(),
        );
        assert_eq!(
            explain(&state, &material("k")),
            WgpuCustomShaderBatchStatus::TooManyAttributes
        );
    }
}

mod register_wgpu_custom_batch_shader {
    use super::*;

    #[test]
    fn creates_the_batch_source_table_on_first_registration_only() {
        let mut state = create_wgpu_render_state_for_test(None);
        let registries = |state: &flight_render_wgpu::WgpuRenderState| {
            return flight_render_wgpu::get_wgpu_render_state_runtime(state)
                .registries
                .custom_batch_shaders
                .clone();
        };
        assert!(registries(&state).is_none());
        register_wgpu_custom_batch_shader(&mut state, "a", FRAGMENT, None);
        assert_eq!(registries(&state).unwrap().entries["a"].fragment, FRAGMENT);
    }
}
