//! flight-compiler: target-native

use std::sync::{Arc, Mutex};

use flight_entity::Ref;
use flight_materials::{CUSTOM_SHADER_MATERIAL_KIND, Material2D, create_custom_shader_material};
use flight_node::NodeRef;
use flight_render::{
    RenderRegistryTable, enable_render_registries_guards, explain_render_registries_misses,
    get_or_create_render_proxy_2d, register_node_renderer,
};
use flight_render_wgpu::contract::WgpuCommandRecord;
use flight_render_wgpu::*;
use flight_scene2d_wgpu::contract::*;
use flight_trianglebatch::{
    TRIANGLE_BATCH_KIND, TriangleBatch, create_triangle_batch, resize_triangle_batch,
    set_triangle_batch_index_range, set_triangle_batch_position_range,
};

use crate::support::*;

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

// Draws `node` through the registered renderer in one validated screen pass and returns the
// indexed draw counts the device recorded.
fn draw_counts(node: NodeRef) -> Vec<u32> {
    let mut state = create_wgpu_render_state_for_test(None);
    register_node_renderer(
        &mut state,
        TRIANGLE_BATCH_KIND.to_string(),
        &WGPU_TRIANGLE_BATCH_RENDERER,
    );
    let native = get_wgpu_render_state_native_device(&state);
    let counts = Arc::new(Mutex::new(Vec::new()));
    let sink = counts.clone();
    set_wgpu_native_device_command_observer(
        &native,
        Some(Arc::new(move |record: &WgpuCommandRecord| {
            if let WgpuCommandRecord::DrawIndexed(draw) = record {
                sink.lock().unwrap().push(draw.index_count);
            }
        })),
    );
    let scope = native
        .device
        .push_error_scope(wgpu::ErrorFilter::Validation);
    open_test_screen_pass(&mut state);
    let mut proxies = prepare_test_scene(&mut state, &node);
    let proxy = get_or_create_render_proxy_2d(&mut state, &mut proxies, &node);
    draw_wgpu_triangle_batch(&mut state, proxy);
    submit_wgpu_frame(&mut state);
    let error = block_on(scope.pop());
    assert!(error.is_none(), "{error:?}");
    set_wgpu_native_device_command_observer(&native, None);
    return counts.lock().unwrap().clone();
}

mod create_wgpu_triangle_batch_data {
    use super::*;

    #[test]
    fn allocates_an_empty_buffer_set() {
        let mut state = create_wgpu_render_state_for_test(None);
        let node: NodeRef = square();
        let data = create_wgpu_triangle_batch_data(&mut state, &node).unwrap();
        let guard = data.read().unwrap();
        let batch_data = guard
            .as_any()
            .downcast_ref::<WgpuTriangleBatchRendererData>()
            .unwrap();
        assert!(batch_data.buffers.position_buffer.is_none());
    }
}

mod destroy_wgpu_triangle_batch_data {
    use super::*;

    #[test]
    fn empties_the_buffer_set() {
        let mut state = create_wgpu_render_state_for_test(None);
        let node: NodeRef = square();
        let data = create_wgpu_triangle_batch_data(&mut state, &node).unwrap();
        destroy_wgpu_triangle_batch_data(&mut state, data.clone());
        let guard = data.read().unwrap();
        let batch_data = guard
            .as_any()
            .downcast_ref::<WgpuTriangleBatchRendererData>()
            .unwrap();
        assert!(batch_data.buffers.index_buffer.is_none());
    }
}

mod draw_wgpu_triangle_batch {
    use super::*;

    #[test]
    fn draws_the_batch_in_one_validated_indexed_draw() {
        assert_eq!(draw_counts(square()), vec![6]);
    }

    #[test]
    fn draws_nothing_for_a_custom_shader_material_and_reports_the_miss() {
        let mut state = create_wgpu_render_state_for_test(None);
        enable_render_registries_guards(&mut state, None);
        open_test_screen_pass(&mut state);
        let node: NodeRef = square();
        let mut proxies = prepare_test_scene(&mut state, &node);
        let proxy = get_or_create_render_proxy_2d(&mut state, &mut proxies, &node);
        let material = create_custom_shader_material();
        proxy.material = Some(Arc::new(std::sync::RwLock::new(material)) as Ref<dyn Material2D>);
        proxy.renderer_data = create_wgpu_triangle_batch_data(&mut state, &node);
        draw_wgpu_triangle_batch(&mut state, proxy);
        let data = proxy.renderer_data.clone().unwrap();
        let guard = data.read().unwrap();
        let batch = guard
            .as_any()
            .downcast_ref::<WgpuTriangleBatchRendererData>()
            .unwrap();
        assert!(batch.buffers.position_buffer.is_none());
        let misses = explain_render_registries_misses(&state).misses;
        assert!(misses.iter().any(|miss| {
            return miss.kind == CUSTOM_SHADER_MATERIAL_KIND
                && miss.registry == RenderRegistryTable::MaterialRenderer;
        }));
    }

    #[test]
    fn draws_nothing_for_an_empty_batch_or_a_texture_without_a_source() {
        assert!(draw_counts(create_triangle_batch()).is_empty());
        let textured = square();
        textured.write().unwrap().data.texture = Some(Arc::new(std::sync::RwLock::new(
            flight_texture::create_texture(None),
        )));
        assert!(draw_counts(textured).is_empty());
    }
}

mod wgpu_triangle_batch_renderer {
    use super::*;

    #[test]
    fn owns_and_destroys_per_node_buffers() {
        assert!(WGPU_TRIANGLE_BATCH_RENDERER.destroy_data.is_some());
    }
}
