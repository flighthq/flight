//! flight-compiler: target-native

use std::sync::Arc;

use flight_geometry::{Matrix, create_rectangle};
use flight_shape::contract::*;

use crate::support::*;

// Clockwise (positive signed area in y-down local space) and its counter-clockwise mirror.
const CLOCKWISE: [f64; 6] = [0.0, 0.0, 10.0, 0.0, 0.0, 10.0];
const COUNTER_CLOCKWISE: [f64; 6] = [0.0, 0.0, 0.0, 10.0, 10.0, 0.0];

fn red() -> Vec<ShapeCommandToken> {
    return vec![
        string("beginFill"),
        number(1.0),
        number(f64::from(0xff000080u32)),
    ];
}

fn triangles(
    vertices: &[f64],
    indices: Option<&[f64]>,
    uvt: Option<&[f64]>,
    culling: &str,
) -> Vec<ShapeCommandToken> {
    return vec![
        string("drawTriangles"),
        number(4.0),
        numbers(vertices),
        indices.map_or(null_token(), numbers),
        uvt.map_or(null_token(), numbers),
        string(culling),
    ];
}

// The closed three-point path one surviving triangle reads as.
fn path(points: [f64; 6]) -> Vec<ShapeCommandToken> {
    let [x0, y0, x1, y1, x2, y2] = points;
    let mut out = Vec::new();
    for (key, x, y) in [
        ("moveTo", x0, y0),
        ("lineTo", x1, y1),
        ("lineTo", x2, y2),
        ("lineTo", x0, y0),
    ] {
        out.extend([string(key), number(2.0), number(x), number(y)]);
    }
    return out;
}

fn join(parts: &[Vec<ShapeCommandToken>]) -> Vec<ShapeCommandToken> {
    return parts.concat();
}

fn expand(stream: &[ShapeCommandToken]) -> Vec<ShapeCommandToken> {
    let mut out = Vec::new();
    expand_shape_draw_triangles_commands(&mut out, stream);
    return out;
}

fn same(actual: &[ShapeCommandToken], expected: &[ShapeCommandToken]) {
    assert_eq!(format!("{actual:?}"), format!("{expected:?}"));
}

fn texture_fill(
    texture: &flight_entity::Ref<flight_texture::contract::Texture>,
    matrix: Option<Matrix>,
) -> Vec<ShapeCommandToken> {
    return vec![
        string("beginTextureFill"),
        number(2.0),
        ShapeCommandToken::Texture(texture.clone()),
        matrix.map_or(null_token(), ShapeCommandToken::Matrix),
    ];
}

mod expand_shape_draw_triangles {
    use super::*;

    #[test]
    fn opens_the_active_fill_for_each_triangle_then_once_more() {
        let mut vertices = CLOCKWISE.to_vec();
        vertices.extend([20.0, 0.0, 30.0, 0.0, 20.0, 10.0]);
        let fill = red();
        let arguments = fill.len() + 2;
        let stream = join(&[fill, triangles(&vertices, None, None, "none")]);
        let mut out = Vec::new();
        expand_shape_draw_triangles(&mut out, &stream, arguments);
        same(
            &out,
            &join(&[
                red(),
                path(CLOCKWISE),
                red(),
                path([20.0, 0.0, 30.0, 0.0, 20.0, 10.0]),
                red(),
            ]),
        );
    }

    #[test]
    fn reads_index_triples_and_draws_bare_paths_with_no_fill() {
        let vertices = [0.0, 0.0, 10.0, 0.0, 10.0, 10.0, 0.0, 10.0];
        let indices = [0.0, 1.0, 2.0, 0.0, 2.0, 3.0, 1.0];
        let stream = join(&[
            vec![string("endFill"), number(0.0)],
            triangles(&vertices, Some(&indices), None, "none"),
        ]);
        let mut out = Vec::new();
        expand_shape_draw_triangles(&mut out, &stream, 4);
        same(
            &out,
            &join(&[
                path([0.0, 0.0, 10.0, 0.0, 10.0, 10.0]),
                path([0.0, 0.0, 10.0, 10.0, 0.0, 10.0]),
            ]),
        );
    }
}

