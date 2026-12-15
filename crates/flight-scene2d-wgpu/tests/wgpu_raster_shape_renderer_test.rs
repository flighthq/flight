//! flight-compiler: target-native

use flight_node::NodeRef;
use flight_render::{
    BatchFormat, RenderRegistriesMiss, RenderRegistryTable, RenderState,
    enable_render_registries_guards, explain_render_registries_misses,
};
use flight_render_wgpu::*;
use flight_scene2d_wgpu::contract::*;

use crate::support::*;
use flight_shape::contract::SHAPE_KIND;

fn writer_count(state: &WgpuRenderState) -> u32 {
    return get_wgpu_render_state_runtime(state).quad_batch_writer_count;
}

mod draw_wgpu_raster_shape {
    use super::*;

    // Fractional bounds grow to whole raster pixels: device x 0.75..15.75 becomes 0..16 and y
    // 0.375..3.375 becomes 0..4, so the texture holds the rectangle's pixels without stretching.
    #[test]
    fn rasterizes_over_bounds_grown_to_whole_pixels_at_a_fractional_pixel_ratio() {
        let mut state = create_test_state_in_pass();
        let hosts = set_test_hosts(&mut state);
        state.render_state_mut().pixel_ratio = 1.5;
        register_wgpu_standard_material(&mut state);
        let (rasterizer, _calls) = create_test_counting_rasterizer();
        register_wgpu_shape_rasterizer(&mut state, Some(rasterizer));
        let shape = flight_shape::create_shape();
        flight_shape::append_shape_begin_fill(&shape, 0x00cc00ff, None);
        flight_shape::append_shape_rectangle(&shape, 0.5, 0.25, 10.0, 2.0);
        flight_shape::append_shape_end_fill(&shape);
        let bounds_state = shape.read().unwrap().data.bounds_state.clone();
        flight_shape::register_default_shape_bounds_commands(&bounds_state);
        let node: NodeRef = shape;
        let proxy = create_test_shape_proxy(&mut state, &node);

        draw_wgpu_raster_shape(&mut state, &proxy);

        assert_eq!(hosts.last_size(), (16.0, 4.0));
        submit_wgpu_frame(&mut state);
    }

    // A fixed raster scale rasterizes once at that scale; a later display ratio change does not
    // re-rasterize, because the transform stretches the fixed raster instead.
    #[test]
    fn rasterizes_once_at_a_fixed_raster_scale_and_ignores_display_ratio_changes() {
        let mut state = create_test_state_in_pass();
        let hosts = set_test_hosts(&mut state);
        register_wgpu_standard_material(&mut state);
        let (rasterizer, calls) = create_test_counting_rasterizer();
        register_wgpu_shape_rasterizer(&mut state, Some(rasterizer));
        let shape = create_test_solid_shape();
        shape.write().unwrap().data.raster_scale = 4.0;
        shape.write().unwrap().data.raster_scale_mode = flight_scene2d::RasterScaleMode::Fixed;
        let node: NodeRef = shape;
        let proxy = create_test_shape_proxy(&mut state, &node);

        draw_wgpu_raster_shape(&mut state, &proxy);
        state.render_state_mut().pixel_ratio = 2.0;
        draw_wgpu_raster_shape(&mut state, &proxy);

        assert_eq!(calls.lock().unwrap().len(), 1);
        assert_eq!(hosts.last_size(), (128.0, 96.0));
        submit_wgpu_frame(&mut state);
    }

    #[test]
    fn rasterizes_a_fill_the_mesh_path_could_have_tessellated_which_is_what_pinning_this_strategy_means()
     {
        let mut state = create_test_state_in_pass();
        set_test_hosts(&mut state);
        register_wgpu_standard_material(&mut state);
        let (rasterizer, calls) = create_test_counting_rasterizer();
        register_wgpu_shape_rasterizer(&mut state, Some(rasterizer));
        let node: NodeRef = create_test_solid_shape();
        let proxy = create_test_shape_proxy(&mut state, &node);

        draw_wgpu_raster_shape(&mut state, &proxy);

        assert_eq!(calls.lock().unwrap().len(), 1);
        assert!(
            get_wgpu_render_state_runtime(&state)
                .shape_mesh_pipelines
                .is_none()
        );
        assert_eq!(writer_count(&state), 1);
        submit_wgpu_frame(&mut state);
    }

