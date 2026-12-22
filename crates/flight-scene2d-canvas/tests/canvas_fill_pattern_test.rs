use flight_geometry::create_matrix;
use flight_scene2d_canvas::*;
use flight_shape::contract::SpreadMethod;
use flight_shape::{GradientType, append_shape_begin_gradient_fill, append_shape_rectangle};

use crate::support::*;

// Maps Flash's ±819.2 gradient box onto x 0..20 (and y the same scale), centered at (10, 10).
fn box_matrix() -> flight_geometry::Matrix {
    let scale = 20.0 / 1638.4;
    return create_matrix(scale, 0.0, 0.0, scale, 10.0, 10.0);
}

fn render_gradient(gradient_type: GradientType, spread: SpreadMethod, width: f64) -> TestCanvas {
    let canvas = create_test_canvas(width, 20.0);
    let mut state = create_test_render_state();
    let shape = create_test_shape();
    let matrix = box_matrix();
    append_shape_begin_gradient_fill(
        &shape,
        gradient_type,
        &[0xff0000ff, 0x0000ffff],
        &[0.0, 255.0],
        Some(&matrix),
        Some(spread),
        None,
        None,
    );
    append_shape_rectangle(&shape, 0.0, 0.0, width, 20.0);
    render_test_shape(&canvas, &mut state, &shape);
    return canvas;
}

mod create_canvas_bitmap_pattern {
    use super::*;
    use flight_texture::{TextureUvTransform, TextureWrap};

    #[test]
    fn repeats_along_the_axes_the_sampler_wraps() {
        let canvas = create_test_canvas(4.0, 2.0);
        register_canvas_image_texture_resolver(&canvas.resolvers);
        let texture = create_test_image_texture(&canvas, 2, 1, &[255, 0, 0, 255, 0, 0, 255, 255]);
        texture.write().unwrap().texture_fields_mut().sampler.wrap_u = TextureWrap::Repeat;
        let context = get_test_context(&canvas);
        let pattern = create_canvas_bitmap_pattern(&*context, &texture, &canvas.resolvers, true);
        context.set_fill_style_pattern(&pattern.unwrap());
        context.fill_rect(0.0, 0.0, 4.0, 2.0);
        assert_eq!(get_test_pixel(&canvas, 2, 0), [255, 0, 0, 255]);
        assert_eq!(get_test_pixel(&canvas, 3, 0), [0, 0, 255, 255]);
        assert_eq!(get_test_pixel(&canvas, 0, 1), [0, 0, 0, 0]);
    }

    #[test]
    fn has_no_pattern_for_an_unresolved_texture() {
        let canvas = create_test_canvas(1.0, 1.0);
        let texture = create_test_image_texture(&canvas, 1, 1, &[0, 0, 0, 255]);
        let context = get_test_context(&canvas);
        let pattern = create_canvas_bitmap_pattern(&*context, &texture, &canvas.resolvers, true);
        assert!(pattern.is_none());
    }
}

mod create_canvas_gradient_pattern {
    use super::*;

    #[test]
    fn returns_a_gradient_style_for_pad_and_a_pattern_for_repeat() {
        let canvas = create_test_canvas(20.0, 20.0);
        let context = get_test_context(&canvas);
        let stops = CanvasGradientStops {
            colors: &[4278190335.0, 65535.0],
            ratios: &[0.0, 255.0],
        };
        let matrix = box_matrix();
        let pad = create_canvas_gradient_pattern(
            &*context,
            &canvas.resolvers,
            "linear",
            stops,
            Some(&matrix),
            "pad",
            0.0,
        );
        assert!(matches!(pad, Some(CanvasShapeStyle::Gradient(_))));
        let repeat = create_canvas_gradient_pattern(
            &*context,
            &canvas.resolvers,
            "linear",
            stops,
            None,
            "repeat",
            0.0,
        );
        assert!(matches!(repeat, Some(CanvasShapeStyle::Pattern(_))));
    }

