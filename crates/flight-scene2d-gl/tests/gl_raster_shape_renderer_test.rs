//! flight-compiler: target-native

use std::sync::{Arc, Mutex};

use flight_entity::Ref;
use flight_node::NodeRef;
use flight_render::{
    BatchFormat, RenderProxy2D, RenderRegistryTable, enable_render_registries_guards,
    explain_render_registries_misses,
};
use flight_render_gl::GlRenderState;
use flight_scene2d_gl::contract::*;
use flight_shape::contract::{
    Shape, ShapeCommandToken, append_shape_begin_fill, append_shape_end_fill,
    append_shape_rectangle, create_shape, register_default_shape_bounds_commands,
};

use crate::gl_test_helper::{
    count_calls, create_gl_state, create_gl_state_with_hosts, make_scene2d_proxy,
};

// A plain solid rectangle — precisely the shape the mesh strategy would tessellate.
fn solid_shape() -> Ref<Shape> {
    let shape = create_shape();
    append_shape_begin_fill(&shape, 0x00cc00ff, None);
    append_shape_rectangle(&shape, 8.0, 8.0, 32.0, 24.0);
    append_shape_end_fill(&shape);
    return shape;
}

fn make_shape_node(
    state: &mut GlRenderState,
    shape: Ref<Shape>,
    with_data: bool,
) -> RenderProxy2D<GlRenderState> {
    // The shape's own bounds registry measures its commands (TS stubs the bounds query instead).
    let bounds_state = shape.read().unwrap().data.bounds_state.clone();
    register_default_shape_bounds_commands(&bounds_state);
    let node: NodeRef = shape;
    let mut proxy = make_scene2d_proxy(state, node.clone());
    proxy.renderer_data = if with_data {
        create_gl_shape_data(state, &node)
    } else {
        None
    };
    return proxy;
}

fn counting_rasterizer(state: &mut GlRenderState) -> Arc<Mutex<usize>> {
    let calls = Arc::new(Mutex::new(0));
    let counter = calls.clone();
    register_gl_shape_rasterizer(
        state,
        Some(Arc::new(move |_, _, _| *counter.lock().unwrap() += 1)),
    );
    return calls;
}

mod draw_gl_raster_shape {
    use super::*;

    // The newest quad's sampled texture extent: the axis-aligned UV width and height.
    fn last_quad_uv_extent(state: &GlRenderState) -> (f32, f32) {
        let runtime = state.gl_runtime.borrow();
        let base = (runtime.quad_batch_writer_count - 1) * QUAD_BATCH_INSTANCE_FLOATS;
        let data = &runtime.quad_batch_writer_instance_data;
        return (data[base + 8], data[base + 11]);
    }

    fn screen_shape(
        state: &mut GlRenderState,
        scale_x: f64,
        scale_y: f64,
    ) -> RenderProxy2D<GlRenderState> {
        let shape = solid_shape();
        shape.write().unwrap().data.raster_scale_mode = flight_scene2d::RasterScaleMode::Screen;
        let mut proxy = make_shape_node(state, shape, true);
        proxy.transform_2d.a = scale_x;
        proxy.transform_2d.d = scale_y;
        return proxy;
    }

    // Under Screen the 32 x 24 unit shape rasterizes at its on-screen scale on each axis: 3x by 0.5x
    // at a 1x display is 96 by 12 pixels, where the display ratio alone would give 32 by 24.
    #[test]
    fn rasterizes_at_the_on_screen_scale_on_each_axis_under_screen() {
        let (mut state, hosts) = create_gl_state_with_hosts();
        register_gl_standard_material(&mut state);
        counting_rasterizer(&mut state);
        let proxy = screen_shape(&mut state, 3.0, 0.5);

        draw_gl_raster_shape(&mut state, &proxy);

        assert_eq!(
            hosts.created.lock().unwrap().last().copied(),
            Some((96.0, 12.0))
        );
        assert_eq!(last_quad_uv_extent(&state), (1.0, 1.0));
    }

