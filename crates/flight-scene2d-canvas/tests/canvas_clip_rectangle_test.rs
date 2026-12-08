use flight_geometry::{create_matrix, create_rectangle};
use flight_path::PathWinding;
use flight_scene2d::create_display_object;
use flight_scene2d_canvas::*;

use crate::support::*;

fn identity() -> flight_geometry::Matrix {
    return create_matrix(1.0, 0.0, 0.0, 1.0, 0.0, 0.0);
}

fn create_test_root() -> flight_node::NodeRef {
    return create_display_object();
}

fn ring() -> Vec<Vec<f64>> {
    return vec![
        vec![0.0, 0.0, 6.0, 0.0, 6.0, 6.0, 0.0, 6.0],
        vec![2.0, 2.0, 4.0, 2.0, 4.0, 4.0, 2.0, 4.0],
    ];
}

mod pop_canvas_clip_rectangle {
    use super::*;

    #[test]
    fn restores_the_unclipped_context() {
        let canvas = create_test_canvas(4.0, 4.0);
        let mut state = create_test_canvas_render_state(&canvas);
        let (_proxies, pass) = begin_test_proxy_pass(&canvas, &mut state, &create_test_root());
        push_canvas_clip_rectangle(
            &mut state,
            &create_rectangle(0.0, 0.0, 1.0, 1.0),
            &identity(),
        );
        pop_canvas_clip_rectangle(&mut state);
        fill_test_canvas(&state, "#ff0000");
        end_canvas_render_pass(&mut state, pass);
        assert_eq!(get_test_pixel(&canvas, 3, 3), [255, 0, 0, 255]);
    }
}

mod push_canvas_clip_contours {
    use super::*;

    #[test]
    fn clips_with_the_region_winding() {
        for (winding, hole) in [
            (PathWinding::EvenOdd, [0, 0, 0, 0]),
            (PathWinding::NonZero, [0, 255, 0, 255]),
        ] {
            let canvas = create_test_canvas(8.0, 8.0);
            let mut state = create_test_canvas_render_state(&canvas);
            let root = create_test_root();
            let (_proxies, pass) = begin_test_proxy_pass(&canvas, &mut state, &root);
            push_canvas_clip_contours(&mut state, &ring(), winding, &identity());
            fill_test_canvas(&state, "#00ff00");
            pop_canvas_clip_rectangle(&mut state);
            end_canvas_render_pass(&mut state, pass);
            assert_eq!(get_test_pixel(&canvas, 0, 0), [0, 255, 0, 255]);
            assert_eq!(get_test_pixel(&canvas, 3, 3), hole);
            assert_eq!(get_test_pixel(&canvas, 7, 7), [0, 0, 0, 0]);
        }
    }

    #[test]
    fn clips_everything_away_for_degenerate_contours() {
        let canvas = create_test_canvas(4.0, 4.0);
        let mut state = create_test_canvas_render_state(&canvas);
        let (_proxies, pass) = begin_test_proxy_pass(&canvas, &mut state, &create_test_root());
        push_canvas_clip_contours(&mut state, &[vec![1.0]], PathWinding::NonZero, &identity());
        fill_test_canvas(&state, "#00ff00");
        pop_canvas_clip_rectangle(&mut state);
        end_canvas_render_pass(&mut state, pass);
        assert_eq!(get_test_pixel(&canvas, 1, 1), [0, 0, 0, 0]);
    }
}

mod push_canvas_clip_rectangle {
    use super::*;

    #[test]
    fn clips_to_the_transformed_rectangle() {
        let canvas = create_test_canvas(8.0, 8.0);
        let mut state = create_test_canvas_render_state(&canvas);
        let (_proxies, pass) = begin_test_proxy_pass(&canvas, &mut state, &create_test_root());
        let transform = create_matrix(2.0, 0.0, 0.0, 2.0, 2.0, 0.0);
        push_canvas_clip_rectangle(
            &mut state,
            &create_rectangle(0.0, 0.0, 1.0, 2.0),
            &transform,
        );
        if let Some(context) = &state.context {
            context.handle.set_transform(1.0, 0.0, 0.0, 1.0, 0.0, 0.0);
        }
        fill_test_canvas(&state, "#0000ff");
        pop_canvas_clip_rectangle(&mut state);
        end_canvas_render_pass(&mut state, pass);
        assert_eq!(get_test_pixel(&canvas, 1, 1), [0, 0, 0, 0]);
        assert_eq!(get_test_pixel(&canvas, 3, 3), [0, 0, 255, 255]);
        assert_eq!(get_test_pixel(&canvas, 4, 1), [0, 0, 0, 0]);
        assert_eq!(get_test_pixel(&canvas, 3, 4), [0, 0, 0, 0]);
    }
}
