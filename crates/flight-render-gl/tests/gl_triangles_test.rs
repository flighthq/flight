//! flight-compiler: target-native

use flight_render::{RenderTriangleCulling, RenderTrianglesLike};
use flight_render_gl::contract::{draw_gl_triangles, ensure_gl_triangles_resources};

use crate::gl_test_helper::{calls_named, calls_with, clear_calls, make_state, snapshot};

// Identity local space over a 200x100 target: x to clip, y flipped (negative determinant).
const MATRIX: [f32; 9] = [0.01, 0.0, 0.0, 0.0, -0.02, 0.0, -1.0, 1.0, 1.0];
const POSITIONS: [f32; 8] = [0.0, 0.0, 10.0, 0.0, 10.0, 10.0, 0.0, 10.0];
const UVS: [f32; 12] = [0.0; 12];
const SQUARE: [u32; 6] = [0, 1, 2, 0, 2, 3];

fn square<'a>(indices: &'a [u32], colors: Option<&'a [u32]>) -> RenderTrianglesLike<'a> {
    return RenderTrianglesLike {
        colors,
        culling: RenderTriangleCulling::None,
        index_count: indices.len(),
        indices,
        positions: &POSITIONS,
        uvs: &UVS,
        vertex_count: 4,
    };
}

fn uploaded_indices() -> Vec<u32> {
    let call = calls_with("buffer_data")
        .into_iter()
        .rev()
        .find(|call| call.integers[0] == i64::from(glow::ELEMENT_ARRAY_BUFFER))
        .expect("an index upload");
    return call
        .bytes
        .chunks_exact(4)
        .map(|chunk| u32::from_ne_bytes([chunk[0], chunk[1], chunk[2], chunk[3]]))
        .collect();
}

mod draw_gl_triangles {
    use super::*;

    #[test]
    fn issues_one_32_bit_indexed_draw_with_constant_white() {
        let mut state = make_state();
        clear_calls();
        draw_gl_triangles(&mut state, &square(&SQUARE, None), None, &MATRIX, 1.0, None);
        let draws = calls_with("draw_elements");
        assert_eq!(draws.len(), 1);
        assert_eq!(
            draws[0].integers[..3],
            [i64::from(glow::TRIANGLES), 6, i64::from(glow::UNSIGNED_INT)]
        );
        assert_eq!(
            calls_with("vertex_attrib_i4ui")[0].integers,
            vec![2, 0xffff_ffff, 0, 0, 0]
        );
        assert_eq!(calls_named("vertex_attrib_i_pointer"), 0);
        assert_eq!(uploaded_indices(), SQUARE.to_vec());
    }

    #[test]
    fn streams_packed_colors_through_an_integer_attribute() {
        let mut state = make_state();
        clear_calls();
        let colors = [0xff00_00ff, 0x00ff_00ff, 0x0000_ffff, 0xffff_ffff];
        draw_gl_triangles(
            &mut state,
            &square(&SQUARE, Some(&colors)),
            None,
            &MATRIX,
            1.0,
            None,
        );
        assert_eq!(
            calls_with("vertex_attrib_i_pointer")[0].integers[..3],
            [2, 1, i64::from(glow::UNSIGNED_INT)]
        );
    }

    #[test]
    fn compacts_out_of_range_triangles_and_skips_empty_work() {
        let mut state = make_state();
        clear_calls();
        draw_gl_triangles(
            &mut state,
            &square(&[0, 1, 9, 0, 2, 3], None),
            None,
            &MATRIX,
            1.0,
            None,
        );
        assert_eq!(calls_with("draw_elements")[0].integers[1], 3);
        assert_eq!(uploaded_indices(), vec![0, 2, 3]);
        clear_calls();
        draw_gl_triangles(
            &mut state,
            &square(&[7, 8, 9], None),
            None,
            &MATRIX,
            1.0,
            None,
        );
        draw_gl_triangles(&mut state, &square(&SQUARE, None), None, &MATRIX, 0.0, None);
        draw_gl_triangles(
            &mut state,
            &square(&SQUARE[..2], None),
            None,
            &MATRIX,
            1.0,
            None,
        );
        assert_eq!(calls_named("draw_elements"), 0);
    }

    #[test]
    fn culls_through_the_transform_orientation_and_restores_culling_off() {
        let mut state = make_state();
        clear_calls();
        let mut triangles = square(&SQUARE, None);
        triangles.culling = RenderTriangleCulling::Positive;
        draw_gl_triangles(&mut state, &triangles, None, &MATRIX, 1.0, None);
        assert_eq!(
            calls_with("cull_face")[0].integers,
            vec![i64::from(glow::BACK)]
        );
        assert!(snapshot().draws[0].cull_face);
        assert!(!snapshot().enabled.contains(&glow::CULL_FACE));
        triangles.culling = RenderTriangleCulling::Negative;
        draw_gl_triangles(&mut state, &triangles, None, &MATRIX, 1.0, None);
        assert_eq!(
            calls_with("cull_face")[1].integers,
            vec![i64::from(glow::FRONT)]
        );
    }

    #[test]
    fn uploads_a_color_matrix_as_four_rows_and_a_bias() {
        let mut state = make_state();
        clear_calls();
        let matrix = [
            1.0, 0.0, 0.0, 0.0, 0.5, 0.0, 1.0, 0.0, 0.0, 0.25, 0.0, 0.0, 1.0, 0.0, 0.125, 0.0, 0.0,
            0.0, 1.0, 0.75,
        ];
        draw_gl_triangles(
            &mut state,
            &square(&SQUARE, None),
            None,
            &MATRIX,
            1.0,
            Some(&matrix),
        );
        let rows: Vec<Vec<f32>> = calls_with("uniform_4_f32")
            .into_iter()
            .map(|call| call.floats)
            .collect();
        assert_eq!(rows[1], vec![0.0, 1.0, 0.0, 0.0]);
        assert_eq!(rows[4], vec![0.5, 0.25, 0.125, 0.75]);
    }
}

mod ensure_gl_triangles_resources {
    use super::*;

    #[test]
    fn creates_the_program_once_per_context() {
        let state = make_state();
        let first = ensure_gl_triangles_resources(&state);
        let second = ensure_gl_triangles_resources(&state);
        assert_eq!(first.program, second.program);
        assert_eq!(first.index_buffer, second.index_buffer);
    }
}
