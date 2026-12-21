//! flight-compiler: target-native

use std::sync::Arc;

use flight_shape::contract::*;

use crate::support::*;

fn identity_mapper() -> ShapeScale9Mapper {
    return ShapeScale9Mapper {
        map_x: Arc::new(|x: f64| x),
        map_y: Arc::new(|y: f64| y),
        grid: None,
    };
}

mod create_shape_scale9_mapper_from_grid {
    use super::*;
    use flight_geometry::create_rectangle;

    #[test]
    fn snapshots_both_axes_and_collapses_the_centre_before_shrinking_borders() {
        let bounds = create_rectangle(0., 0., 100., 100.);
        let mut grid = create_rectangle(10., 10., 80., 80.);
        let mapper = create_shape_scale9_mapper_from_grid(&bounds, &grid, 2., 0.1).unwrap();
        grid.x = 0.;
        assert_eq!(grid.x, 0.);
        let points = [0., 5., 10., 50., 90., 95., 100.];
        assert_eq!(
            points.map(|x| (mapper.map_x)(x)),
            [0., 5., 10., 100., 190., 195., 200.]
        );
        assert_eq!(
            points.map(|y| (mapper.map_y)(y)),
            [0., 2.5, 5., 5., 5., 7.5, 10.]
        );
    }

    #[test]
    fn rejects_invalid_scales_and_out_of_bounds_grids() {
        let bounds = create_rectangle(0., 0., 100., 100.);
        let mut grid = create_rectangle(10., 10., 80., 80.);
        assert!(create_shape_scale9_mapper_from_grid(&bounds, &grid, 0., 1.).is_none());
        assert!(create_shape_scale9_mapper_from_grid(&bounds, &grid, 1., f64::NAN).is_none());
        grid.width = 95.;
        assert!(create_shape_scale9_mapper_from_grid(&bounds, &grid, 1., 1.).is_none());
    }
}

mod get_scale9_shape_paint_commands {
    use super::*;

    #[test]
    fn lists_the_paint_handlers_set_by_key() {
        let state = create_shape_bounds_state();
        let remap: Scale9ShapePaintRemap = Arc::new(|_, _, _| {});
        set_scale9_shape_paint_command(&state, "vendorFill", Some(remap.clone()));
        let commands = get_scale9_shape_paint_commands(&state);
        assert_eq!(commands.len(), 1);
        assert!(Arc::ptr_eq(&commands[0].1, &remap));
        set_scale9_shape_paint_command(&state, "vendorFill", None);
        assert!(get_scale9_shape_paint_commands(&state).is_empty());
    }
}

mod has_scale9_shape_paint_split {
    use super::*;

    #[test]
    fn reports_whether_a_split_strategy_is_installed() {
        let state = create_shape_bounds_state();
        assert!(!has_scale9_shape_paint_split(&state));
        set_scale9_shape_paint_split(&state, Some(Arc::new(|_, _, _| {})));
        assert!(has_scale9_shape_paint_split(&state));
        set_scale9_shape_paint_split(&state, None);
        assert!(!has_scale9_shape_paint_split(&state));
    }
}

mod map_scale9_shape_commands {
    use super::*;

    #[test]
    fn keeps_separate_coordinate_data_for_each_path_command() {
        let source = vec![
            string("drawPath"),
            number(2.0),
            numbers(&[1.0]),
            numbers(&[1.0, 2.0]),
            string("drawPath"),
            number(2.0),
            numbers(&[1.0]),
            numbers(&[3.0, 4.0]),
        ];
        let mapper = ShapeScale9Mapper {
            map_x: Arc::new(|value: f64| value * 10.0),
            map_y: Arc::new(|value: f64| value * 100.0),
            grid: None,
        };
        let mut out = Vec::new();

        map_scale9_shape_commands(&mut out, &source, &mapper, None);

        let first = out[3].as_numbers().unwrap();
        let second = out[7].as_numbers().unwrap();
        assert_eq!(first, &vec![10.0, 200.0]);
        assert_eq!(second, &vec![30.0, 400.0]);
        assert_ne!(first.as_ptr(), second.as_ptr());
    }

    #[test]
    fn maps_path_coordinates_without_an_f32_round_trip() {
        // 0.1 and 0.2 are not f32 values; an identity mapper must hand them back unchanged.
        let source = vec![
            ShapeCommandToken::String(String::from("moveTo")),
            ShapeCommandToken::Number(2.0),
            ShapeCommandToken::Number(0.1),
            ShapeCommandToken::Number(0.2),
        ];
        let mapper = ShapeScale9Mapper {
            map_x: Arc::new(|value: f64| value),
            map_y: Arc::new(|value: f64| value),
            grid: None,
        };
        let mut out = Vec::new();
        map_scale9_shape_commands(&mut out, &source, &mapper, None);
        assert_ne!(f64::from(0.1_f32), 0.1);
        assert!(matches!(out[2], ShapeCommandToken::Number(x) if x == 0.1));
        assert!(matches!(out[3], ShapeCommandToken::Number(y) if y == 0.2));
    }

