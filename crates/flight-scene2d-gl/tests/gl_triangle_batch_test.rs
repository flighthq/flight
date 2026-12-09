//! flight-compiler: target-native

use std::sync::{Arc, RwLock};

use flight_entity::Ref;
use flight_materials::{CUSTOM_SHADER_MATERIAL_KIND, Material2D, create_custom_shader_material};
use flight_node::NodeRef;
use flight_render::{
    RenderProxy2D, RenderRegistryTable, enable_render_registries_guards,
    explain_render_registries_misses,
};
use flight_render_gl::GlRenderState;
use flight_scene2d_gl::contract::*;
use flight_trianglebatch::{
    TriangleBatch, create_triangle_batch, resize_triangle_batch, set_triangle_batch_index_range,
    set_triangle_batch_position_range,
};

use crate::gl_test_helper::{
    calls_with, count_calls, create_gl_state, make_color_scale_bias, make_scene2d_proxy,
};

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

fn submit(state: &mut GlRenderState, node: NodeRef) -> RenderProxy2D<GlRenderState> {
    let proxy = make_scene2d_proxy(state, node);
    draw_gl_triangle_batch(state, &proxy);
    return proxy;
}

mod draw_gl_triangle_batch {
    use super::*;

    #[test]
    fn draws_the_batch_in_one_32_bit_indexed_draw() {
        let mut state = create_gl_state();
        submit(&mut state, square());
        let draws = calls_with("draw_elements");
        assert_eq!(draws.len(), 1);
        assert_eq!(
            draws[0].integers[..3],
            [i64::from(glow::TRIANGLES), 6, i64::from(glow::UNSIGNED_INT)]
        );
    }

    #[test]
    fn draws_nothing_for_a_custom_shader_material_and_reports_the_miss() {
        let mut state = create_gl_state();
        enable_render_registries_guards(&mut state, None);
        let mut proxy = make_scene2d_proxy(&mut state, square());
        let material = create_custom_shader_material();
        proxy.material = Some(Arc::new(RwLock::new(material)) as Ref<dyn Material2D>);
        draw_gl_triangle_batch(&mut state, &proxy);
        assert!(calls_with("draw_elements").is_empty());
        let misses = explain_render_registries_misses(&state).misses;
        assert!(misses.iter().any(|miss| {
            return miss.kind == CUSTOM_SHADER_MATERIAL_KIND
                && miss.registry == RenderRegistryTable::MaterialRenderer;
        }));
    }

    #[test]
    fn draws_nothing_for_an_empty_batch_or_a_texture_without_a_source() {
        let mut state = create_gl_state();
        submit(&mut state, create_triangle_batch());
        let textured = square();
        textured.write().unwrap().data.texture = Some(std::sync::Arc::new(std::sync::RwLock::new(
            flight_texture::create_texture(None),
        )));
        submit(&mut state, textured);
        assert_eq!(count_calls("draw_elements"), 0);
    }

    #[test]
    fn folds_a_color_scale_bias_into_the_diagonal_color_matrix() {
        let mut state = create_gl_state();
        let node = square();
        let mut proxy = make_scene2d_proxy(&mut state, node);
        proxy.color_scale_bias = Some(make_color_scale_bias(
            0.5, 1.0, 1.0, 1.0, 0.0, 0.0, 0.0, 0.25,
        ));
        draw_gl_triangle_batch(&mut state, &proxy);
        let rows: Vec<Vec<f32>> = calls_with("uniform_4_f32")
            .into_iter()
            .map(|call| call.floats)
            .collect();
        assert_eq!(rows[0], vec![0.5, 0.0, 0.0, 0.0]);
        assert_eq!(rows[4], vec![0.0, 0.0, 0.0, 0.25]);
    }
}

mod gl_triangle_batch_renderer {
    use super::*;

    #[test]
    fn keeps_no_per_node_data() {
        let mut state = create_gl_state();
        let node: NodeRef = square();
        assert!((GL_TRIANGLE_BATCH_RENDERER.create_data)(&mut state, &node).is_none());
    }
}
