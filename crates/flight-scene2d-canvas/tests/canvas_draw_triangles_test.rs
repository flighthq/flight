use flight_scene2d_canvas::*;
use flight_shape::contract::{
    TriangleCulling, append_shape_begin_fill, append_shape_begin_texture_fill,
    append_shape_draw_triangles, append_shape_end_fill, append_shape_line_to, append_shape_move_to,
    append_shape_rectangle,
};
use flight_texture::{TextureFilter, TextureUvTransform};

use crate::support::*;

// A render state with the vector commands and the opt-in triangle command registered.
fn triangle_state() -> flight_render::BaseRenderState {
    let mut state = create_test_render_state();
    register_canvas_shape_commands(&mut state, &create_canvas_texture_shape_commands());
    register_canvas_shape_commands(&mut state, &[canvas_draw_triangles()]);
    return state;
}

// Every pixel of the test canvas, straight RGBA rows.
fn read_test_pixels(canvas: &TestCanvas, width: u32, height: u32) -> Vec<[u8; 4]> {
    let mut out = Vec::new();
    for y in 0..height {
        for x in 0..width {
            out.push(get_test_pixel(canvas, x, y));
        }
    }
    return out;
}

const CLOCKWISE: [f64; 6] = [0.0, 0.0, 20.0, 0.0, 0.0, 20.0];
const COUNTER_CLOCKWISE: [f64; 6] = [0.0, 0.0, 0.0, 20.0, 20.0, 0.0];

mod canvas_draw_triangles {
    use super::*;

    #[test]
    fn composites_overlapping_opposite_windings_as_separate_fills() {
        let canvas = create_test_canvas(20.0, 20.0);
        let mut state = triangle_state();
        let shape = create_test_shape();
        append_shape_begin_fill(&shape, 0xff0000ff, Some(0.5));
        let mut both = CLOCKWISE.to_vec();
        both.extend(COUNTER_CLOCKWISE);
        append_shape_draw_triangles(&shape, &both, None, None, None);
        render_test_shape(&canvas, &mut state, &shape);
        // Two half-alpha fills over each other: 1 - 0.5 * 0.5 = 0.75. One nonzero path would give 0.5,
        // and opposite windings summed as one path would cancel into a hole.
        let pixel = get_test_pixel(&canvas, 3, 3);
        assert_eq!(pixel[0], 255);
        assert!(pixel[3].abs_diff(191) <= 1, "{pixel:?}");
    }

    #[test]
    fn culls_by_winding() {
        let canvas = create_test_canvas(20.0, 20.0);
        let mut state = triangle_state();
        let shape = create_test_shape();
        append_shape_begin_fill(&shape, 0xff0000ff, Some(0.5));
        let mut both = CLOCKWISE.to_vec();
        both.extend(COUNTER_CLOCKWISE);
        append_shape_draw_triangles(&shape, &both, None, None, Some(TriangleCulling::Positive));
        render_test_shape(&canvas, &mut state, &shape);
        assert!(get_test_pixel(&canvas, 3, 3)[3].abs_diff(128) <= 1);
    }

    #[test]
    fn leaves_a_following_rectangle_on_the_caller_fill_as_its_own_fill() {
        let canvas = create_test_canvas(20.0, 20.0);
        let mut state = triangle_state();
        let shape = create_test_shape();
        append_shape_begin_fill(&shape, 0x00ff00ff, Some(0.5));
        append_shape_draw_triangles(&shape, &[0.0, 0.0, 10.0, 0.0, 0.0, 10.0], None, None, None);
        // Overlaps the triangle: as a separate fill it composites over it rather than merging.
        append_shape_rectangle(&shape, 0.0, 0.0, 4.0, 4.0);
        append_shape_end_fill(&shape);
        render_test_shape(&canvas, &mut state, &shape);
        assert!(get_test_pixel(&canvas, 1, 1)[3].abs_diff(191) <= 1);
        assert!(get_test_pixel(&canvas, 6, 1)[3].abs_diff(128) <= 1);
        assert_eq!(get_test_pixel(&canvas, 15, 15)[3], 0);
    }

    #[test]
    fn draws_nothing_for_triangles_until_registered() {
        let canvas = create_test_canvas(20.0, 20.0);
        let mut state = create_test_render_state();
        let shape = create_test_shape();
        append_shape_begin_fill(&shape, 0xff0000ff, Some(1.0));
        append_shape_draw_triangles(&shape, &CLOCKWISE, None, None, None);
        render_test_shape(&canvas, &mut state, &shape);
        assert_eq!(get_test_pixel(&canvas, 3, 3), [0, 0, 0, 0]);
    }