mod expand_shape_draw_triangles_commands {
    use super::*;

    #[test]
    fn keeps_overlapping_and_opposite_winding_triangles_as_separate_clockwise_fills() {
        let mut both = CLOCKWISE.to_vec();
        both.extend(COUNTER_CLOCKWISE);
        same(
            &expand(&join(&[red(), triangles(&both, None, None, "none")])),
            &join(&[red(), red(), path(CLOCKWISE), red(), path(CLOCKWISE), red()]),
        );
    }

    #[test]
    fn culls_each_winding_for_its_mode() {
        let mut both = CLOCKWISE.to_vec();
        both.extend(COUNTER_CLOCKWISE);
        let kept = join(&[red(), red(), path(CLOCKWISE), red()]);
        same(
            &expand(&join(&[red(), triangles(&both, None, None, "positive")])),
            &kept,
        );
        same(
            &expand(&join(&[red(), triangles(&both, None, None, "negative")])),
            &kept,
        );
        same(
            &expand(&join(&[
                red(),
                triangles(&CLOCKWISE, None, None, "positive"),
            ])),
            &join(&[red(), red()]),
        );
        same(
            &expand(&join(&[
                red(),
                triangles(&COUNTER_CLOCKWISE, None, None, "negative"),
            ])),
            &join(&[red(), red()]),
        );
        same(
            &expand(&join(&[
                red(),
                triangles(&CLOCKWISE, Some(&[0.0, 2.0, 1.0]), None, "positive"),
            ])),
            &kept,
        );
    }

    #[test]
    fn drops_zero_area_non_finite_out_of_range_and_partial_triangles() {
        let vertices = [0.0, 0.0, 5.0, 5.0, 10.0, 10.0, 0.0, 10.0, f64::NAN, 0.0];
        let indices = [
            0.0, 1.0, 2.0, 0.0, 0.0, 3.0, 0.0, 3.0, 4.0, 0.0, 3.0, 9.0, -1.0, 0.0, 3.0, 0.0, 3.0,
            1.5, 0.0,
        ];
        same(
            &expand(&join(&[
                red(),
                triangles(&vertices, Some(&indices), None, "none"),
            ])),
            &join(&[red(), red()]),
        );
    }

    #[test]
    fn leaves_a_following_rectangle_on_the_caller_fill() {
        let rectangle = vec![
            string("drawRectangle"),
            number(4.0),
            number(20.0),
            number(20.0),
            number(5.0),
            number(5.0),
        ];
        same(
            &expand(&join(&[
                red(),
                triangles(&CLOCKWISE, None, None, "none"),
                rectangle.clone(),
            ])),
            &join(&[red(), red(), path(CLOCKWISE), red(), rectangle]),
        );
    }

    #[test]
    fn matches_an_ordinary_texture_fill_with_the_same_matrix() {
        let texture = sized_texture(100, 50);
        let fill = texture_fill(&texture, None);
        // UV (0.5, 0.5) of a 100x50 texture spans 50x25 texture pixels onto a 50x25 triangle: the identity.
        let ordinary = join(&[
            fill.clone(),
            texture_fill(&texture, Some(matrix(1.0, 0.0, 0.0, 1.0, 0.0, 0.0))),
            path([0.0, 0.0, 50.0, 0.0, 0.0, 25.0]),
            fill.clone(),
        ]);
        let uv = [0.0, 0.0, 0.5, 0.0, 0.0, 0.5];
        same(
            &expand(&join(&[
                fill.clone(),
                triangles(&[0.0, 0.0, 50.0, 0.0, 0.0, 25.0], None, Some(&uv), "none"),
            ])),
            &ordinary,
        );
        let uvt = [0.0, 0.0, 9.0, 0.5, 0.0, 9.0, 0.0, 0.5, 9.0];
        same(
            &expand(&join(&[
                fill.clone(),
                triangles(&[0.0, 0.0, 50.0, 0.0, 0.0, 25.0], None, Some(&uvt), "none"),
            ])),
            &ordinary,
        );
        let reordered = [0.0, 0.0, 0.0, 0.5, 0.5, 0.0];
        same(
            &expand(&join(&[
                fill.clone(),
                triangles(
                    &[0.0, 0.0, 0.0, 25.0, 50.0, 0.0],
                    None,
                    Some(&reordered),
                    "none",
                ),
            ])),
            &ordinary,
        );
    }

