//! flight-compiler: target-native

use std::sync::{Arc, Mutex, RwLock};

use flight_entity::Ref;
use flight_materials::{Material2D, create_custom_shader_material};
use flight_node::NodeRef;
use flight_render::{get_or_create_render_proxy_2d, register_node_renderer};
use flight_render_wgpu::contract::WgpuCommandRecord;
use flight_render_wgpu::*;
use flight_scene2d_wgpu::contract::*;
use flight_trianglebatch::{
    TRIANGLE_BATCH_KIND, TriangleBatch, create_triangle_batch, resize_triangle_batch,
    set_triangle_batch_index_range, set_triangle_batch_position_range,
};

use crate::support::*;

const FRAGMENT: &str =
    "fn flightCustomFragment(color : vec4f, v : FlightVertex) -> vec4f { return color; }";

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

// Draws `node` through the custom-shader renderer in one validated screen pass, with `shader_key` as
// its CustomShaderMaterial (none draws the stock path), and returns the indexed draw counts.
fn draw_counts(node: NodeRef, shader_key: Option<&str>, register: bool) -> Vec<u32> {
    let mut state = create_wgpu_render_state_for_test(None);
    register_node_renderer(
        &mut state,
        TRIANGLE_BATCH_KIND.to_string(),
        &WGPU_CUSTOM_SHADER_TRIANGLE_BATCH_RENDERER,
    );
    if register {
        register_wgpu_custom_batch_shader(&mut state, "k", FRAGMENT, None);
    }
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
    if let Some(key) = shader_key {
        let mut material = create_custom_shader_material();
        material.shader_key = key.to_string();
        proxy.material = Some(Arc::new(RwLock::new(material)) as Ref<dyn Material2D>);
    }
    draw_wgpu_custom_shader_triangle_batch(&mut state, proxy);
    submit_wgpu_frame(&mut state);
    let error = block_on(scope.pop());
    assert!(error.is_none(), "{error:?}");
    set_wgpu_native_device_command_observer(&native, None);
    return counts.lock().unwrap().clone();
}

mod create_wgpu_custom_shader_triangle_batch_data {
    use super::*;

    #[test]
    fn allocates_both_buffer_sets_empty() {
        let mut state = create_wgpu_render_state_for_test(None);
        let node: NodeRef = square();
        let data = create_wgpu_custom_shader_triangle_batch_data(&mut state, &node).unwrap();
        let guard = data.read().unwrap();
        let batch = guard
            .as_any()
            .downcast_ref::<WgpuCustomShaderTriangleBatchRendererData>()
            .unwrap();
        assert!(batch.stock.position_buffer.is_none() && batch.custom.buffers.is_empty());
    }
}

mod destroy_wgpu_custom_shader_triangle_batch_data {
    use super::*;

    #[test]
    fn empties_both_buffer_sets() {
        let mut state = create_wgpu_render_state_for_test(None);
        let node: NodeRef = square();
        let data = create_wgpu_custom_shader_triangle_batch_data(&mut state, &node).unwrap();
        destroy_wgpu_custom_shader_triangle_batch_data(&mut state, data.clone());
        let guard = data.read().unwrap();
        let batch = guard
            .as_any()
            .downcast_ref::<WgpuCustomShaderTriangleBatchRendererData>()
            .unwrap();
        assert!(batch.stock.index_buffer.is_none() && batch.custom.buffers.is_empty());
    }
}

mod draw_wgpu_custom_shader_triangle_batch {
    use super::*;

    #[test]
    fn draws_a_batch_without_a_custom_material_through_the_stock_path() {
        assert_eq!(draw_counts(square(), None, false), vec![6]);
    }

    #[test]
    fn draws_a_custom_shaded_batch_in_one_validated_draw_with_its_stream() {
        let batch = square();
        batch.write().unwrap().data.attributes = Some(vec![(
            "wave".to_string(),
            flight_materials::ShaderAttribute {
                components: 2,
                values: vec![0.0; 8],
            },
        )]);
        assert_eq!(draw_counts(batch, Some("k"), true), vec![6]);
    }

    #[test]
    fn draws_nothing_when_the_key_has_no_batch_source() {
        assert!(draw_counts(square(), Some("k"), false).is_empty());
    }
}

mod wgpu_custom_shader_triangle_batch_renderer {
    use super::*;

    #[test]
    fn owns_and_destroys_per_node_buffers() {
        assert!(
            WGPU_CUSTOM_SHADER_TRIANGLE_BATCH_RENDERER
                .destroy_data
                .is_some()
        );
    }
}
