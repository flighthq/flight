//! flight-compiler: target-native

use std::sync::{Arc, RwLock};

use flight_entity::Ref;
use flight_materials::{Material2D, create_custom_shader_material};
use flight_node::NodeRef;
use flight_quadbatch::create_quad_batch;
use flight_render::{BatchFormat, get_or_create_render_proxy_2d};
use flight_scene2d_wgpu::contract::*;

use crate::support::*;

mod create_wgpu_custom_shader_quad_batch_data {
    use super::*;

    #[test]
    fn allocates_an_empty_buffer_set() {
        let mut state = create_wgpu_render_state_for_test(None);
        let node: NodeRef = create_quad_batch();
        let data = create_wgpu_custom_shader_quad_batch_data(&mut state, &node).unwrap();
        let guard = data.read().unwrap();
        let batch = guard
            .as_any()
            .downcast_ref::<WgpuCustomShaderQuadBatchRendererData>()
            .unwrap();
        assert!(batch.buffers.buffers.is_empty());
    }
}

mod destroy_wgpu_custom_shader_quad_batch_data {
    use super::*;

    #[test]
    fn empties_the_buffer_set() {
        let mut state = create_wgpu_render_state_for_test(None);
        let node: NodeRef = create_quad_batch();
        let data = create_wgpu_custom_shader_quad_batch_data(&mut state, &node).unwrap();
        destroy_wgpu_custom_shader_quad_batch_data(&mut state, data.clone());
        let guard = data.read().unwrap();
        let batch = guard
            .as_any()
            .downcast_ref::<WgpuCustomShaderQuadBatchRendererData>()
            .unwrap();
        assert!(batch.buffers.buffers.is_empty());
    }
}

mod draw_wgpu_custom_shader_quad_batch {
    use super::*;

    #[test]
    fn draws_nothing_for_a_custom_shaded_batch_without_an_atlas() {
        let mut state = create_wgpu_render_state_for_test(None);
        register_wgpu_custom_batch_shader(
            &mut state,
            "k",
            "fn flightCustomFragment(color : vec4f, v : FlightVertex) -> vec4f { return color; }",
            None,
        );
        open_test_screen_pass(&mut state);
        let node: NodeRef = create_quad_batch();
        let mut proxies = prepare_test_scene(&mut state, &node);
        let proxy = get_or_create_render_proxy_2d(&mut state, &mut proxies, &node);
        let mut material = create_custom_shader_material();
        material.shader_key = "k".to_string();
        proxy.material = Some(Arc::new(RwLock::new(material)) as Ref<dyn Material2D>);
        proxy.renderer_data = create_wgpu_custom_shader_quad_batch_data(&mut state, &node);
        draw_wgpu_custom_shader_quad_batch(&mut state, proxy);
        let data = proxy.renderer_data.clone().unwrap();
        let guard = data.read().unwrap();
        let batch = guard
            .as_any()
            .downcast_ref::<WgpuCustomShaderQuadBatchRendererData>()
            .unwrap();
        assert!(batch.buffers.buffers.is_empty());
    }
}

mod wgpu_custom_shader_quad_batch_renderer {
    use super::*;

    #[test]
    fn submits_in_the_quad_format_and_owns_per_node_buffers() {
        assert_eq!(
            WGPU_CUSTOM_SHADER_QUAD_BATCH_RENDERER.format,
            Some(BatchFormat::Quad)
        );
        assert!(
            WGPU_CUSTOM_SHADER_QUAD_BATCH_RENDERER
                .destroy_data
                .is_some()
        );
    }
}