    #[test]
    fn maps_uvs_onto_corners_and_drops_textured_triangles_without_area() {
        let texture = sized_texture(100, 50);
        let original = matrix(2.0, 0.0, 0.0, 2.0, 5.0, 5.0);
        let fill = texture_fill(&texture, Some(original));
        let uv = [0.0, 0.0, 1.0, 0.0, 0.0, 1.0];
        let out = expand(&join(&[
            fill.clone(),
            triangles(
                &[10.0, 20.0, 60.0, 20.0, 10.0, 45.0],
                None,
                Some(&uv),
                "none",
            ),
        ]));
        let ShapeCommandToken::Matrix(mapped) = &out[7] else {
            panic!("{:?}", out[7])
        };
        let at = |x: f64, y: f64| {
            (
                mapped.a * x + mapped.c * y + mapped.tx,
                mapped.b * x + mapped.d * y + mapped.ty,
            )
        };
        assert_eq!(at(0.0, 0.0), (10.0, 20.0));
        assert_eq!(at(100.0, 0.0), (60.0, 20.0));
        assert_eq!(at(0.0, 50.0), (10.0, 45.0));
        same(&out[24..], &fill);

        let flat = [0.0, 0.0, 0.5, 0.5, 1.0, 1.0];
        same(
            &expand(&join(&[
                fill.clone(),
                triangles(&CLOCKWISE, None, Some(&flat), "none"),
            ])),
            &join(&[fill.clone(), fill.clone()]),
        );
        let unbound = texture_fill(&crate::support::texture(), None);
        same(
            &expand(&join(&[
                unbound.clone(),
                triangles(&CLOCKWISE, None, Some(&uv), "none"),
            ])),
            &join(&[unbound.clone(), unbound]),
        );
    }

    #[test]
    fn fills_with_the_active_fill_when_uvs_come_without_a_texture_fill() {
        let uv = [0.0, 0.0, 1.0, 0.0, 0.0, 1.0];
        same(
            &expand(&join(&[
                red(),
                triangles(&CLOCKWISE, None, Some(&uv), "none"),
            ])),
            &join(&[red(), red(), path(CLOCKWISE), red()]),
        );
    }

    #[test]
    fn hands_fill_region_resolution_one_region_per_triangle() {
        let mut both = CLOCKWISE.to_vec();
        both.extend(COUNTER_CLOCKWISE);
        let condensed = join(&[red(), triangles(&both, None, None, "none")]);
        assert!(get_shape_fill_regions(&condensed).is_none());
        let regions = get_shape_fill_regions(&expand(&condensed)).unwrap();
        assert_eq!(regions.len(), 2);
        assert!(regions.iter().all(|region| region.color == 0xff000080));
    }
}

mod map_scale9_shape_draw_triangles {
    use super::*;

