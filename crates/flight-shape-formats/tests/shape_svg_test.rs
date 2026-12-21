//! flight-compiler: target-native

use std::sync::{Arc, RwLock};

use flight_geometry::create_matrix;
use flight_path::contract::PathWinding;
use flight_shape::contract::{
    CapsStyle, GradientType, InterpolationMethod, JointStyle, LineScaleMode, ShapeLineOptions,
    SpreadMethod, append_shape_begin_fill, append_shape_begin_gradient_fill,
    append_shape_begin_texture_fill, append_shape_circle, append_shape_draw_triangles,
    append_shape_end_fill, append_shape_line_gradient_style, append_shape_line_style,
    append_shape_line_to, append_shape_move_to, append_shape_path, append_shape_rectangle,
    create_shape,
};
use flight_shape_formats::contract::*;
use flight_texture::contract::create_texture;

fn svg(shape: &flight_entity::Ref<flight_shape::contract::Shape>) -> String {
    return format_shape_svg(&shape.read().unwrap(), None);
}

mod explain_shape_svg {
    use super::*;

    #[test]
    fn names_texture_paints_and_triangles_once_in_order_of_first_use() {
        let shape = create_shape();
        let texture = Arc::new(RwLock::new(create_texture(None)));
        append_shape_begin_texture_fill(&shape, &texture, None);
        append_shape_rectangle(&shape, 0.0, 0.0, 4.0, 4.0);
        append_shape_draw_triangles(&shape, &[0.0, 0.0, 1.0, 0.0, 0.0, 1.0], None, None, None);
        append_shape_begin_texture_fill(&shape, &texture, None);
        assert_eq!(
            explain_shape_svg(&shape.read().unwrap()).unsupported,
            vec!["beginTextureFill".to_string(), "drawTriangles".to_string()]
        );
    }
}

mod format_shape_svg {
    use super::*;

    #[test]
    fn writes_a_solid_fill_with_a_view_box_around_the_geometry() {
        let shape = create_shape();
        append_shape_begin_fill(&shape, 0x3d7fffff);
        append_shape_rectangle(&shape, 10.0, 20.0, 30.0, 40.0);
        append_shape_end_fill(&shape);
        assert_eq!(
            svg(&shape),
            "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"10 20 30 40\" width=\"30\" height=\"40\">\
             <path d=\"M10 20L40 20L40 60L10 60Z\" fill=\"#3d7fff\"/></svg>"
        );
    }

    #[test]
    fn writes_a_translucent_colour_as_colour_plus_opacity() {
        let shape = create_shape();
        append_shape_begin_fill(&shape, 0xff000080);
        append_shape_rectangle(&shape, 0.0, 0.0, 1.0, 1.0);
        assert!(svg(&shape).contains("fill=\"#ff0000\" fill-opacity=\"0.502\""));
    }

    #[test]
    fn writes_stroke_attributes_and_pads_the_view_box() {
        let shape = create_shape();
        let options = ShapeLineOptions {
            caps: Some(CapsStyle::None),
            joints: Some(JointStyle::Miter),
            miter_limit: Some(5.0),
            pixel_hinting: None,
            scale_mode: Some(LineScaleMode::None),
        };
        append_shape_line_style(&shape, 4.0, 0x00ff00ff, Some(&options));
        append_shape_move_to(&shape, 0.0, 0.0);
        append_shape_line_to(&shape, 10.0, 0.0);
        let out = svg(&shape);
        assert!(out.contains(
            "<path d=\"M0 0L10 0\" stroke=\"#00ff00\" fill=\"none\" stroke-width=\"4\" stroke-linecap=\"butt\" \
             stroke-linejoin=\"miter\" stroke-miterlimit=\"5\" vector-effect=\"non-scaling-stroke\"/>"
        ));
        assert!(out.contains("viewBox=\"-2 -2 14 4\""));
    }

    #[test]
    fn starts_a_fill_from_the_pen_when_its_first_command_is_a_line() {
        let shape = create_shape();
        append_shape_move_to(&shape, 1.0, 2.0);
        append_shape_begin_fill(&shape, 0x000000ff);
        append_shape_line_to(&shape, 3.0, 2.0);
        append_shape_line_to(&shape, 3.0, 4.0);
        assert!(svg(&shape).contains("<path d=\"M1 2L3 2L3 4\" fill=\"#000000\"/>"));
    }