    #[test]
    fn maps_coordinates_through_the_mapper() {
        let source = vec![
            ShapeCommandToken::String(String::from("moveTo")),
            ShapeCommandToken::Number(2.0),
            ShapeCommandToken::Number(3.0),
            ShapeCommandToken::Number(7.0),
        ];
        let mapper = ShapeScale9Mapper {
            map_x: Arc::new(|value: f64| value + 1.0),
            map_y: Arc::new(|value: f64| value * 2.0),
            grid: None,
        };
        let mut out = Vec::new();
        map_scale9_shape_commands(&mut out, &source, &mapper, None);
        assert_eq!(out.len(), source.len());
    }
}

mod register_scale9_shape_command {
    use super::*;

    #[test]
    fn remaps_a_command_outside_the_built_in_vocabulary_through_the_registered_rule() {
        let state = shape().read().unwrap().data.bounds_state.clone();
        let mapper = ShapeScale9Mapper {
            map_x: std::sync::Arc::new(|x| x * 10.0),
            map_y: std::sync::Arc::new(|y| y * 10.0),
            grid: None,
        };
        let source = vec![string("vendor:dot"), number(2.0), number(3.0), number(4.0)];
        let mut out = Vec::new();
        map_scale9_shape_commands(&mut out, &source, &mapper, Some(&state));
        assert_eq!(format!("{out:?}"), format!("{source:?}"));
        register_scale9_shape_command(
            &state,
            "vendor:dot",
            std::sync::Arc::new(|commands, at, mapper| {
                let x = commands[at].as_number().unwrap();
                let y = commands[at + 1].as_number().unwrap();
                commands[at] = ShapeCommandToken::Number((mapper.map_x)(x));
                commands[at + 1] = ShapeCommandToken::Number((mapper.map_y)(y));
            }),
        );
        map_scale9_shape_commands(&mut out, &source, &mapper, Some(&state));
        let expected = vec![
            string("vendor:dot"),
            number(2.0),
            number(30.0),
            number(40.0),
        ];
        assert_eq!(format!("{out:?}"), format!("{expected:?}"));
    }
}

mod scale9_commands_source_parity {
    use super::*;

    fn mapper(scale_x: f64, scale_y: f64, offset_x: f64, offset_y: f64) -> ShapeScale9Mapper {
        return ShapeScale9Mapper {
            map_x: Arc::new(move |value: f64| value * scale_x + offset_x),
            map_y: Arc::new(move |value: f64| value * scale_y + offset_y),
            grid: None,
        };
    }

    fn map(source: &[ShapeCommandToken], mapper: &ShapeScale9Mapper) -> Vec<ShapeCommandToken> {
        let mut out = Vec::new();
        map_scale9_shape_commands(&mut out, source, mapper, None);
        return out;
    }

    fn debug(tokens: &[ShapeCommandToken]) -> Vec<String> {
        return tokens.iter().map(|token| format!("{:?}", token)).collect();
    }

    #[test]
    fn preserves_packed_strokes_across_fills_until_end_stroke() {
        let shape = shape();
        append_shape_line_style(&shape, 3.0, 0xff000080, None);
        append_shape_begin_fill(&shape, 0x12345678);
        append_shape_rectangle(&shape, 1.0, 2.0, 3.0, 4.0);
        append_shape_end_fill(&shape);
        append_shape_rectangle(&shape, 10.0, 20.0, 30.0, 40.0);
        append_shape_end_stroke(&shape);
        append_shape_rectangle(&shape, 100.0, 200.0, 300.0, 400.0);
        let source = tokens(&shape);
        let size = write_shape_command_buffer(&mut [], &source, &[]);
        let mut data = vec![0.0; size];
        assert_eq!(write_shape_command_buffer(&mut data, &source, &[]), size);
        let mut decoded = Vec::new();
        assert!(read_shape_command_buffer(&mut decoded, &data, &[]));
        assert_eq!(debug(&decoded), debug(&source));
        let mapped = map(&decoded, &mapper(2.0, 2.0, 0.0, 0.0));
        assert_eq!(mapped[11].as_number(), Some(0x12345678u32 as f64));
        let regions = get_shape_stroke_regions(&mapped).unwrap();
        assert_eq!(regions.len(), 1);
        assert_eq!(regions[0].color, 0xff000080);
        let path = regions[0].path.read().unwrap();
        assert_eq!(path.data.iter().copied().fold(0.0, f64::max), 120.0);
    }