    #[test]
    fn remaps_vertices_and_keeps_indices_and_uvs() {
        let mut out = triangles(
            &[1.0, 2.0, 3.0, 4.0, 5.0, 6.0],
            Some(&[0.0, 1.0, 2.0]),
            Some(&[0.0, 0.0, 1.0, 0.0, 0.0, 1.0]),
            "none",
        );
        let mapper = ShapeScale9Mapper {
            map_x: Arc::new(|x| x * 10.0),
            map_y: Arc::new(|y| y + 1.0),
            grid: None,
        };
        map_scale9_shape_draw_triangles(&mut out, 2, &mapper);
        same(
            &out,
            &triangles(
                &[10.0, 3.0, 30.0, 5.0, 50.0, 7.0],
                Some(&[0.0, 1.0, 2.0]),
                Some(&[0.0, 0.0, 1.0, 0.0, 0.0, 1.0]),
                "none",
            ),
        );
    }
}

mod register_shape_draw_triangles {
    use super::*;

    #[test]
    fn registers_the_bounds_and_the_nine_slice_remap() {
        let shape = shape();
        let state = shape.read().unwrap().data.bounds_state.clone();
        register_shape_draw_triangles(&state);
        assert!(get_shape_bounds_command(&state, "drawTriangles").is_some());
        let source = triangles(&[1.0, 1.0, 2.0, 1.0, 1.0, 2.0], None, None, "none");
        let mapper = ShapeScale9Mapper {
            map_x: Arc::new(|x| x * 2.0),
            map_y: Arc::new(|y| y * 2.0),
            grid: None,
        };
        let mut out = Vec::new();
        map_scale9_shape_commands(&mut out, &source, &mapper, Some(&state));
        same(&out[2..3], &[numbers(&[2.0, 2.0, 4.0, 2.0, 2.0, 4.0])]);
    }
}

mod shape_bounds_draw_triangles {
    use super::*;

    #[test]
    fn traces_each_surviving_triangle_as_a_closed_path() {
        let shape = shape();
        let state = shape.read().unwrap().data.bounds_state.clone();
        register_default_shape_bounds_commands(&state);
        register_shape_bounds_command(
            &state,
            ShapeBoundsCommand {
                fill_bounds: Some(Arc::new(|context, command| {
                    shape_bounds_draw_triangles(context, command)
                })),
                key: "drawTriangles".to_string(),
                stroke_bounds: None,
            },
        );
        append_shape_draw_triangles(&shape, &[0.0, 0.0, 10.0, 0.0, 0.0, 20.0], None, None, None);
        let mut bounds = create_rectangle(0.0, 0.0, 0.0, 0.0);
        assert!(compute_shape_bounds_rectangle(
            &mut bounds,
            &*shape.read().unwrap(),
            Some(ShapeBoundsMode::Fill)
        ));
        assert_eq!((bounds.width, bounds.height), (10.0, 20.0));
    }
}

mod shape_draw_triangles_bounds_command {
    use super::*;

    #[test]
    fn traces_triangles_in_fill_and_stroke_modes() {
        let command = shape_draw_triangles_bounds_command();
        assert_eq!(command.key, "drawTriangles");
        assert!(command.fill_bounds.is_some() && command.stroke_bounds.is_some());
    }

    #[test]
    fn bounds_the_surviving_triangles_so_culled_ones_add_nothing() {
        let shape = shape();
        let state = shape.read().unwrap().data.bounds_state.clone();
        register_default_shape_bounds_commands(&state);
        register_shape_draw_triangles(&state);
        append_shape_begin_fill(&shape, 0xff0000ff);
        append_shape_draw_triangles(
            &shape,
            &[
                0.0, 0.0, 10.0, 0.0, 0.0, 10.0, 50.0, 50.0, 50.0, 60.0, 60.0, 50.0,
            ],
            None,
            None,
            Some(TriangleCulling::Negative),
        );
        let mut bounds = create_rectangle(0.0, 0.0, 0.0, 0.0);
        assert!(compute_shape_bounds_rectangle(
            &mut bounds,
            &*shape.read().unwrap(),
            Some(ShapeBoundsMode::Fill)
        ));
        assert_eq!(
            (bounds.x, bounds.y, bounds.width, bounds.height),
            (0.0, 0.0, 10.0, 10.0)
        );
    }
}
