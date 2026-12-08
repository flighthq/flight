use flight_clip::{create_clip_region_from_contours, create_clip_region_from_rectangle};
use flight_geometry::create_rectangle;
use flight_node::{NodeRef, add_node_child};
use flight_path::PathWinding;
use flight_scene2d::create_display_object;
use flight_scene2d_canvas::*;

use crate::support::*;

mod enable_canvas_clip {
    use super::*;

    #[test]
    fn clips_a_subtree_to_its_rectangle_and_unwinds_for_siblings() {
        let canvas = create_test_canvas(8.0, 8.0);
        let mut state = create_test_scene_render_state(&canvas);
        enable_canvas_clip(&mut state);
        let root: NodeRef = create_display_object();
        let clipped = create_display_object();
        clipped.write().unwrap().clip = Some(create_clip_region_from_rectangle(&create_rectangle(
            0.0, 0.0, 2.0, 2.0,
        )));
        let inner: NodeRef = create_test_filled_shape(0xff0000ff, 8.0, 8.0);
        let sibling = create_test_filled_shape(0x00ff00ff, 1.0, 1.0);
        sibling.write().unwrap().y = 6.0;
        let clipped: NodeRef = clipped;
        let sibling: NodeRef = sibling;
        add_node_child(&clipped, &inner);
        add_node_child(&root, &clipped);
        add_node_child(&root, &sibling);
        render_test_scene(&canvas, &mut state, &root, None);
        assert_eq!(get_test_pixel(&canvas, 1, 1), [255, 0, 0, 255]);
        assert_eq!(get_test_pixel(&canvas, 3, 3), [0, 0, 0, 0]);
        assert_eq!(get_test_pixel(&canvas, 0, 6), [0, 255, 0, 255]);
        assert_eq!(state.render.current_clip_depth, 0);
        assert!(state.registries.clip_hooks.is_some());
    }

    #[test]
    fn clips_through_a_contour_region_and_nests() {
        let canvas = create_test_canvas(8.0, 8.0);
        let mut state = create_test_scene_render_state(&canvas);
        enable_canvas_clip(&mut state);
        let outer = create_display_object();
        outer.write().unwrap().clip = Some(create_clip_region_from_contours(
            &[vec![0.0, 0.0, 4.0, 0.0, 4.0, 8.0, 0.0, 8.0]],
            PathWinding::NonZero,
        ));
        let inner = create_display_object();
        inner.write().unwrap().clip = Some(create_clip_region_from_rectangle(&create_rectangle(
            2.0, 0.0, 6.0, 2.0,
        )));
        let fill: NodeRef = create_test_filled_shape(0x0000ffff, 8.0, 8.0);
        let outer: NodeRef = outer;
        let inner: NodeRef = inner;
        add_node_child(&inner, &fill);
        add_node_child(&outer, &inner);
        render_test_scene(&canvas, &mut state, &outer, None);
        assert_eq!(get_test_pixel(&canvas, 3, 1), [0, 0, 255, 255]);
        assert_eq!(get_test_pixel(&canvas, 1, 1), [0, 0, 0, 0]);
        assert_eq!(get_test_pixel(&canvas, 5, 1), [0, 0, 0, 0]);
        assert_eq!(get_test_pixel(&canvas, 3, 4), [0, 0, 0, 0]);
        assert_eq!(state.render.current_clip_depth, 0);
    }
}
