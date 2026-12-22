//! flight-compiler: target-native

use std::sync::Arc;

use flight_geometry::{Matrix, create_rectangle, inverse_matrix, matrix_identity};
use flight_shape::contract::*;

use crate::support::*;

// The same panel laid out at its natural size, so no region stretches.
fn unstretched_mapper() -> ShapeScale9Mapper {
    let bounds = create_rectangle(0., 0., 100., 100.);
    let grid = create_rectangle(20., 20., 60., 60.);
    return create_shape_scale9_mapper_from_grid(&bounds, &grid, 1., 1.).unwrap();
}

// A 100 by 100 panel with a 20-unit border, laid out four times wider and twice as tall.
fn panel_mapper() -> ShapeScale9Mapper {
    let bounds = create_rectangle(0., 0., 100., 100.);
    let grid = create_rectangle(20., 20., 60., 60.);
    return create_shape_scale9_mapper_from_grid(&bounds, &grid, 4., 2.).unwrap();
}

fn gradient_fill(paint: &Matrix) -> Vec<(&'static str, Vec<ShapeCommandToken>)> {
    return vec![(
        "beginGradientFill",
        vec![
            string("linear"),
            numbers(&[255.0, 4294967295.0]),
            numbers(&[0.0, 255.0]),
            ShapeCommandToken::Matrix(paint.clone()),
            string("pad"),
            string("rgb"),
            number(0.0),
        ],
    )];
}

fn gradient_outline(paint: &Matrix) -> Vec<ShapeCommandToken> {
    return gradient_outline_of(paint, "linear");
}

fn gradient_outline_of(paint: &Matrix, gradient_type: &str) -> Vec<ShapeCommandToken> {
    return gradient_outline_scaled(paint, gradient_type, "normal");
}

fn gradient_outline_scaled(
    paint: &Matrix,
    gradient_type: &str,
    scale_mode: &str,
) -> Vec<ShapeCommandToken> {
    return stream(&[
        (
            "lineGradientStyle",
            vec![
                number(3.0),
                string(gradient_type),
                numbers(&[255.0, 4294967295.0]),
                numbers(&[0.0, 255.0]),
                ShapeCommandToken::Matrix(paint.clone()),
                string("pad"),
                string("rgb"),
                number(0.0),
                ShapeCommandToken::Boolean(false),
                string(scale_mode),
                string("none"),
                string("miter"),
                number(3.0),
            ],
        ),
        (
            "drawRectangle",
            vec![number(0.), number(0.), number(100.), number(100.)],
        ),
    ]);
}

fn gradient_panel(paint: &Matrix) -> Vec<ShapeCommandToken> {
    let mut parts = gradient_fill(paint);
    parts.push((
        "drawRectangle",
        vec![number(0.), number(0.), number(100.), number(100.)],
    ));
    parts.push(("endFill", vec![]));
    return stream(&parts);
}

// Each command as (key, first token index of its arguments).
fn commands_of(tokens: &[ShapeCommandToken]) -> Vec<(String, usize)> {
    let mut out = Vec::new();
    let mut index = 0;
    while index + 1 < tokens.len() {
        out.push((tokens[index].as_str().unwrap().to_string(), index + 2));
        index += 2 + tokens[index + 1].as_number().unwrap() as usize;
    }
    return out;
}

fn keys_of(tokens: &[ShapeCommandToken]) -> Vec<String> {
    return commands_of(tokens)
        .into_iter()
        .map(|(key, _)| key)
        .collect();
}

fn map(
    source: &[ShapeCommandToken],
    mapper: &ShapeScale9Mapper,
    state: &ShapeBoundsStateRef,
) -> Vec<ShapeCommandToken> {
    let mut out = Vec::new();
    map_scale9_shape_commands(&mut out, source, mapper, Some(state));
    return out;
}

fn matrix_at(tokens: &[ShapeCommandToken], index: usize) -> Matrix {
    let ShapeCommandToken::Matrix(matrix) = &tokens[index] else {
        panic!("expected a matrix at {index}");
    };
    return matrix.clone();
}

// The source coordinate a monotonic mapper sends to `value`.
fn unmap(map: &Scale9Mapper, value: f64) -> f64 {
    let (mut low, mut high) = (-1000.0, 1000.0);
    for _ in 0..200 {
        let middle = (low + high) / 2.0;
        if (map)(middle) < value {
            low = middle;
        } else {
            high = middle;
        }
    }
    return (low + high) / 2.0;
}

