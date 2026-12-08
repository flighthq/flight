//! flight-compiler: target-native

use flight_interaction::contract::{
    create_hit_test_context, enable_node_interaction_state, find_graph_hit_target_precise,
    register_shape_draw_triangles_hit_test, register_shape_hit_test, set_node_hit_test_enabled,
};
use flight_node::NodeRef;
use flight_shape::contract::{TriangleCulling, create_shape_bounds_state};
use flight_shape::{
    append_shape_begin_fill, append_shape_draw_triangles, append_shape_rectangle, create_shape,
    register_default_shape_bounds_commands, register_shape_draw_triangles,
};

// A clockwise triangle in the top-left, a culled clockwise one at bottom-right, and a rectangle after.
fn triangle_node() -> NodeRef {
    let shape = create_shape();
    let state = create_shape_bounds_state();
    register_default_shape_bounds_commands(&state);
    register_shape_draw_triangles(&state);
    shape.write().unwrap().data.bounds_state = state;
    append_shape_begin_fill(&shape, 0xff0000ff, Some(1.0));
    append_shape_draw_triangles(&shape, &[0.0, 0.0, 40.0, 0.0, 0.0, 40.0], None, None, None);
    append_shape_draw_triangles(
        &shape,
        &[60.0, 60.0, 100.0, 60.0, 60.0, 100.0],
        None,
        None,
        Some(TriangleCulling::Positive),
    );
    append_shape_rectangle(&shape, 60.0, 0.0, 20.0, 20.0);
    let node: NodeRef = shape;
    enable_node_interaction_state(&node);
    set_node_hit_test_enabled(&node, true);
    return node;
}

mod register_shape_draw_triangles_hit_test {
    use super::*;

    #[test]
    fn hits_surviving_triangles_and_the_geometry_after_them_and_misses_culled_ones() {
        let mut ctx = create_hit_test_context();
        register_shape_draw_triangles_hit_test(&mut ctx);
        let node = triangle_node();
        assert!(find_graph_hit_target_precise(&ctx, &node, 5.0, 5.0).is_some());
        // Inside the bounding box but past the triangle's hypotenuse.
        assert!(find_graph_hit_target_precise(&ctx, &node, 35.0, 35.0).is_none());
        assert!(find_graph_hit_target_precise(&ctx, &node, 65.0, 65.0).is_none());
        assert!(find_graph_hit_target_precise(&ctx, &node, 70.0, 10.0).is_some());
    }

    #[test]
    fn replaces_the_plain_provider_which_finds_no_solid_fill_with_triangles() {
        let mut ctx = create_hit_test_context();
        register_shape_hit_test(&mut ctx);
        let node = triangle_node();
        assert!(find_graph_hit_target_precise(&ctx, &node, 5.0, 5.0).is_none());
        register_shape_draw_triangles_hit_test(&mut ctx);
        assert!(find_graph_hit_target_precise(&ctx, &node, 5.0, 5.0).is_some());
    }
}
