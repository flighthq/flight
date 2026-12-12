use std::sync::{Arc, Mutex};

use flight_path::PathWinding;
use flight_render::{RenderRegistryTable, create_render_state, enable_render_registry_signals};
use flight_shape::{
    LineScaleMode, append_shape_begin_fill, append_shape_begin_texture_fill, append_shape_circle,
    append_shape_end_fill, append_shape_line_style, append_shape_line_texture_style,
    append_shape_line_to, append_shape_move_to, append_shape_path, append_shape_rectangle,
};
use flight_signals::connect_signal;
use flight_texture::{TextureFilter, TextureUvTransform, TextureWrap};

use flight_scene2d_canvas::*;

use crate::support::*;

mod draw_canvas_shape {
    use super::*;

    #[test]
    fn replays_the_shape_under_its_alpha_and_blend_mode() {
        let canvas = create_test_canvas(4.0, 4.0);
        let mut state = create_test_scene_render_state(&canvas);
        enable_canvas_blend_mode(&mut state);
        let shape = create_test_filled_shape(0xff0000ff, 4.0, 4.0);
        shape.write().unwrap().alpha = 0.5;
        let root: flight_node::NodeRef = shape;
        render_test_scene(&canvas, &mut state, &root, None);
        assert_eq!(get_test_pixel(&canvas, 1, 1)[3], 128);
        let direct = create_test_canvas(2.0, 2.0);
        let mut direct_state = create_test_scene_render_state(&direct);
        let shape: flight_node::NodeRef = create_test_filled_shape(0x00ff00ff, 2.0, 2.0);
        let (proxies, pass) = begin_test_proxy_pass(&direct, &mut direct_state, &shape);
        draw_canvas_shape(
            &mut direct_state,
            proxies.entries.iter().flatten().next().unwrap(),
        );
        end_canvas_render_pass(&mut direct_state, pass);
        assert_eq!(get_test_pixel(&direct, 0, 0), [0, 255, 0, 255]);
        let empty: flight_node::NodeRef = create_test_shape();
        render_test_scene(&canvas, &mut state, &empty, None);
        assert_eq!(get_test_pixel(&canvas, 1, 1), [0, 0, 0, 0]);
        assert!(std::ptr::eq(
            CANVAS_MORPH_SHAPE_RENDERER,
            &CANVAS_SHAPE_RENDERER
        ));
    }
}

mod flush_canvas_shape_path {
    use super::*;

    #[test]
    fn fills_and_strokes_the_built_path_then_starts_a_new_one() {
        let canvas = create_test_canvas(10.0, 10.0);
        let context = get_test_context(&canvas);
        let mut state = CanvasShapeDrawState {
            allow_smoothing: true,
            bitmap_h: 0.0,
            bitmap_src: None,
            bitmap_w: 0.0,
            current_x: 4.0,
            current_y: 4.0,
            fill_matrix: None,
            fill_matrix_inverse: None,
            fill_style: CanvasShapeStyle::Color("#ff0000".to_string()),
            has_current_point: true,
            has_fill: true,
            has_pending_path: true,
            has_stroke: false,
            line_scale_mode: LineScaleMode::Normal,
            stroke_style: CanvasShapeStyle::Color(String::new()),
            stroke_width: 1.0,
            subpath_start_x: 0.0,
            subpath_start_y: 0.0,
            winding_rule: "nonzero".to_string(),
        };
        context.rect(0.0, 0.0, 4.0, 4.0);
        flush_canvas_shape_path(&*context, &mut state);
        assert_eq!(get_test_pixel(&canvas, 1, 1), [255, 0, 0, 255]);
        assert!(!state.has_pending_path && !state.has_current_point);
        assert_eq!((state.current_x, state.subpath_start_x), (0.0, 0.0));
        // The path was reset, so filling again paints nothing new.
        context.set_fill_style("#0000ff");
        context.fill("nonzero");
        assert_eq!(get_test_pixel(&canvas, 1, 1), [255, 0, 0, 255]);
    }