fn paint_space(paint: &Matrix, x: f64, y: f64) -> (f64, f64) {
    let mut inverse = matrix_identity();
    assert!(inverse_matrix(&mut inverse, paint));
    return (
        inverse.a * x + inverse.c * y + inverse.tx,
        inverse.b * x + inverse.d * y + inverse.ty,
    );
}

mod explain_scale9_shape_paint {
    use super::*;

    #[test]
    fn names_unregistered_paint_and_a_missing_split() {
        let state = create_shape_bounds_state();
        let explanation =
            explain_scale9_shape_paint(&gradient_panel(&identity()), &panel_mapper(), &state);
        assert!(!explanation.complete);
        assert!(explanation.missing_split);
        assert!(!explanation.missing_grid);
        assert_eq!(explanation.unmapped_paint_keys, ["beginGradientFill"]);
        assert!(explanation.refused_paint_keys.is_empty());
    }

    #[test]
    fn refuses_a_stretched_radial_stroke_at_any_line_scale_mode_but_normal() {
        let state = create_shape_bounds_state();
        register_scale9_shape_paint_commands(&state);
        let paint = matrix(0.05, 0.0, 0.0, 0.05, 40.0, 60.0);
        let explain = |gradient_type: &str, scale_mode: &str, mapper: &ShapeScale9Mapper| {
            let source = gradient_outline_scaled(&paint, gradient_type, scale_mode);
            return explain_scale9_shape_paint(&source, mapper, &state);
        };
        for scale_mode in ["none", "horizontal", "vertical"] {
            let explanation = explain("radial", scale_mode, &panel_mapper());
            assert_eq!(explanation.refused_paint_keys, ["lineGradientStyle"]);
            assert!(!explanation.complete);
        }
        assert!(explain("radial", "normal", &panel_mapper()).complete);
        assert!(explain("linear", "none", &panel_mapper()).complete);
        assert!(explain("radial", "none", &unstretched_mapper()).complete);
    }

    #[test]
    fn is_complete_once_registered_and_reports_a_mapper_without_a_grid() {
        let state = create_shape_bounds_state();
        register_scale9_shape_paint_commands(&state);
        let source = gradient_panel(&identity());
        assert!(explain_scale9_shape_paint(&source, &panel_mapper(), &state).complete);
        let gridless = ShapeScale9Mapper {
            grid: None,
            ..panel_mapper()
        };
        let explanation = explain_scale9_shape_paint(&source, &gridless, &state);
        assert!(explanation.missing_grid && !explanation.complete);
    }

    #[test]
    fn ignores_solid_paint() {
        let state = create_shape_bounds_state();
        let source = stream(&[
            ("beginFill", vec![number(255.0)]),
            ("lineStyle", vec![number(2.0), number(255.0)]),
            ("lineTo", vec![number(10.0), number(10.0)]),
        ]);
        assert!(explain_scale9_shape_paint(&source, &panel_mapper(), &state).complete);
    }
}

mod map_scale9_shape_commands_with_paint {
    use super::*;

    #[test]
    fn splits_a_gradient_fill_into_nine_regions_whose_paint_matches_the_natural_layout() {
        let state = create_shape_bounds_state();
        register_scale9_shape_paint_commands(&state);
        let paint = matrix(0.05, 0.02, -0.01, 0.04, 50.0, 40.0);
        let mapper = panel_mapper();
        let out = map(&gradient_panel(&paint), &mapper, &state);
        let commands = commands_of(&out);
        let fills: Vec<_> = commands
            .iter()
            .filter(|(key, _)| key == "beginGradientFill")
            .collect();
        assert_eq!(fills.len(), 9);
        // Every point of each piece reads the gradient where its unsliced point did.
        for window in commands.windows(2) {
            let [(key, paint_at), (next, path_at)] = window else {
                continue;
            };
            if key != "beginGradientFill" {
                continue;
            }
            assert_eq!(next, "drawPath");
            let region_paint = matrix_at(&out, paint_at + 3);
            let data = out[path_at + 1].as_numbers().unwrap().clone();
            for pair in data.chunks_exact(2) {
                let (x, y) = (unmap(&mapper.map_x, pair[0]), unmap(&mapper.map_y, pair[1]));
                let natural = paint_space(&paint, x, y);
                let sliced = paint_space(&region_paint, pair[0], pair[1]);
                assert!((natural.0 - sliced.0).abs() < 1e-6 && (natural.1 - sliced.1).abs() < 1e-6);
            }
        }
    }

