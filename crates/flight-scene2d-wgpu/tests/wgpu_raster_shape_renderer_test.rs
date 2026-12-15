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

    // The newest quad's sampled texture extent: the axis-aligned UV width and height.
    fn last_quad_uv_extent(state: &WgpuRenderState) -> (f32, f32) {
        let runtime = get_wgpu_render_state_runtime(state);
        let base = (runtime.quad_batch_writer_count as usize - 1) * QUAD_BATCH_INSTANCE_FLOATS;
        let data = &runtime.quad_batch_writer_instance_data;
        return (data[base + 8], data[base + 11]);
    }

    fn screen_shape(
        state: &mut WgpuRenderState,
        scale_x: f64,
        scale_y: f64,
    ) -> flight_render::RenderProxy2D<WgpuRenderState> {
        let shape = create_test_solid_shape();
        shape.write().unwrap().data.raster_scale_mode = flight_scene2d::RasterScaleMode::Screen;
        let node: NodeRef = shape;
        let mut proxy = create_test_shape_proxy(state, &node);
        proxy.transform_2d.a = scale_x;
        proxy.transform_2d.d = scale_y;
        return proxy;
    }

    // Under Screen the 32 x 24 unit shape rasterizes at its on-screen scale on each axis: 3x by 0.5x
    // at a 1x display is 96 by 12 pixels, where the display ratio alone would give 32 by 24.
    #[test]
    fn rasterizes_at_the_on_screen_scale_on_each_axis_under_screen() {
        let mut state = create_test_state_in_pass();
        let hosts = set_test_hosts(&mut state);
        register_wgpu_standard_material(&mut state);
        let (rasterizer, _calls) = create_test_counting_rasterizer();
        register_wgpu_shape_rasterizer(&mut state, Some(rasterizer));
        let proxy = screen_shape(&mut state, 3.0, 0.5);

        draw_wgpu_raster_shape(&mut state, &proxy);

        assert_eq!(hosts.last_size(), (96.0, 12.0));
        assert_eq!(last_quad_uv_extent(&state), (1.0, 1.0));
        submit_wgpu_frame(&mut state);
    }

    // The backing only grows. Shrinking the x scale and growing the y scale reallocates to the larger of
    // each; shrinking both after that re-rasterizes into the existing backing and samples only the part
    // the smaller raster covers.
    #[test]
    fn grows_the_backing_per_axis_and_samples_a_smaller_raster_from_its_corner() {
        let mut state = create_test_state_in_pass();
        let hosts = set_test_hosts(&mut state);
        register_wgpu_standard_material(&mut state);
        let (rasterizer, calls) = create_test_counting_rasterizer();
        register_wgpu_shape_rasterizer(&mut state, Some(rasterizer));
        // One draw per frame, flushed as a scene render flushes, as a scale animation would draw it.
        let mut proxy = screen_shape(&mut state, 3.0, 0.5);
        draw_wgpu_raster_shape(&mut state, &proxy);
        flush_wgpu_quad_batch_writer(&mut state);
        submit_wgpu_frame(&mut state);

        open_test_screen_pass(&mut state);
        proxy.transform_2d.a = 1.0;
        proxy.transform_2d.d = 1.0;
        draw_wgpu_raster_shape(&mut state, &proxy);
        flush_wgpu_quad_batch_writer(&mut state);
        submit_wgpu_frame(&mut state);
        assert_eq!(hosts.last_size(), (96.0, 24.0));

        let created = hosts.created_count();
        open_test_screen_pass(&mut state);
        proxy.transform_2d.a = 0.5;
        proxy.transform_2d.d = 0.5;
        draw_wgpu_raster_shape(&mut state, &proxy);
        assert_eq!(hosts.created_count(), created);
        assert_eq!(calls.lock().unwrap().len(), 3);
        // 16 of 96 pixels wide and 12 of 24 high.
        assert_eq!(last_quad_uv_extent(&state), (16.0 / 96.0, 0.5));
        submit_wgpu_frame(&mut state);
    }

    // One shape drawn twice in one frame at increasing Screen scales grows its backing while the first
    // draw's quad, sampling the old texture, is still queued. The old texture must outlive that draw
    // until the frame submits; destroying it at the realloc fails submission.
    #[test]
    fn keeps_the_outgrown_backing_alive_for_a_draw_queued_earlier_in_the_frame() {
        let mut state = create_test_state_in_pass();
        let hosts = set_test_hosts(&mut state);
        register_wgpu_standard_material(&mut state);
        let (rasterizer, _calls) = create_test_counting_rasterizer();
        register_wgpu_shape_rasterizer(&mut state, Some(rasterizer));
        let mut proxy = screen_shape(&mut state, 1.0, 1.0);
        draw_wgpu_raster_shape(&mut state, &proxy);
        proxy.transform_2d.a = 2.0;
        proxy.transform_2d.d = 2.0;
        draw_wgpu_raster_shape(&mut state, &proxy);
        assert_eq!(hosts.last_size(), (64.0, 48.0));
        // The texture change flushed the first quad into the open pass: a recorded draw on the old texture.
        assert_eq!(writer_count(&state), 1);

        flush_wgpu_quad_batch_writer(&mut state);
        submit_wgpu_frame(&mut state);
        let device = get_wgpu_render_state_native_device(&state).device.clone();
        device.poll(wgpu::PollType::wait_indefinitely()).unwrap();
    }

    // A raster larger than the device's largest texture is capped to it on each axis.
    #[test]
    fn caps_the_raster_to_the_device_texture_limit() {
        let mut state = create_test_state_in_pass();
        let hosts = set_test_hosts(&mut state);
        register_wgpu_standard_material(&mut state);
        let (rasterizer, _calls) = create_test_counting_rasterizer();
        register_wgpu_shape_rasterizer(&mut state, Some(rasterizer));
        let limit = f64::from(
            get_wgpu_render_state_native_device(&state)
                .device
                .limits()
                .max_texture_dimension_2d,
        );
        let proxy = screen_shape(&mut state, 1000.0, 1000.0);

        draw_wgpu_raster_shape(&mut state, &proxy);

        let (width, height) = hosts.last_size();
        assert!(
            width <= limit && height <= limit,
            "{width} x {height} over {limit}"
        );
        assert!(
            width >= limit - 8.0 && height >= limit - 8.0,
            "{width} x {height}"
        );
        submit_wgpu_frame(&mut state);
    }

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
