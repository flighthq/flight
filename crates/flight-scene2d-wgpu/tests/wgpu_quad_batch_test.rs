//! flight-compiler: target-native

use flight_node::NodeRef;
use flight_render::{BatchFormat, get_or_create_render_proxy_2d};
use flight_render_wgpu::*;
use flight_scene2d_wgpu::contract::*;
use flight_textureatlas::TextureAtlasRotation;

use crate::support::*;
use flight_quadbatch::QUAD_BATCH_KIND;

fn rotated_batch(rotation: TextureAtlasRotation) -> NodeRef {
    let batch = flight_quadbatch::create_quad_batch();
    {
        let mut batch = batch.write().unwrap();
        batch.data.atlas = Some(create_test_atlas(
            64,
            64,
            &[(0.0, 0.0, 20.0, 40.0, rotation)],
        ));
        flight_quadbatch::reserve_quad_batch(&mut batch, 1);
        batch.data.instance_count = 1;
        batch.data.ids[0] = 0;
    }
    return batch;
}

fn close(a: f32, b: f32) -> bool {
    return (a - b).abs() < 1e-5;
}

mod wgpu_quad_batch_renderer {
    use super::*;

    #[test]
    fn registers_the_quad_batch_renderer_under_quad_batch_kind() {
        let mut state = create_wgpu_render_state_for_test(None);
        flight_render::register_node_renderer(
            &mut state,
            flight_quadbatch::QUAD_BATCH_KIND.to_string(),
            &flight_scene2d_wgpu::WGPU_QUAD_BATCH_RENDERER,
        );
        let registered = get_registered_node_renderer(&state, QUAD_BATCH_KIND).unwrap();
        assert!(std::ptr::eq(registered, &WGPU_QUAD_BATCH_RENDERER));
    }

    #[test]
    fn has_create_data_and_submit_functions() {
        assert_eq!(WGPU_QUAD_BATCH_RENDERER.format, Some(BatchFormat::Quad));
        assert!(WGPU_QUAD_BATCH_RENDERER.destroy_data.is_none());
    }

    #[test]
    fn submit_does_not_panic_when_atlas_is_none() {
        let mut state = create_test_state_in_pass();
        let batch: NodeRef = flight_quadbatch::create_quad_batch();
        let mut proxies = prepare_test_scene(&mut state, &batch);
        let proxy = get_or_create_render_proxy_2d(&mut state, &mut proxies, &batch);
        (WGPU_QUAD_BATCH_RENDERER.submit)(&mut state, proxy);
        flush_wgpu_quad_batch_writer(&mut state);
        assert_eq!(
            get_wgpu_render_state_runtime(&state).quad_batch_writer_count,
            0
        );
        submit_wgpu_frame(&mut state);
    }

    #[test]
    fn submit_draws_nothing_for_a_custom_shader_material_with_no_standard_stand_in() {
        let mut state = create_test_state_in_pass();
        register_wgpu_image_texture_resolver(&mut state);
        register_wgpu_standard_material(&mut state);
        flight_render::enable_render_registries_guards(&mut state, None);
        let batch = rotated_batch(TextureAtlasRotation::None);
        let mut proxies = prepare_test_scene(&mut state, &batch);
        let proxy = get_or_create_render_proxy_2d(&mut state, &mut proxies, &batch);
        let material = flight_materials::create_custom_shader_material();
        proxy.material = Some(std::sync::Arc::new(std::sync::RwLock::new(material))
            as flight_entity::Ref<dyn flight_materials::Material2D>);

        (WGPU_QUAD_BATCH_RENDERER.submit)(&mut state, proxy);

        assert_eq!(
            get_wgpu_render_state_runtime(&state).quad_batch_writer_count,
            0
        );
        let misses = flight_render::explain_render_registries_misses(&state).misses;
        assert!(misses.iter().any(|miss| {
            return miss.kind == flight_materials::CUSTOM_SHADER_MATERIAL_KIND
                && miss.registry == flight_render::RenderRegistryTable::MaterialRenderer;
        }));
        submit_wgpu_frame(&mut state);
    }

    #[test]
    fn submit_packs_a_rotated_region_with_upright_geometry_and_affine_uv_axes() {
        let mut state = create_test_state_in_pass();
        register_wgpu_image_texture_resolver(&mut state);
        register_wgpu_standard_material(&mut state);
        let batch = rotated_batch(TextureAtlasRotation::Clockwise90);
        let mut proxies = prepare_test_scene(&mut state, &batch);
        let proxy = get_or_create_render_proxy_2d(&mut state, &mut proxies, &batch);

        (WGPU_QUAD_BATCH_RENDERER.submit)(&mut state, proxy);

        let data = &get_wgpu_render_state_runtime(&state).quad_batch_writer_instance_data;
        assert!(close(data[0], 40.0));
        assert!(close(data[3], 20.0));
        assert!(close(data[6], 20.0 / 64.0));
        assert!(close(data[7], 0.0));
        assert!(close(data[8], 0.0));
        assert!(close(data[9], 40.0 / 64.0));
        assert!(close(data[10], -20.0 / 64.0));
        assert!(close(data[11], 0.0));
        submit_wgpu_frame(&mut state);
    }