    #[test]
    fn maps_each_piece_through_the_grid_and_covers_the_whole_panel() {
        let state = create_shape_bounds_state();
        register_scale9_shape_paint_commands(&state);
        let out = map(&gradient_panel(&identity()), &panel_mapper(), &state);
        let mut area = 0.0;
        for (key, at) in commands_of(&out) {
            if key != "drawPath" {
                continue;
            }
            let data = out[at + 1].as_numbers().unwrap().clone();
            let points: Vec<_> = data.chunks_exact(2).map(|p| (p[0], p[1])).collect();
            for (i, point) in points.iter().enumerate() {
                let next = points[(i + 1) % points.len()];
                area += point.0 * next.1 - next.0 * point.1;
            }
        }
        assert!((area.abs() / 2.0 - 400.0 * 200.0).abs() < 1e-6);
    }

    #[test]
    fn leaves_paint_whole_without_registration_and_with_a_gridless_mapper() {
        let source = gradient_panel(&identity());
        let unregistered = map(&source, &panel_mapper(), &create_shape_bounds_state());
        assert_eq!(
            keys_of(&unregistered),
            ["beginGradientFill", "drawRectangle", "endFill"]
        );
        let state = create_shape_bounds_state();
        register_scale9_shape_paint_commands(&state);
        let gridless = ShapeScale9Mapper {
            grid: None,
            ..panel_mapper()
        };
        assert_eq!(
            keys_of(&map(&source, &gridless, &state)),
            keys_of(&unregistered)
        );
    }

    #[test]
    fn maps_a_solid_fill_identically_with_or_without_paint_handlers() {
        let source = stream(&[
            ("beginFill", vec![number(4278190335.0)]),
            (
                "drawRectangle",
                vec![number(0.), number(0.), number(100.), number(100.)],
            ),
            ("endFill", vec![]),
            ("lineStyle", vec![number(2.0), number(255.0)]),
            ("moveTo", vec![number(10.), number(10.)]),
            ("lineTo", vec![number(90.), number(90.)]),
        ]);
        let state = create_shape_bounds_state();
        let plain = format!("{:?}", map(&source, &panel_mapper(), &state));
        register_scale9_shape_paint_commands(&state);
        assert_eq!(
            format!("{:?}", map(&source, &panel_mapper(), &state)),
            plain
        );
    }

    #[test]
    fn cuts_a_gradient_stroke_at_the_grid_into_the_regions_its_outline_crosses() {
        let state = create_shape_bounds_state();
        register_scale9_shape_paint_commands(&state);
        let paint = matrix(0.05, 0.02, -0.01, 0.04, 50.0, 40.0);
        let mapper = panel_mapper();
        let out = map(&gradient_outline(&paint), &mapper, &state);
        let commands = commands_of(&out);
        let strokes = commands
            .iter()
            .filter(|(key, _)| key == "lineGradientStyle")
            .count();
        // The authored style, eight region copies (the outline never enters the centre), the restore.
        assert_eq!(strokes, 10);
        for window in commands.windows(2) {
            let [(key, paint_at), (next, path_at)] = window else {
                continue;
            };
            if key != "lineGradientStyle" || next != "drawPath" {
                continue;
            }
            assert_eq!(out[*paint_at].as_number(), Some(3.0));
            let region_paint = matrix_at(&out, paint_at + 4);
            let data = out[path_at + 1].as_numbers().unwrap().clone();
            for pair in data.chunks_exact(2) {
                let (x, y) = (unmap(&mapper.map_x, pair[0]), unmap(&mapper.map_y, pair[1]));
                let natural = paint_space(&paint, x, y);
                let sliced = paint_space(&region_paint, pair[0], pair[1]);
                assert!((natural.0 - sliced.0).abs() < 1e-6 && (natural.1 - sliced.1).abs() < 1e-6);
            }
        }
    }