    #[test]
    fn keeps_unscaled_strokes_at_their_device_width() {
        let canvas = create_test_canvas(40.0, 40.0);
        let mut state = create_test_render_state();
        let shape = create_test_shape();
        append_shape_line_style(
            &shape,
            Some(2.0),
            0x0000ffff,
            None,
            None,
            Some(LineScaleMode::None),
            None,
            None,
            None,
        );
        append_shape_move_to(&shape, 0.0, 5.0);
        append_shape_line_to(&shape, 10.0, 5.0);
        get_test_context(&canvas).set_transform(4.0, 0.0, 0.0, 4.0, 0.0, 0.0);
        render_test_shape(&canvas, &mut state, &shape);
        // At 4x a normal 2-unit stroke would cover y 16..24; scale mode none keeps it 2 pixels.
        assert_eq!(get_test_pixel(&canvas, 20, 19), [0, 0, 255, 255]);
        assert_eq!(get_test_pixel(&canvas, 20, 17), [0, 0, 0, 0]);
    }
}

mod render_canvas_shape_commands {
    use super::*;

    #[test]
    fn fills_with_begin_fill_colors_until_end_fill() {
        let canvas = create_test_canvas(10.0, 10.0);
        let mut state = create_test_render_state();
        let shape = create_test_shape();
        append_shape_begin_fill(&shape, 0xff0000ff, Some(0.5));
        append_shape_rectangle(&shape, 0.0, 0.0, 4.0, 4.0);
        append_shape_end_fill(&shape);
        append_shape_rectangle(&shape, 5.0, 5.0, 4.0, 4.0);
        render_test_shape(&canvas, &mut state, &shape);
        assert_eq!(get_test_pixel(&canvas, 1, 1), [255, 0, 0, 128]);
        assert_eq!(get_test_pixel(&canvas, 6, 6), [0, 0, 0, 0]);
    }

    #[test]
    fn strokes_closed_paths_on_every_side_and_fills_by_winding() {
        let canvas = create_test_canvas(12.0, 12.0);
        let mut state = create_test_render_state();
        let shape = create_test_shape();
        append_shape_line_style(
            &shape,
            Some(2.0),
            0x00ff00ff,
            None,
            None,
            None,
            None,
            None,
            None,
        );
        append_shape_path(
            &shape,
            &[1, 2, 2, 2, 7],
            &[2.0, 2.0, 10.0, 2.0, 10.0, 10.0, 2.0, 10.0],
            Some(PathWinding::NonZero),
        );
        render_test_shape(&canvas, &mut state, &shape);
        // The closing segment runs from (2, 10) back up to (2, 2).
        assert_eq!(get_test_pixel(&canvas, 2, 6), [0, 255, 0, 255]);
        assert_eq!(get_test_pixel(&canvas, 6, 6), [0, 0, 0, 0]);
    }

    #[test]
    fn draws_circles_and_segments_from_the_origin_without_a_current_point() {
        let canvas = create_test_canvas(20.0, 20.0);
        let mut state = create_test_render_state();
        let shape = create_test_shape();
        append_shape_begin_fill(&shape, 0x000000ff, None);
        append_shape_circle(&shape, 10.0, 10.0, 5.0);
        append_shape_end_fill(&shape);
        append_shape_line_style(
            &shape,
            Some(1.0),
            0xff0000ff,
            None,
            None,
            None,
            None,
            None,
            None,
        );
        append_shape_line_to(&shape, 0.0, 20.0);
        render_test_shape(&canvas, &mut state, &shape);
        assert_eq!(get_test_pixel(&canvas, 10, 10), [0, 0, 0, 255]);
        assert_eq!(get_test_pixel(&canvas, 10, 3), [0, 0, 0, 0]);
        assert_eq!(get_test_pixel(&canvas, 0, 10)[0], 255);
    }

    #[test]
    fn reports_and_skips_commands_with_no_handler() {
        let canvas = create_test_canvas(10.0, 10.0);
        let mut state = create_render_state();
        let signals = enable_render_registry_signals(&mut state);
        let misses = Arc::new(Mutex::new(Vec::new()));
        let seen = misses.clone();
        connect_signal(
            &signals.on_registry_miss,
            Arc::new(move |(table, kind): &(RenderRegistryTable, String)| {
                seen.lock().unwrap().push((*table, kind.clone()));
            }),
            None,
        );
        let shape = create_test_shape();
        append_shape_begin_fill(&shape, 0xff0000ff, None);
        append_shape_rectangle(&shape, 0.0, 0.0, 4.0, 4.0);
        let commands = shape.read().unwrap().data.commands.clone();
        let context = get_test_context(&canvas);
        render_canvas_shape_commands(&*context, &mut state, &commands, &canvas.resolvers);
        assert_eq!(get_test_pixel(&canvas, 1, 1), [0, 0, 0, 0]);
        let misses = misses.lock().unwrap();
        assert_eq!(misses.len(), 2);
        assert_eq!(
            misses[0],
            (
                RenderRegistryTable::ShapeCommandHandler,
                "beginFill".to_string()
            )
        );
    }

