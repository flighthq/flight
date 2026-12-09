//! flight-compiler: target-native

use flight_scene2d_gl::contract::*;
use flight_trianglebatch::create_triangle_batch;

use crate::gl_test_helper::{create_gl_state, make_color_scale_bias, make_scene2d_proxy};

mod get_gl_render_proxy_2d_color_matrix {
    use super::*;

    #[test]
    fn returns_the_scale_bias_as_a_diagonal_or_none() {
        let mut state = create_gl_state();
        let mut proxy = make_scene2d_proxy(&mut state, create_triangle_batch());
        assert!(get_gl_render_proxy_2d_color_matrix(&proxy).is_none());
        proxy.color_scale_bias = Some(make_color_scale_bias(
            0.5, 1.0, 1.0, 1.0, 0.0, 0.0, 0.0, 0.25,
        ));
        let matrix = get_gl_render_proxy_2d_color_matrix(&proxy).unwrap();
        assert_eq!((matrix[0], matrix[6], matrix[19]), (0.5, 1.0, 0.25));
    }
}

mod write_gl_render_proxy_2d_clip_matrix {
    use super::*;

    #[test]
    fn maps_node_local_points_to_clip_space_over_the_viewport() {
        let mut state = create_gl_state();
        let proxy = make_scene2d_proxy(&mut state, create_triangle_batch());
        let matrix = write_gl_render_proxy_2d_clip_matrix(&state, &proxy);
        // The helper viewport is 200 x 100, and an identity transform puts local (0, 0) at the top left.
        assert_eq!(
            [matrix[0], matrix[4], matrix[6], matrix[7]],
            [0.01, -0.02, -1.0, 1.0]
        );
    }
}