    // The backing only grows. Shrinking the x scale and growing the y scale reallocates to the larger of
    // each; shrinking both after that re-rasterizes into the existing backing and samples only the part
    // the smaller raster covers.
    #[test]
    fn grows_the_backing_per_axis_and_samples_a_smaller_raster_from_its_corner() {
        let (mut state, hosts) = create_gl_state_with_hosts();
        register_gl_standard_material(&mut state);
        let calls = counting_rasterizer(&mut state);
        let mut proxy = screen_shape(&mut state, 3.0, 0.5);
        draw_gl_raster_shape(&mut state, &proxy);

        proxy.transform_2d.a = 1.0;
        proxy.transform_2d.d = 1.0;
        draw_gl_raster_shape(&mut state, &proxy);
        assert_eq!(
            hosts.created.lock().unwrap().last().copied(),
            Some((96.0, 24.0))
        );

        let created = hosts.created.lock().unwrap().len();
        proxy.transform_2d.a = 0.5;
        proxy.transform_2d.d = 0.5;
        draw_gl_raster_shape(&mut state, &proxy);
        assert_eq!(hosts.created.lock().unwrap().len(), created);
        assert_eq!(*calls.lock().unwrap(), 3);
        // 16 of 96 pixels wide and 12 of 24 high.
        assert_eq!(last_quad_uv_extent(&state), (16.0 / 96.0, 0.5));
    }

    // A raster larger than the device's largest texture is capped to it on each axis.
    #[test]
    fn caps_the_raster_to_the_device_texture_limit() {
        let (mut state, hosts) = create_gl_state_with_hosts();
        register_gl_standard_material(&mut state);
        counting_rasterizer(&mut state);
        let proxy = screen_shape(&mut state, 100.0, 100.0);
        {
            let data = proxy.renderer_data.clone().unwrap();
            let mut data = data.write().unwrap();
            get_gl_shape_data(&mut *data).unwrap().max_texture_size = 512.0;
        }

        draw_gl_raster_shape(&mut state, &proxy);

        let (width, height) = hosts.created.lock().unwrap().last().copied().unwrap();
        assert!(width <= 512.0 && height <= 512.0, "{width} x {height}");
        assert!(width >= 500.0 && height >= 500.0, "{width} x {height}");
    }

    // Fractional bounds grow to whole raster pixels: device x 0.75..15.75 becomes 0..16 and y
    // 0.375..3.375 becomes 0..4, so the texture holds the rectangle's pixels without stretching.
    #[test]
    fn rasterizes_over_bounds_grown_to_whole_pixels_at_a_fractional_pixel_ratio() {
        let (mut state, hosts) = create_gl_state_with_hosts();
        state.render.pixel_ratio = 1.5;
        register_gl_standard_material(&mut state);
        counting_rasterizer(&mut state);
        let shape = create_shape();
        append_shape_begin_fill(&shape, 0x00cc00ff, None);
        append_shape_rectangle(&shape, 0.5, 0.25, 10.0, 2.0);
        append_shape_end_fill(&shape);
        let proxy = make_shape_node(&mut state, shape, true);

        draw_gl_raster_shape(&mut state, &proxy);

        assert_eq!(
            hosts.created.lock().unwrap().last().copied(),
            Some((16.0, 4.0))
        );
    }

    // A fixed raster scale rasterizes once at that scale; a later display ratio change does not
    // re-rasterize, because the transform stretches the fixed raster instead.
    #[test]
    fn rasterizes_once_at_a_fixed_raster_scale_and_ignores_display_ratio_changes() {
        let (mut state, hosts) = create_gl_state_with_hosts();
        register_gl_standard_material(&mut state);
        let calls = counting_rasterizer(&mut state);
        let shape = solid_shape();
        shape.write().unwrap().data.raster_scale = 4.0;
        shape.write().unwrap().data.raster_scale_mode = flight_scene2d::RasterScaleMode::Fixed;
        let proxy = make_shape_node(&mut state, shape, true);

        draw_gl_raster_shape(&mut state, &proxy);
        state.render.pixel_ratio = 2.0;
        draw_gl_raster_shape(&mut state, &proxy);

        assert_eq!(*calls.lock().unwrap(), 1);
        assert_eq!(
            hosts.created.lock().unwrap().last().copied(),
            Some((128.0, 96.0))
        );
    }