    #[test]
    fn fills_textures_in_the_fill_matrix_space_and_copies_rectangles_inside_them() {
        let canvas = create_test_canvas(8.0, 4.0);
        let mut state = create_test_render_state();
        register_canvas_shape_commands(&mut state, &create_canvas_texture_shape_commands());
        register_canvas_image_texture_resolver(&canvas.resolvers);
        let texture = create_test_image_texture(&canvas, 2, 1, &[255, 0, 0, 255, 0, 0, 255, 255]);
        // Nearest magnification turns smoothing off, so the doubled copy keeps whole texels.
        texture
            .write()
            .unwrap()
            .texture_fields_mut()
            .sampler
            .mag_filter = TextureFilter::Nearest;
        let shape = create_test_shape();
        let doubled = flight_geometry::create_matrix(2.0, 0.0, 0.0, 2.0, 0.0, 0.0);
        append_shape_begin_texture_fill(&shape, &texture, Some(&doubled));
        // Maps inside the 2x1 texture through the inverse matrix, so it copies with drawImage.
        append_shape_rectangle(&shape, 0.0, 0.0, 4.0, 2.0);
        append_shape_end_fill(&shape);
        render_test_shape(&canvas, &mut state, &shape);
        assert_eq!(get_test_pixel(&canvas, 1, 1), [255, 0, 0, 255]);
        assert_eq!(get_test_pixel(&canvas, 3, 1), [0, 0, 255, 255]);
        assert_eq!(get_test_pixel(&canvas, 5, 1), [0, 0, 0, 0]);
    }

    #[test]
    fn samples_only_the_mirrored_atlas_window() {
        let canvas = create_test_canvas(6.0, 2.0);
        let mut state = create_test_render_state();
        register_canvas_shape_commands(&mut state, &create_canvas_texture_shape_commands());
        register_canvas_image_texture_resolver(&canvas.resolvers);
        let texture = create_test_image_texture(
            &canvas,
            4,
            1,
            &[
                0, 255, 0, 255, 255, 0, 0, 255, 0, 0, 255, 255, 0, 255, 0, 255,
            ],
        );
        {
            let mut texture = texture.write().unwrap();
            let fields = texture.texture_fields_mut();
            fields.sampler.mag_filter = TextureFilter::Nearest;
            fields.uv_offset.x = 0.25;
            fields.uv_scale.x = 0.5;
        }
        let shape = create_test_shape();
        let mirror = flight_geometry::create_matrix(-2.0, 0.0, 0.0, 2.0, 4.0, 0.0);
        append_shape_begin_texture_fill(&shape, &texture, Some(&mirror));
        append_shape_rectangle(&shape, 0.0, 0.0, 4.0, 2.0);
        append_shape_end_fill(&shape);
        render_test_shape(&canvas, &mut state, &shape);

        assert_eq!(get_test_pixel(&canvas, 0, 0), [0, 0, 255, 255]);
        assert_eq!(get_test_pixel(&canvas, 3, 0), [255, 0, 0, 255]);
        assert_eq!(get_test_pixel(&canvas, 4, 0), [0, 0, 0, 0]);
    }

    #[test]
    fn strokes_with_texture_line_styles() {
        let canvas = create_test_canvas(8.0, 8.0);
        let mut state = create_test_render_state();
        register_canvas_shape_commands(&mut state, &create_canvas_texture_shape_commands());
        register_canvas_image_texture_resolver(&canvas.resolvers);
        let texture = create_test_image_texture(&canvas, 1, 1, &[0, 255, 0, 255]);
        texture.write().unwrap().texture_fields_mut().sampler.wrap_u = TextureWrap::Repeat;
        texture.write().unwrap().texture_fields_mut().sampler.wrap_v = TextureWrap::Repeat;
        let shape = create_test_shape();
        append_shape_line_style(
            &shape,
            Some(2.0),
            0xff0000ff,
            None,
            None,
            None,
            None,
            None,
            None,
        );
        append_shape_line_texture_style(&shape, &texture, None);
        append_shape_move_to(&shape, 0.0, 4.0);
        append_shape_line_to(&shape, 8.0, 4.0);
        render_test_shape(&canvas, &mut state, &shape);
        assert_eq!(get_test_pixel(&canvas, 4, 4), [0, 255, 0, 255]);
    }
}
