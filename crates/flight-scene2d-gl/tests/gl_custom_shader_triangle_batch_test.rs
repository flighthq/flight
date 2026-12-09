//! flight-compiler: target-native

use std::sync::{Arc, RwLock};

use flight_entity::Ref;
use flight_materials::{Material2D, create_custom_shader_material};
use flight_render_gl::GlRenderState;
use flight_scene2d_gl::contract::*;
use flight_trianglebatch::{
    TriangleBatch, create_triangle_batch, resize_triangle_batch, set_triangle_batch_index_range,
    set_triangle_batch_position_range,
};

use crate::gl_test_helper::{calls_with, create_gl_state, make_scene2d_proxy};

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

fn submit(state: &mut GlRenderState, shader_key: Option<&str>) {
    let mut proxy = make_scene2d_proxy(state, square());
    if let Some(key) = shader_key {
        let mut material = create_custom_shader_material();
        material.shader_key = key.to_string();
        proxy.material = Some(Arc::new(RwLock::new(material)) as Ref<dyn Material2D>);
    }
    draw_gl_custom_shader_triangle_batch(state, &proxy);
}

mod draw_gl_custom_shader_triangle_batch {
    use super::*;

    #[test]
    fn draws_a_batch_without_a_custom_material_as_the_stock_renderer() {
        let mut state = create_gl_state();
        submit(&mut state, None);
        assert_eq!(calls_with("draw_elements").len(), 1);
    }

    #[test]
    fn draws_a_custom_shaded_batch_only_when_its_key_has_source() {
        let mut state = create_gl_state();
        submit(&mut state, Some("absent"));
        assert!(calls_with("draw_elements").is_empty());
        register_gl_custom_batch_shader(
            &mut state,
            "k",
            "vec4 flightCustomFragment(vec4 c) { return c; }",
            None,
        );
        submit(&mut state, Some("k"));
        assert_eq!(calls_with("draw_elements").len(), 1);
    }
}

mod gl_custom_shader_triangle_batch_renderer {
    use super::*;

    #[test]
    fn submits_through_draw_gl_custom_shader_triangle_batch() {
        assert!(std::ptr::fn_addr_eq(
            GL_CUSTOM_SHADER_TRIANGLE_BATCH_RENDERER.submit,
            draw_gl_custom_shader_triangle_batch as fn(_, _)
        ));
    }
}