    #[test]
    fn matches_an_ordinary_texture_fill_with_the_same_matrix() {
        let triangles_canvas = create_test_canvas(8.0, 8.0);
        let ordinary_canvas = create_test_canvas(8.0, 8.0);
        let texture =
            create_test_image_texture(&triangles_canvas, 2, 1, &[255, 0, 0, 255, 0, 0, 255, 255]);
        texture
            .write()
            .unwrap()
            .texture_fields_mut()
            .sampler
            .mag_filter = TextureFilter::Nearest;
        for canvas in [&triangles_canvas, &ordinary_canvas] {
            flight_scene2d_canvas::register_canvas_image_texture_resolver(&canvas.resolvers);
        }

        let mut state = triangle_state();
        let triangles = create_test_shape();
        append_shape_begin_texture_fill(&triangles, &texture, None);
        // UV (0..1, 0..1) of the 2x1 texture onto an 8x8 triangle: texture pixels scale by 4 and 8.
        append_shape_draw_triangles(
            &triangles,
            &[0.0, 0.0, 8.0, 0.0, 0.0, 8.0],
            None,
            Some(&[0.0, 0.0, 1.0, 0.0, 0.0, 1.0]),
            None,
        );
        render_test_shape(&triangles_canvas, &mut state, &triangles);

        let ordinary = create_test_shape();
        let scale = flight_geometry::create_matrix(4.0, 0.0, 0.0, 8.0, 0.0, 0.0);
        append_shape_begin_texture_fill(&ordinary, &texture, Some(&scale));
        append_shape_move_to(&ordinary, 0.0, 0.0);
        append_shape_line_to(&ordinary, 8.0, 0.0);
        append_shape_line_to(&ordinary, 0.0, 8.0);
        append_shape_line_to(&ordinary, 0.0, 0.0);
        append_shape_end_fill(&ordinary);
        render_test_shape(&ordinary_canvas, &mut state, &ordinary);

        assert_eq!(
            read_test_pixels(&triangles_canvas, 8, 8),
            read_test_pixels(&ordinary_canvas, 8, 8)
        );
        assert_eq!(get_test_pixel(&triangles_canvas, 1, 1), [255, 0, 0, 255]);
        assert_eq!(get_test_pixel(&triangles_canvas, 5, 1), [0, 0, 255, 255]);
    }

    // Evidence, not a gate: a 2x2 grid of quads, each split into two triangles, drawn opaque. Each
    // triangle is antialiased on its own, so pixels on shared edges can fall short of full coverage.
    // The run prints the shared-edge coverage it measured; the assertion only checks the grid drew.
    #[test]
    fn records_shared_edge_coverage_on_a_two_by_two_grid() {
        let canvas = create_test_canvas(16.0, 16.0);
        let mut state = triangle_state();
        let shape = create_test_shape();
        append_shape_begin_fill(&shape, 0xffffffff, Some(1.0));
        let mut vertices = Vec::new();
        for y in 0..3 {
            for x in 0..3 {
                vertices.extend([f64::from(x) * 8.0, f64::from(y) * 8.0]);
            }
        }
        let mut indices = Vec::new();
        for cell_y in 0..2 {
            for cell_x in 0..2 {
                let corner = f64::from(cell_y * 3 + cell_x);
                indices.extend([
                    corner,
                    corner + 1.0,
                    corner + 4.0,
                    corner,
                    corner + 4.0,
                    corner + 3.0,
                ]);
            }
        }
        append_shape_draw_triangles(&shape, &vertices, Some(&indices), None, None);
        render_test_shape(&canvas, &mut state, &shape);

        let pixels = read_test_pixels(&canvas, 16, 16);
        let interior = pixels.iter().filter(|pixel| pixel[3] == 255).count();
        let short: Vec<(u32, u32, u8)> = (0..16)
            .flat_map(|y| (0..16).map(move |x| (x, y)))
            .filter_map(|(x, y)| {
                let alpha = pixels[(y * 16 + x) as usize][3];
                (alpha < 255).then_some((x, y, alpha))
            })
            .collect();
        println!(
            "2x2 grid canvas evidence: {interior}/256 pixels fully covered, shared-edge shortfalls {short:?}"
        );
        assert!(interior > 200, "{interior}");
    }
}
