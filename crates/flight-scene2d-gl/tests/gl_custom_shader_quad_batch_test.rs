//! flight-compiler: target-native

use std::sync::{Arc, RwLock};

use flight_entity::Ref;
use flight_materials::{Material2D, create_custom_shader_material};
use flight_quadbatch::create_quad_batch;
use flight_render::BatchFormat;
use flight_scene2d_gl::contract::*;

use crate::gl_test_helper::{calls_with, create_gl_state, make_scene2d_proxy};

mod draw_gl_custom_shader_quad_batch {
    use super::*;

    #[test]
    fn draws_nothing_for_a_custom_shaded_batch_without_an_atlas() {
        let mut state = create_gl_state();
        register_gl_custom_batch_shader(
            &mut state,
            "k",
            "vec4 flightCustomFragment(vec4 c) { return c; }",
            None,
        );
        let mut proxy = make_scene2d_proxy(&mut state, create_quad_batch());
        let mut material = create_custom_shader_material();
        material.shader_key = "k".to_string();
        proxy.material = Some(Arc::new(RwLock::new(material)) as Ref<dyn Material2D>);
        draw_gl_custom_shader_quad_batch(&mut state, &proxy);
        assert!(calls_with("draw_elements").is_empty());
    }
}

mod gl_custom_shader_quad_batch_renderer {
    use super::*;

    #[test]
    fn submits_in_the_quad_format_through_draw_gl_custom_shader_quad_batch() {
        assert_eq!(
            GL_CUSTOM_SHADER_QUAD_BATCH_RENDERER.format,
            Some(BatchFormat::Quad)
        );
        assert!(std::ptr::fn_addr_eq(
            GL_CUSTOM_SHADER_QUAD_BATCH_RENDERER.submit,
            draw_gl_custom_shader_quad_batch as fn(_, _)
        ));
    }
}