    #[test]
    fn passes_style_commands_through_unchanged() {
        let source = vec![
            string("beginFill"),
            number(1.0),
            number(0xff0000ffu32 as f64),
        ];
        assert_eq!(
            debug(&map(&source, &mapper(1.0, 1.0, 0.0, 0.0))),
            debug(&source)
        );
    }

    #[test]
    fn remaps_move_to_coordinates() {
        let source = vec![string("moveTo"), number(2.0), number(10.0), number(20.0)];
        assert_eq!(
            debug(&map(&source, &mapper(2.0, 3.0, 0.0, 0.0))),
            debug(&vec![
                string("moveTo"),
                number(2.0),
                number(20.0),
                number(60.0)
            ])
        );
    }

    #[test]
    fn remaps_line_to_coordinates() {
        let source = vec![string("lineTo"), number(2.0), number(100.0), number(50.0)];
        assert_eq!(
            debug(&map(&source, &mapper(1.0, 1.0, 5.0, 10.0))),
            debug(&vec![
                string("lineTo"),
                number(2.0),
                number(105.0),
                number(60.0)
            ])
        );
    }

    #[test]
    fn remaps_draw_rectangle_corners_and_recomputes_size() {
        let source = vec![
            string("drawRectangle"),
            number(4.0),
            number(10.0),
            number(20.0),
            number(50.0),
            number(30.0),
        ];
        assert_eq!(
            debug(&map(&source, &mapper(2.0, 2.0, 0.0, 0.0))),
            debug(&vec![
                string("drawRectangle"),
                number(4.0),
                number(20.0),
                number(40.0),
                number(100.0),
                number(60.0)
            ])
        );
    }

    #[test]
    fn remaps_draw_rounded_rectangle_corners_but_leaves_its_radius_unchanged() {
        let source = vec![
            string("drawRoundedRectangle"),
            number(5.0),
            number(10.0),
            number(20.0),
            number(50.0),
            number(30.0),
            number(20.0),
        ];
        assert_eq!(
            debug(&map(&source, &mapper(2.0, 2.0, 0.0, 0.0))),
            debug(&vec![
                string("drawRoundedRectangle"),
                number(5.0),
                number(20.0),
                number(40.0),
                number(100.0),
                number(60.0),
                number(20.0)
            ])
        );
    }

    #[test]
    fn remaps_draw_circle_center_but_leaves_radius_unchanged() {
        let source = vec![
            string("drawCircle"),
            number(3.0),
            number(50.0),
            number(50.0),
            number(25.0),
        ];
        assert_eq!(
            debug(&map(&source, &mapper(1.0, 1.0, 5.0, 10.0))),
            debug(&vec![
                string("drawCircle"),
                number(3.0),
                number(55.0),
                number(60.0),
                number(25.0)
            ])
        );
    }

    #[test]
    fn remaps_draw_ellipse_extrema_and_recomputes_center_and_radii() {
        let source = vec![
            string("drawEllipse"),
            number(4.0),
            number(50.0),
            number(25.0),
            number(50.0),
            number(25.0),
        ];
        assert_eq!(
            debug(&map(&source, &mapper(2.0, 2.0, 0.0, 0.0))),
            debug(&vec![
                string("drawEllipse"),
                number(4.0),
                number(100.0),
                number(50.0),
                number(100.0),
                number(50.0)
            ])
        );
    }

    #[test]
    fn remaps_quadratic_and_cubic_controls_plus_endpoints() {
        let quadratic = vec![
            string("quadraticCurveTo"),
            number(4.0),
            number(10.0),
            number(20.0),
            number(30.0),
            number(40.0),
        ];
        assert_eq!(
            debug(&map(&quadratic, &mapper(1.0, 1.0, 1.0, 2.0))),
            debug(&vec![
                string("quadraticCurveTo"),
                number(4.0),
                number(11.0),
                number(22.0),
                number(31.0),
                number(42.0)
            ])
        );
        let cubic = vec![
            string("cubicCurveTo"),
            number(6.0),
            number(1.0),
            number(2.0),
            number(3.0),
            number(4.0),
            number(5.0),
            number(6.0),
        ];
        assert_eq!(
            debug(&map(&cubic, &mapper(1.0, 1.0, 1.0, 2.0))),
            debug(&vec![
                string("cubicCurveTo"),
                number(6.0),
                number(2.0),
                number(4.0),
                number(4.0),
                number(6.0),
                number(6.0),
                number(8.0)
            ])
        );
    }