    #[test]
    fn submit_packs_counterclockwise_regions_with_the_opposite_affine_uv_axes() {
        let mut state = create_test_state_in_pass();
        register_wgpu_image_texture_resolver(&mut state);
        register_wgpu_standard_material(&mut state);
        let batch = rotated_batch(TextureAtlasRotation::Counterclockwise90);
        let mut proxies = prepare_test_scene(&mut state, &batch);
        let proxy = get_or_create_render_proxy_2d(&mut state, &mut proxies, &batch);

        (WGPU_QUAD_BATCH_RENDERER.submit)(&mut state, proxy);

        let data = &get_wgpu_render_state_runtime(&state).quad_batch_writer_instance_data;
        assert!(close(data[6], 0.0));
        assert!(close(data[7], 40.0 / 64.0));
        assert!(close(data[9], -40.0 / 64.0));
        assert!(close(data[10], 20.0 / 64.0));
        submit_wgpu_frame(&mut state);
    }

    #[test]
    fn submit_lets_a_per_quad_tint_override_the_node_tint() {
        let mut state = create_test_state_in_pass();
        register_wgpu_image_texture_resolver(&mut state);
        register_wgpu_standard_material(&mut state);
        register_wgpu_color_adjustment_material_feature(&mut state);
        let batch = rotated_batch(TextureAtlasRotation::None);
        {
            let mut guard = batch.write().unwrap();
            let batch = guard
                .as_any_mut()
                .downcast_mut::<flight_quadbatch::QuadBatch>()
                .unwrap();
            let tint: flight_entity::Ref<dyn flight_materials::MaterialData> =
                std::sync::Arc::new(std::sync::RwLock::new(create_test_tint(0x80ffffff)));
            batch.data.material_data = Some(vec![Some(tint)]);
        }
        let mut proxies = prepare_test_scene(&mut state, &batch);
        let proxy = get_or_create_render_proxy_2d(&mut state, &mut proxies, &batch);

        (WGPU_QUAD_BATCH_RENDERER.submit)(&mut state, proxy);

        let runtime = get_wgpu_render_state_runtime(&state);
        assert!(matches!(
            runtime.quad_batch_writer_uniform_color_scale_bias,
            Some(WgpuColorScaleBiasInput::TintMaterialData(_))
        ));
        submit_wgpu_frame(&mut state);
    }

    // Per-quad material data holds ColorScaleBias values through the shared MaterialData alias (TS
    // `QuadBatch.materialData: (MaterialData | null)[]`, read as `ColorScaleBias | TintMaterialData`).
    #[test]
    fn submit_takes_a_per_quad_color_scale_bias_entry_as_that_quads_color_adjustment() {
        let mut state = create_test_state_in_pass();
        register_wgpu_image_texture_resolver(&mut state);
        register_wgpu_standard_material(&mut state);
        register_wgpu_color_adjustment_material_feature(&mut state);
        let batch = rotated_batch(TextureAtlasRotation::None);
        {
            let mut guard = batch.write().unwrap();
            let batch = guard
                .as_any_mut()
                .downcast_mut::<flight_quadbatch::QuadBatch>()
                .unwrap();
            let entry: flight_entity::Ref<dyn flight_materials::MaterialData> =
                std::sync::Arc::new(std::sync::RwLock::new(create_test_color_scale_bias(
                    0.5, 0.25, 1.0, 1.0, 0.1, 0.0, 0.0, 0.0,
                )));
            batch.data.material_data = Some(vec![Some(entry)]);
        }
        let mut proxies = prepare_test_scene(&mut state, &batch);
        let proxy = get_or_create_render_proxy_2d(&mut state, &mut proxies, &batch);

        (WGPU_QUAD_BATCH_RENDERER.submit)(&mut state, proxy);

        let runtime = get_wgpu_render_state_runtime(&state);
        let Some(WgpuColorScaleBiasInput::ColorScaleBias(recorded)) =
            &runtime.quad_batch_writer_uniform_color_scale_bias
        else {
            panic!("expected the per-quad ColorScaleBias to be recorded");
        };
        assert_eq!(
            (recorded.red_scale, recorded.green_scale, recorded.red_bias),
            (0.5, 0.25, 0.1)
        );
        submit_wgpu_frame(&mut state);
    }
}