    #[test]
    fn replays_the_whole_command_stream_not_the_subset_a_mesh_path_could_not_express() {
        let mut state = create_test_state_in_pass();
        set_test_hosts(&mut state);
        register_wgpu_standard_material(&mut state);
        let (rasterizer, calls) = create_test_counting_rasterizer();
        register_wgpu_shape_rasterizer(&mut state, Some(rasterizer));
        let shape = create_test_solid_shape();
        let node: NodeRef = shape.clone();
        let proxy = create_test_shape_proxy(&mut state, &node);

        draw_wgpu_raster_shape(&mut state, &proxy);

        let replayed = calls.lock().unwrap()[0].clone();
        assert_eq!(
            format!("{replayed:?}"),
            format!("{:?}", shape.read().unwrap().data.commands)
        );
        submit_wgpu_frame(&mut state);
    }

    #[test]
    fn reports_a_shape_rasterizer_miss_when_no_rasterizer_is_registered() {
        let mut state = create_test_state_in_pass();
        set_test_hosts(&mut state);
        enable_render_registries_guards(&mut state, None);
        let node: NodeRef = create_test_solid_shape();
        let proxy = create_test_shape_proxy(&mut state, &node);

        draw_wgpu_raster_shape(&mut state, &proxy);

        assert!(
            explain_render_registries_misses(&state)
                .misses
                .contains(&RenderRegistriesMiss {
                    kind: "Shape".to_string(),
                    registry: RenderRegistryTable::ShapeRasterizer,
                })
        );
        submit_wgpu_frame(&mut state);
    }

    #[test]
    fn preserves_expected_surface_absence_without_rasterizing_or_writing_a_batch() {
        let mut state = create_test_state_in_pass();
        register_wgpu_standard_material(&mut state);
        let (rasterizer, calls) = create_test_counting_rasterizer();
        register_wgpu_shape_rasterizer(&mut state, Some(rasterizer));
        let node: NodeRef = create_test_solid_shape();
        let proxy = create_test_shape_proxy(&mut state, &node);

        draw_wgpu_raster_shape(&mut state, &proxy);

        assert!(calls.lock().unwrap().is_empty());
        assert_eq!(writer_count(&state), 0);
        submit_wgpu_frame(&mut state);
    }

    #[test]
    fn does_nothing_without_a_render_pass_for_an_empty_command_list_or_with_absent_renderer_data() {
        let mut state = create_wgpu_render_state_for_test(None);
        set_test_hosts(&mut state);
        register_wgpu_standard_material(&mut state);
        let (rasterizer, calls) = create_test_counting_rasterizer();
        register_wgpu_shape_rasterizer(&mut state, Some(rasterizer));
        let node: NodeRef = create_test_solid_shape();
        let proxy = create_test_shape_proxy(&mut state, &node);

        draw_wgpu_raster_shape(&mut state, &proxy);
        open_test_screen_pass(&mut state);
        let empty: NodeRef = create_test_shape();
        let empty_proxy = create_test_shape_proxy(&mut state, &empty);
        draw_wgpu_raster_shape(&mut state, &empty_proxy);
        let mut no_data = create_test_shape_proxy(&mut state, &node);
        no_data.renderer_data = None;
        draw_wgpu_raster_shape(&mut state, &no_data);

        assert!(calls.lock().unwrap().is_empty());
        submit_wgpu_frame(&mut state);
    }
}

mod wgpu_raster_shape_renderer {
    use super::*;

    #[test]
    fn pins_the_raster_strategy_under_shape_kind_replacing_the_hybrid() {
        let mut state = create_wgpu_render_state_for_test(None);
        flight_render::register_node_renderer(
            &mut state,
            flight_shape::contract::SHAPE_KIND.to_string(),
            &flight_scene2d_wgpu::WGPU_SHAPE_RENDERER,
        );
        flight_render::register_node_renderer(
            &mut state,
            flight_shape::contract::SHAPE_KIND.to_string(),
            &flight_scene2d_wgpu::WGPU_RASTER_SHAPE_RENDERER,
        );
        let registered = get_registered_node_renderer(&state, SHAPE_KIND).unwrap();
        assert!(std::ptr::eq(registered, &WGPU_RASTER_SHAPE_RENDERER));
        assert!(!std::ptr::eq(registered, &WGPU_SHAPE_RENDERER));
        assert!(!std::ptr::eq(registered, &WGPU_MESH_SHAPE_RENDERER));
    }

    #[test]
    fn declares_batch_format_quad_and_the_shared_shape_data_lifecycle() {
        assert_eq!(WGPU_RASTER_SHAPE_RENDERER.format, Some(BatchFormat::Quad));
        assert!(WGPU_RASTER_SHAPE_RENDERER.destroy_data.is_some());
        assert!(std::ptr::fn_addr_eq(
            WGPU_RASTER_SHAPE_RENDERER.submit,
            draw_wgpu_raster_shape as fn(_, _)
        ));
    }
}