    #[test]
    fn fills_a_radial_stroke_outline_region_by_region_when_the_region_paint_stretches_unevenly() {
        let state = create_shape_bounds_state();
        register_scale9_shape_paint_commands(&state);
        let paint = matrix(0.05, 0.0, 0.0, 0.05, 40.0, 60.0);
        let mapper = panel_mapper();
        let out = map(&gradient_outline_of(&paint, "radial"), &mapper, &state);
        let commands = commands_of(&out);
        let count = |name: &str| commands.iter().filter(|(key, _)| key == name).count();
        // Only the authored style and its restore remain strokes; the eight border regions fill
        // instead, and the centre, inside the ring's hole, draws nothing.
        assert_eq!(count("lineGradientStyle"), 2);
        assert_eq!(count("beginGradientFill"), 8);
        for window in commands.windows(2) {
            let [(key, paint_at), (next, path_at)] = window else {
                continue;
            };
            if key != "beginGradientFill" || next != "drawPath" {
                continue;
            }
            assert_eq!(out[*paint_at].as_str(), Some("radial"));
            let region_paint = matrix_at(&out, paint_at + 3);
            let data = out[path_at + 1].as_numbers().unwrap().clone();
            for pair in data.chunks_exact(2) {
                // Every outline point lies within half the thickness of the laid-out 400 by 200
                // rectangle, unless it sits on a cut where its region ends.
                let edge = pair[0]
                    .abs()
                    .min((pair[0] - 400.0).abs())
                    .min(pair[1].abs())
                    .min((pair[1] - 200.0).abs());
                let on_cut = [20.0, 380.0].contains(&pair[0]) || [20.0, 180.0].contains(&pair[1]);
                assert!(
                    on_cut || edge <= 1.5 + 1e-9,
                    "outline point {pair:?} leaves the band"
                );
                let (x, y) = (unmap(&mapper.map_x, pair[0]), unmap(&mapper.map_y, pair[1]));
                let natural = paint_space(&paint, x, y);
                let sliced = paint_space(&region_paint, pair[0], pair[1]);
                assert!((natural.0 - sliced.0).abs() < 1e-6 && (natural.1 - sliced.1).abs() < 1e-6);
            }
        }
    }

    #[test]
    fn leaves_a_refused_radial_stroke_out_and_still_fills_under_it() {
        let state = create_shape_bounds_state();
        register_scale9_shape_paint_commands(&state);
        let paint = matrix(0.05, 0.0, 0.0, 0.05, 40.0, 60.0);
        let mut source = stream(&[("beginFill", vec![number(4294967295.0)])]);
        source.extend(gradient_outline_scaled(&paint, "radial", "none"));
        source.extend(stream(&[("endFill", vec![])]));
        let keys = keys_of(&map(&source, &panel_mapper(), &state));
        // The authored style and its restore remain; no region strokes or fills the refused stroke.
        assert_eq!(
            keys.iter()
                .filter(|key| *key == "lineGradientStyle")
                .count(),
            2
        );
        assert!(
            !keys
                .iter()
                .any(|key| key == "beginGradientFill" || key == "drawPath")
        );
        let rectangle = keys.iter().position(|key| key == "drawRectangle").unwrap();
        assert_eq!(
            keys[rectangle - 1..rectangle + 2],
            ["endStroke", "drawRectangle", "endFill"]
        );
    }

    #[test]
    fn strokes_a_radial_gradient_under_a_layout_that_does_not_stretch_it() {
        let state = create_shape_bounds_state();
        register_scale9_shape_paint_commands(&state);
        let mapper = unstretched_mapper();
        let paint = matrix(0.05, 0.0, 0.0, 0.05, 40.0, 60.0);
        let keys = keys_of(&map(
            &gradient_outline_of(&paint, "radial"),
            &mapper,
            &state,
        ));
        assert!(!keys.iter().any(|key| key == "beginGradientFill"));
        assert_eq!(
            keys.iter()
                .filter(|key| *key == "lineGradientStyle")
                .count(),
            10
        );
    }

    #[test]
    fn fills_whole_under_a_gradient_stroke_and_strokes_the_pieces_after() {
        let state = create_shape_bounds_state();
        register_scale9_shape_paint_commands(&state);
        let mut source = stream(&[("beginFill", vec![number(4294967295.0)])]);
        source.extend(gradient_outline(&identity()));
        source.extend(stream(&[("endFill", vec![])]));
        let keys = keys_of(&map(&source, &panel_mapper(), &state));
        let rectangle = keys.iter().position(|key| key == "drawRectangle").unwrap();
        assert_eq!(
            keys[rectangle - 1..rectangle + 2],
            ["endStroke", "drawRectangle", "endFill"]
        );
        assert_eq!(keys.iter().filter(|key| *key == "drawRectangle").count(), 1);
        assert_eq!(
            keys[keys.len() - 4..],
            ["lineGradientStyle", "beginFill", "moveTo", "endFill"]
        );
    }

