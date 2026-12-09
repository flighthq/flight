//! flight-compiler: target-native

use std::sync::{Arc, RwLock};

use flight_log::{
    add_log_sink, create_log_state, create_memory_log_sink, get_memory_log_sink_entries,
};
use flight_materials::create_custom_shader_material;
use flight_render::{RenderTriangleCulling, RenderTrianglesLike};
use flight_scene2d_wgpu::contract::*;

use crate::support::*;

mod are_wgpu_custom_shader_batch_guards_enabled {
    use super::*;

    #[test]
    fn reports_false_until_guards_are_installed_then_true() {
        let mut state = create_wgpu_render_state_for_test(None);
        assert!(!are_wgpu_custom_shader_batch_guards_enabled(&state));
        enable_wgpu_custom_shader_batch_guards(&mut state, None);
        assert!(are_wgpu_custom_shader_batch_guards_enabled(&state));
    }
}

mod enable_wgpu_custom_shader_batch_guards {
    use super::*;

    #[test]
    fn warns_once_per_key_and_reason_when_a_batch_draws_nothing() {
        let mut state = create_wgpu_render_state_for_test(None);
        let log_state = Arc::new(RwLock::new(create_log_state()));
        let sink = create_memory_log_sink(8);
        add_log_sink(&log_state, sink.sink.clone());
        enable_wgpu_custom_shader_batch_guards(&mut state, Some(log_state));
        let mut material = create_custom_shader_material();
        material.shader_key = "absent".to_string();
        let triangles = RenderTrianglesLike {
            colors: None,
            culling: RenderTriangleCulling::None,
            index_count: 3,
            indices: &[0, 1, 2],
            positions: &[0.0; 6],
            uvs: &[0.0; 9],
            vertex_count: 3,
        };
        let identity = [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0];
        let mut buffers = create_wgpu_custom_shader_batch_buffers();
        for _ in 0..2 {
            draw_wgpu_custom_shader_triangles(
                &mut state,
                &triangles,
                None,
                &material,
                &mut buffers,
                None,
                false,
                &identity,
                1.0,
                None,
                None,
            );
        }
        let mut entries = Vec::new();
        get_memory_log_sink_entries(&mut entries, &sink);
        assert_eq!(entries.len(), 1);
    }
}