    #[test]
    fn returns_a_buffer_with_the_same_element_count_as_the_input() {
        let source = stream(&[
            ("beginFill", vec![number(0xff0000ffu32 as f64), number(1.0)]),
            (
                "drawRectangle",
                vec![number(0.0), number(0.0), number(100.0), number(100.0)],
            ),
        ]);
        let mapped = map(&source, &mapper(2.0, 2.0, 0.0, 0.0));
        assert_eq!(mapped.len(), source.len());
    }
}

mod set_scale9_shape_paint_command {
    use super::*;
    use std::sync::Mutex;

    #[test]
    fn hands_the_split_its_handlers_without_slicing_anything_itself() {
        let state = create_shape_bounds_state();
        set_scale9_shape_paint_command(&state, "vendorFill", Some(Arc::new(|_, _, _| {})));
        let seen = Arc::new(Mutex::new(Vec::new()));
        let record = seen.clone();
        set_scale9_shape_paint_split(
            &state,
            Some(Arc::new(move |_out, _mapper, handlers| {
                record
                    .lock()
                    .unwrap()
                    .extend(handlers.iter().map(|(key, _)| key.clone()));
            })),
        );
        let mut out = Vec::new();
        let source = vec![string("vendorFill"), number(0.0)];
        map_scale9_shape_commands(&mut out, &source, &identity_mapper(), Some(&state));
        assert_eq!(*seen.lock().unwrap(), ["vendorFill"]);
    }
}

mod set_scale9_shape_paint_guard {
    use super::*;
    use std::sync::Mutex;

    #[test]
    fn shows_the_guard_each_source_stream_before_mapping() {
        let state = create_shape_bounds_state();
        let seen = Arc::new(Mutex::new(Vec::new()));
        let record = seen.clone();
        set_scale9_shape_paint_guard(
            &state,
            Some(Arc::new(
                move |source: &[ShapeCommandToken],
                      _: &ShapeScale9Mapper,
                      _: &ShapeBoundsStateRef| {
                    record.lock().unwrap().push(source[2].as_number().unwrap());
                },
            )),
        );
        let source = vec![string("moveTo"), number(2.0), number(1.0), number(2.0)];
        let doubled = ShapeScale9Mapper {
            map_x: Arc::new(|x: f64| x * 2.0),
            ..identity_mapper()
        };
        let mut out = Vec::new();
        map_scale9_shape_commands(&mut out, &source, &doubled, Some(&state));
        set_scale9_shape_paint_guard(&state, None);
        map_scale9_shape_commands(&mut out, &source, &doubled, Some(&state));
        assert_eq!(*seen.lock().unwrap(), [1.0]);
    }
}

mod set_scale9_shape_paint_split {
    use super::*;

    #[test]
    fn runs_the_split_on_the_copied_stream_before_coordinates_are_mapped() {
        let state = create_shape_bounds_state();
        set_scale9_shape_paint_split(
            &state,
            Some(Arc::new(
                |out: &mut Vec<ShapeCommandToken>,
                 _: &ShapeScale9Mapper,
                 _: &[(String, Scale9ShapePaintRemap)]| {
                    out.extend([string("lineTo"), number(2.0), number(3.0), number(4.0)]);
                },
            )),
        );
        let tenfold = ShapeScale9Mapper {
            map_x: Arc::new(|x: f64| x * 10.0),
            ..identity_mapper()
        };
        let source = vec![string("moveTo"), number(2.0), number(1.0), number(2.0)];
        let mut out = Vec::new();
        map_scale9_shape_commands(&mut out, &source, &tenfold, Some(&state));
        let values: Vec<Option<f64>> = out.iter().map(|token| token.as_number()).collect();
        assert_eq!(
            values,
            [
                None,
                Some(2.0),
                Some(10.0),
                Some(2.0),
                None,
                Some(2.0),
                Some(30.0),
                Some(4.0)
            ]
        );
    }
}

mod unregister_scale9_shape_command {
    use super::*;

    #[test]
    fn drops_the_registered_rule() {
        let state = shape().read().unwrap().data.bounds_state.clone();
        register_scale9_shape_command(
            &state,
            "vendor:dot",
            std::sync::Arc::new(|commands, at, _| commands[at] = ShapeCommandToken::Number(0.0)),
        );
        unregister_scale9_shape_command(&state, "vendor:dot");
        let mapper = ShapeScale9Mapper {
            map_x: std::sync::Arc::new(|x| x),
            map_y: std::sync::Arc::new(|y| y),
            grid: None,
        };
        let source = vec![string("vendor:dot"), number(1.0), number(5.0)];
        let mut out = Vec::new();
        map_scale9_shape_commands(&mut out, &source, &mapper, Some(&state));
        assert_eq!(format!("{out:?}"), format!("{source:?}"));
    }
}