    #[test]
    fn keeps_the_authored_corner_at_a_closed_outline_start_as_a_join() {
        let state = create_shape_bounds_state();
        register_scale9_shape_paint_commands(&state);
        let out = map(&gradient_outline(&identity()), &panel_mapper(), &state);
        let (_, at) = commands_of(&out)
            .into_iter()
            .find(|(key, at)| key == "drawPath" && out[at + 1].as_numbers().unwrap()[0] == 0.0)
            .unwrap();
        assert_eq!(out[at].as_numbers().unwrap(), &vec![1.0, 2.0, 2.0]);
        assert_eq!(
            out[at + 1].as_numbers().unwrap(),
            &vec![0.0, 20.0, 0.0, 0.0, 20.0, 0.0]
        );
    }

    #[test]
    fn strokes_the_unsplit_geometry_after_the_pieces() {
        let state = create_shape_bounds_state();
        register_scale9_shape_paint_commands(&state);
        let mut parts = vec![("lineStyle", vec![number(2.0), number(255.0)])];
        parts.extend(gradient_fill(&identity()));
        parts.push((
            "drawRectangle",
            vec![number(0.), number(0.), number(100.), number(100.)],
        ));
        parts.push(("endFill", vec![]));
        let keys = keys_of(&map(&stream(&parts), &panel_mapper(), &state));
        let pieces = keys.iter().filter(|key| *key == "drawPath").count();
        assert_eq!(pieces, 9);
        assert_eq!(keys[1], "endStroke");
        let tail: Vec<_> = keys.iter().rev().take(4).rev().cloned().collect();
        assert_eq!(tail, ["lineStyle", "moveTo", "drawRectangle", "endFill"]);
        let stroke_at = keys.iter().rposition(|key| key == "lineStyle").unwrap();
        assert!(keys[2..stroke_at].iter().all(|key| key != "lineStyle"));
    }
}

mod map_scale9_shape_gradient_fill_paint {
    use super::*;

    #[test]
    fn composes_the_region_before_the_gradient_matrix() {
        let mut tokens = gradient_panel(&matrix(2.0, 0.0, 0.0, 3.0, 5.0, 7.0));
        map_scale9_shape_gradient_fill_paint(
            &mut tokens,
            2,
            &matrix(4.0, 0.0, 0.0, 2.0, 10.0, 20.0),
        );
        let composed = matrix_at(&tokens, 5);
        assert_eq!(
            [
                composed.a,
                composed.b,
                composed.c,
                composed.d,
                composed.tx,
                composed.ty
            ],
            [8.0, 0.0, 0.0, 6.0, 30.0, 34.0]
        );
    }

    #[test]
    fn treats_a_missing_matrix_as_the_identity() {
        let mut tokens = gradient_panel(&identity());
        tokens[5] = null_token();
        map_scale9_shape_gradient_fill_paint(
            &mut tokens,
            2,
            &matrix(4.0, 0.0, 0.0, 2.0, 10.0, 20.0),
        );
        let composed = matrix_at(&tokens, 5);
        assert_eq!(
            [composed.a, composed.d, composed.tx, composed.ty],
            [4.0, 2.0, 10.0, 20.0]
        );
    }
}

mod map_scale9_shape_gradient_line_paint {
    use super::*;

    #[test]
    fn composes_the_region_into_the_gradient_stroke_matrix_after_the_thickness() {
        let mut tokens = gradient_outline(&matrix(2.0, 0.0, 0.0, 3.0, 5.0, 7.0));
        map_scale9_shape_gradient_line_paint(
            &mut tokens,
            2,
            &matrix(4.0, 0.0, 0.0, 2.0, 10.0, 20.0),
        );
        let composed = matrix_at(&tokens, 6);
        assert_eq!(
            [composed.a, composed.d, composed.tx, composed.ty],
            [8.0, 6.0, 30.0, 34.0]
        );
        assert_eq!(tokens[2].as_number(), Some(3.0));
    }
}

mod map_scale9_shape_texture_fill_paint {
    use super::*;

    #[test]
    fn composes_the_region_into_the_texture_matrix() {
        let mut tokens = stream(&[(
            "beginTextureFill",
            vec![
                ShapeCommandToken::Texture(texture()),
                ShapeCommandToken::Matrix(matrix(1.0, 0.0, 0.0, 1.0, 3.0, 0.0)),
            ],
        )]);
        map_scale9_shape_texture_fill_paint(
            &mut tokens,
            2,
            &matrix(4.0, 0.0, 0.0, 1.0, -60.0, 0.0),
        );
        let composed = matrix_at(&tokens, 3);
        assert_eq!([composed.a, composed.tx], [4.0, -48.0]);
    }
}

mod map_scale9_shape_texture_line_paint {
    use super::*;