    #[test]
    fn fills_pad_linear_gradients_across_the_box_and_beyond() {
        let canvas = render_gradient(GradientType::Linear, SpreadMethod::Pad, 30.0);
        let left = get_test_pixel(&canvas, 0, 5);
        let middle = get_test_pixel(&canvas, 10, 5);
        let beyond = get_test_pixel(&canvas, 28, 5);
        assert!(left[0] > 240 && left[2] < 15, "{left:?}");
        assert!(middle[0] > 100 && middle[2] > 100, "{middle:?}");
        assert_eq!(beyond, [0, 0, 255, 255]);
    }

    #[test]
    fn keeps_the_isolines_of_a_sheared_linear_gradient() {
        let canvas = create_test_canvas(20.0, 20.0);
        let mut state = create_test_render_state();
        let shape = create_test_shape();
        let scale = 20.0 / 1638.4;
        // The gradient's y axis leans 45 degrees, so its colour bands run diagonally.
        let matrix = create_matrix(scale, 0.0, scale, scale, 10.0, 10.0);
        append_shape_begin_gradient_fill(
            &shape,
            GradientType::Linear,
            &[0xff0000ff, 0x0000ffff],
            &[0.0, 255.0],
            Some(&matrix),
            None,
            None,
            None,
        );
        append_shape_rectangle(&shape, 0.0, 0.0, 20.0, 20.0);
        render_test_shape(&canvas, &mut state, &shape);
        let top = get_test_pixel(&canvas, 10, 3);
        let bottom = get_test_pixel(&canvas, 10, 17);
        assert!(top[2] > top[0] + 100, "{top:?}");
        assert!(bottom[0] > bottom[2] + 100, "{bottom:?}");
    }

    #[test]
    fn places_a_sheared_pad_gradient_so_its_bands_follow_the_matrix() {
        let canvas = create_test_canvas(20.0, 20.0);
        let context = get_test_context(&canvas);
        let stops = CanvasGradientStops {
            colors: &[4278190335.0, 65535.0],
            ratios: &[0.0, 255.0],
        };
        let scale = 20.0 / 1638.4;
        // The gradient's y axis leans 45 degrees, so its colour bands run diagonally.
        let matrix = create_matrix(scale, 0.0, scale, scale, 10.0, 10.0);
        let style = create_canvas_gradient_pattern(
            &*context,
            &canvas.resolvers,
            "linear",
            stops,
            Some(&matrix),
            "pad",
            0.0,
        );
        let Some(CanvasShapeStyle::Gradient(gradient)) = style else {
            panic!("expected a gradient");
        };
        context.set_fill_style_gradient(&gradient);
        context.fill_rect(0.0, 0.0, 20.0, 20.0);
        let top = get_test_pixel(&canvas, 10, 3);
        let bottom = get_test_pixel(&canvas, 10, 17);
        assert!(top[2] > top[0] + 100, "{top:?}");
        assert!(bottom[0] > bottom[2] + 100, "{bottom:?}");
    }

    #[test]
    fn fills_radial_gradients_from_the_box_center() {
        let canvas = render_gradient(GradientType::Radial, SpreadMethod::Pad, 20.0);
        let center = get_test_pixel(&canvas, 10, 10);
        let corner = get_test_pixel(&canvas, 0, 0);
        assert!(center[0] > 230, "{center:?}");
        assert_eq!(corner, [0, 0, 255, 255]);
    }