    #[test]
    fn writes_a_linear_gradient_with_matrix_stops_spread_and_interpolation() {
        let shape = create_shape();
        let matrix = create_matrix(0.5, 0.0, 0.0, 0.5, 100.0, 50.0);
        append_shape_begin_gradient_fill(
            &shape,
            GradientType::Linear,
            &[0xff0000ff, 0x0000ff80],
            &[0.0, 255.0],
            Some(&matrix),
            Some(SpreadMethod::Reflect),
            Some(InterpolationMethod::LinearRgb),
            None,
        );
        append_shape_rectangle(&shape, 0.0, 0.0, 200.0, 100.0);
        let out = svg(&shape);
        assert!(out.contains(
            "<defs><linearGradient id=\"shape-gradient-0\" gradientUnits=\"userSpaceOnUse\" x1=\"-819.2\" y1=\"0\" \
             x2=\"819.2\" y2=\"0\" gradientTransform=\"matrix(0.5 0 0 0.5 100 50)\" spreadMethod=\"reflect\" \
             color-interpolation=\"linearRGB\"><stop offset=\"0\" stop-color=\"#ff0000\"/>\
             <stop offset=\"1\" stop-color=\"#0000ff\" stop-opacity=\"0.502\"/></linearGradient></defs>"
        ));
        assert!(out.contains("fill=\"url(#shape-gradient-0)\""));
    }

    #[test]
    fn writes_a_radial_gradient_and_a_gradient_stroke_with_an_id_prefix() {
        let shape = create_shape();
        append_shape_begin_gradient_fill(
            &shape,
            GradientType::Radial,
            &[0xffffffff, 0x000000ff],
            &[0.0, 128.0],
            None,
            None,
            None,
            Some(0.5),
        );
        append_shape_circle(&shape, 0.0, 0.0, 10.0);
        append_shape_end_fill(&shape);
        append_shape_line_gradient_style(
            &shape,
            2.0,
            GradientType::Linear,
            &[0xff0000ff, 0x00ff00ff],
            &[0.0, 255.0],
            None,
            None,
            None,
            None,
            None,
        );
        append_shape_move_to(&shape, 0.0, 0.0);
        append_shape_line_to(&shape, 5.0, 0.0);
        let options = ShapeSvgFormatOptions {
            id_prefix: Some("g".to_string()),
            precision: None,
        };
        let out = format_shape_svg(&shape.read().unwrap(), Some(&options));
        assert!(out.contains(
            "<radialGradient id=\"g0\" gradientUnits=\"userSpaceOnUse\" cx=\"0\" cy=\"0\" r=\"819.2\" fx=\"409.6\" fy=\"0\">"
        ));
        assert!(out.contains(&format!(
            "<stop offset=\"{}\" stop-color=\"#000000\"/>",
            128.0 / 255.0
        )));
        assert!(out.contains("stroke=\"url(#g1)\" fill=\"none\" stroke-width=\"2\""));
    }

    #[test]
    fn keeps_an_even_odd_winding_as_the_fill_rule() {
        let shape = create_shape();
        append_shape_begin_fill(&shape, 0x000000ff);
        append_shape_path(
            &shape,
            &[1, 2, 2, 2],
            &[0.0, 0.0, 4.0, 0.0, 4.0, 4.0, 0.0, 4.0],
            Some(PathWinding::EvenOdd),
        );
        assert!(svg(&shape).contains("fill=\"#000000\" fill-rule=\"evenodd\"/>"));
    }

    #[test]
    fn leaves_texture_fills_out_and_keeps_the_rest() {
        let shape = create_shape();
        let texture = Arc::new(RwLock::new(create_texture(None)));
        append_shape_begin_texture_fill(&shape, &texture, None);
        append_shape_rectangle(&shape, 0.0, 0.0, 5.0, 5.0);
        append_shape_begin_fill(&shape, 0x00ff00ff);
        append_shape_rectangle(&shape, 10.0, 10.0, 2.0, 2.0);
        let out = svg(&shape);
        assert_eq!(out.matches("<path ").count(), 1);
        assert!(out.contains("viewBox=\"10 10 2 2\""));
    }

    #[test]
    fn rounds_coordinates_to_the_requested_precision() {
        let shape = create_shape();
        append_shape_begin_fill(&shape, 0x000000ff);
        append_shape_rectangle(&shape, 0.12345, 0.0, 1.0, 1.0);
        let options = ShapeSvgFormatOptions {
            id_prefix: None,
            precision: Some(2.0),
        };
        assert!(
            format_shape_svg(&shape.read().unwrap(), Some(&options))
                .contains("viewBox=\"0.12 0 1 1\"")
        );
    }

    #[test]
    fn writes_an_empty_document_for_a_shape_with_nothing_to_draw() {
        let shape = create_shape();
        assert_eq!(
            svg(&shape),
            "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 0 0\" width=\"0\" height=\"0\"></svg>"
        );
    }
}