    #[test]
    fn composes_the_region_into_the_texture_stroke_matrix() {
        let mut tokens = stream(&[(
            "lineTextureStyle",
            vec![
                ShapeCommandToken::Texture(texture()),
                ShapeCommandToken::Matrix(matrix(1.0, 0.0, 0.0, 1.0, 3.0, 0.0)),
            ],
        )]);
        map_scale9_shape_texture_line_paint(
            &mut tokens,
            2,
            &matrix(4.0, 0.0, 0.0, 1.0, -60.0, 0.0),
        );
        let composed = matrix_at(&tokens, 3);
        assert_eq!([composed.a, composed.tx], [4.0, -48.0]);
    }
}

mod register_scale9_shape_paint_command {
    use super::*;

    #[test]
    fn runs_a_caller_handler_for_its_own_paint_key() {
        let state = create_shape_bounds_state();
        register_scale9_shape_paint_command(
            &state,
            "vendorFill",
            Arc::new(
                |out: &mut [ShapeCommandToken], at: usize, region: &Matrix| {
                    out[at] = number(region.a);
                },
            ),
        );
        let source = stream(&[
            ("vendorFill", vec![number(0.0)]),
            (
                "drawRectangle",
                vec![number(0.), number(0.), number(100.), number(100.)],
            ),
            ("endFill", vec![]),
        ]);
        let out = map(&source, &panel_mapper(), &state);
        let scales: Vec<f64> = commands_of(&out)
            .into_iter()
            .filter(|(key, _)| key == "vendorFill")
            .map(|(_, at)| out[at].as_number().unwrap())
            .collect();
        assert_eq!(scales.len(), 9);
        assert!(scales.contains(&1.0) && scales.iter().any(|scale| *scale > 1.0));
    }
}

mod register_scale9_shape_paint_commands {
    use super::*;

    #[test]
    fn registers_gradient_and_texture_fills_and_strokes() {
        let state = create_shape_bounds_state();
        register_scale9_shape_paint_commands(&state);
        let source = stream(&[
            ("beginGradientFill", vec![]),
            ("beginTextureFill", vec![]),
            ("lineGradientStyle", vec![]),
            ("lineTextureStyle", vec![]),
        ]);
        let explanation = explain_scale9_shape_paint(&source, &panel_mapper(), &state);
        assert!(explanation.complete, "{explanation:?}");
    }
}

mod split_scale9_shape_paint {
    use super::*;

    #[test]
    fn keeps_the_stream_in_source_coordinates_and_continues_the_pen() {
        let handlers: Vec<(String, Scale9ShapePaintRemap)> = vec![(
            "beginGradientFill".to_string(),
            Arc::new(map_scale9_shape_gradient_fill_paint),
        )];
        let mut parts = gradient_fill(&identity());
        parts.push(("moveTo", vec![number(10.), number(10.)]));
        parts.push(("lineTo", vec![number(90.), number(10.)]));
        parts.push(("lineTo", vec![number(90.), number(90.)]));
        let mut out = stream(&parts);
        split_scale9_shape_paint(&mut out, &panel_mapper(), &handlers);
        let commands = commands_of(&out);
        let (last, at) = commands.last().unwrap();
        assert_eq!(last, "moveTo");
        assert_eq!(
            [out[*at].as_number(), out[at + 1].as_number()],
            [Some(90.0), Some(90.0)]
        );
        for (key, at) in &commands {
            if key == "drawPath" {
                let data = out[at + 1].as_numbers().unwrap();
                assert!(data.iter().all(|value| (10.0..=90.0).contains(value)));
            }
        }
    }
}

mod unregister_scale9_shape_paint_command {
    use super::*;

    #[test]
    fn removes_the_split_with_the_last_handler() {
        let state = create_shape_bounds_state();
        register_scale9_shape_paint_commands(&state);
        unregister_scale9_shape_paint_command(&state, "beginGradientFill");
        let source = gradient_panel(&identity());
        assert_eq!(keys_of(&map(&source, &panel_mapper(), &state)).len(), 3);
        let explanation = explain_scale9_shape_paint(&source, &panel_mapper(), &state);
        assert_eq!(explanation.unmapped_paint_keys, ["beginGradientFill"]);
        assert!(!explanation.missing_split);
        for key in ["beginTextureFill", "lineGradientStyle", "lineTextureStyle"] {
            unregister_scale9_shape_paint_command(&state, key);
        }
        assert!(explain_scale9_shape_paint(&source, &panel_mapper(), &state).missing_split);
    }
}