    #[test]
    fn stretches_a_radial_gradient_into_the_ellipse_its_matrix_names() {
        let canvas = create_test_canvas(20.0, 20.0);
        let mut state = create_test_render_state();
        let shape = create_test_shape();
        // The box spans x 0..20 but only y 5..15, so the ring ends 10 across and 5 down.
        let matrix = create_matrix(20.0 / 1638.4, 0.0, 0.0, 10.0 / 1638.4, 10.0, 10.0);
        append_shape_begin_gradient_fill(
            &shape,
            GradientType::Radial,
            &[0xff0000ff, 0x0000ffff],
            &[0.0, 255.0],
            Some(&matrix),
            None,
            None,
            None,
        );
        append_shape_rectangle(&shape, 0.0, 0.0, 20.0, 20.0);
        render_test_shape(&canvas, &mut state, &shape);
        let across = get_test_pixel(&canvas, 16, 10);
        let down = get_test_pixel(&canvas, 10, 16);
        assert!(across[0] > 60, "{across:?}");
        assert_eq!(down, [0, 0, 255, 255]);
    }

    #[test]
    fn tiles_repeated_and_reflected_linear_gradients_beyond_the_box() {
        let repeat = render_gradient(GradientType::Linear, SpreadMethod::Repeat, 40.0);
        // The box spans 0..20, so 22 sits just past a seam, back at the first color.
        let start = get_test_pixel(&repeat, 22, 5);
        assert!(start[0] > 200 && start[2] < 60, "{start:?}");
        let reflect = render_gradient(GradientType::Linear, SpreadMethod::Reflect, 40.0);
        // Reflected, the next box runs backward, so 22 is still near the last color.
        let mirrored = get_test_pixel(&reflect, 22, 5);
        assert!(mirrored[2] > 200 && mirrored[0] < 60, "{mirrored:?}");
    }

    #[test]
    fn rotated_spreads_keep_their_phase_at_negative_coordinates_and_across_crops() {
        let scale = 20.0 / 1638.4;
        let matrix = create_matrix(0.0, scale, -scale, 0.0, -4.0, 0.0);
        let mut state = create_test_render_state();
        for spread in [SpreadMethod::Repeat, SpreadMethod::Reflect] {
            let shape = create_test_shape();
            append_shape_begin_gradient_fill(
                &shape,
                GradientType::Linear,
                &[0xff0000ff, 0x0000ffff],
                &[0.0, 255.0],
                Some(&matrix),
                Some(spread),
                None,
                None,
            );
            append_shape_rectangle(&shape, -18.0, -30.0, 40.0, 80.0);

            let display = create_test_canvas(60.0, 100.0);
            get_test_context(&display).set_transform(1.0, 0.0, 0.0, 1.0, 20.0, 36.0);
            render_test_shape(&display, &mut state, &shape);
            let raster = create_test_canvas(80.0, 160.0);
            // The GL fallback crops to the shape bounds and rasterizes at its pixel ratio.
            get_test_context(&raster).set_transform(2.0, 0.0, 0.0, 2.0, 36.0, 60.0);
            let rasterize = create_canvas_shape_rasterizer(raster.resolvers.clone());
            let commands = shape.read().unwrap().data.commands.clone();
            rasterize(
                &raster.surface.read().unwrap().context,
                &commands,
                &mut state,
            );

            for (display_y, raster_y) in [(8, 5), (48, 85)] {
                let display_pixel = get_test_pixel(&display, 15, display_y);
                let raster_pixel = get_test_pixel(&raster, 26, raster_y);
                for pixel in [display_pixel, raster_pixel] {
                    assert_eq!(pixel[3], 255, "{pixel:?}");
                    if spread == SpreadMethod::Repeat {
                        assert!(pixel[0] > 200 && pixel[2] < 60, "{pixel:?}");
                    } else {
                        assert!(pixel[2] > 200 && pixel[0] < 60, "{pixel:?}");
                    }
                }
            }
        }
    }
}

mod get_canvas_shape_rgba_string {
    use super::*;

    #[test]
    fn reads_the_packed_alpha_byte() {
        assert_eq!(
            get_canvas_shape_rgba_string(0xff800080),
            "rgba(255,128,0,0.5019607843137255)"
        );
        assert_eq!(get_canvas_shape_rgba_string(0x00000000), "rgba(0,0,0,0)");
    }
}