    #[test]
    fn rasterizes_a_fill_the_mesh_path_could_have_tessellated_which_is_what_pinning_this_strategy_means()
     {
        let (mut state, _hosts) = create_gl_state_with_hosts();
        register_gl_standard_material(&mut state);
        let calls = counting_rasterizer(&mut state);
        let proxy = make_shape_node(&mut state, solid_shape(), true);

        draw_gl_raster_shape(&mut state, &proxy);

        assert_eq!(*calls.lock().unwrap(), 1);
        assert_eq!(count_calls("draw_elements"), 0);
    }

    #[test]
    fn replays_the_whole_command_stream_not_the_subset_a_mesh_path_could_not_express() {
        let (mut state, _hosts) = create_gl_state_with_hosts();
        register_gl_standard_material(&mut state);
        let shape = solid_shape();
        let replayed: Arc<Mutex<Vec<ShapeCommandToken>>> = Arc::new(Mutex::new(Vec::new()));
        let sink = replayed.clone();
        register_gl_shape_rasterizer(
            &mut state,
            Some(Arc::new(move |_, commands, _| {
                *sink.lock().unwrap() = commands.to_vec();
            })),
        );
        let expected = shape.read().unwrap().data.commands.clone();
        let proxy = make_shape_node(&mut state, shape, true);

        draw_gl_raster_shape(&mut state, &proxy);

        assert_eq!(
            format!("{:?}", *replayed.lock().unwrap()),
            format!("{expected:?}")
        );
        assert!(!expected.is_empty());
    }

    #[test]
    fn reports_a_shape_rasterizer_miss_when_no_rasterizer_is_registered() {
        let mut state = create_gl_state();
        enable_render_registries_guards(&mut state, None);
        let proxy = make_shape_node(&mut state, solid_shape(), true);
        draw_gl_raster_shape(&mut state, &proxy);
        assert!(
            explain_render_registries_misses(&state)
                .misses
                .iter()
                .any(|miss| miss.kind == "Shape"
                    && miss.registry == RenderRegistryTable::ShapeRasterizer)
        );
    }

    #[test]
    fn preserves_expected_surface_absence_without_rasterizing_or_writing_a_batch() {
        let mut state = create_gl_state();
        register_gl_standard_material(&mut state);
        let calls = counting_rasterizer(&mut state);
        let proxy = make_shape_node(&mut state, solid_shape(), true);

        draw_gl_raster_shape(&mut state, &proxy);

        assert_eq!(*calls.lock().unwrap(), 0);
        assert_eq!(state.gl_runtime.borrow().quad_batch_writer_count, 0);
    }

    #[test]
    fn does_nothing_for_an_empty_command_list_or_absent_renderer_data() {
        let mut state = create_gl_state();
        let calls = counting_rasterizer(&mut state);
        let empty = make_shape_node(&mut state, create_shape(), true);
        draw_gl_raster_shape(&mut state, &empty);
        let no_data = make_shape_node(&mut state, solid_shape(), false);
        draw_gl_raster_shape(&mut state, &no_data);
        assert_eq!(*calls.lock().unwrap(), 0);
    }
}

mod gl_raster_shape_renderer {
    use super::*;

    #[test]
    fn declares_batch_format_quad_and_the_shared_shape_data_lifecycle() {
        assert_eq!(GL_RASTER_SHAPE_RENDERER.format, Some(BatchFormat::Quad));
        assert!(GL_RASTER_SHAPE_RENDERER.destroy_data.is_some());
        assert!(std::ptr::fn_addr_eq(
            GL_RASTER_SHAPE_RENDERER.submit,
            draw_gl_raster_shape as fn(&mut GlRenderState, &RenderProxy2D<GlRenderState>)
        ));
    }
}
