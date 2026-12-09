//! flight-compiler: target-native

use flight_interaction::contract::{
    HitTestResult, create_hit_test_context, describe_graph_hit, register_triangle_batch_hit_test,
};
use flight_node::NodeRef;
use flight_trianglebatch::{
    create_triangle_batch, resize_triangle_batch, set_triangle_batch_index_range,
    set_triangle_batch_position_range,
};

// A 10x10 square of two triangles, plus a third triangle at (20..30, 0..10), with a gap between.
fn batch() -> NodeRef {
    let out = create_triangle_batch();
    {
        let mut b = out.write().unwrap();
        resize_triangle_batch(&mut b, 7, 9);
        set_triangle_batch_position_range(
            &mut b,
            0,
            &[
                0.0, 0.0, 10.0, 0.0, 10.0, 10.0, 0.0, 10.0, 20.0, 0.0, 30.0, 0.0, 20.0, 10.0,
            ],
        );
        set_triangle_batch_index_range(&mut b, 0, &[0, 1, 2, 0, 2, 3, 4, 5, 6]);
    }
    return out;
}

fn sub_index_at(node: &NodeRef, x: f64, y: f64) -> i32 {
    let mut ctx = create_hit_test_context();
    register_triangle_batch_hit_test(&mut ctx);
    let mut out = HitTestResult {
        local_x: 0.0,
        local_y: 0.0,
        node: Some(node.clone()),
        sub_index: -2,
    };
    describe_graph_hit(&ctx, node, x, y, &mut out);
    return out.sub_index;
}

mod register_triangle_batch_hit_test {
    use super::*;

    #[test]
    fn resolves_the_point_to_the_frontmost_triangle_covering_it() {
        let node = batch();
        assert_eq!(sub_index_at(&node, 8.0, 2.0), 0);
        assert_eq!(sub_index_at(&node, 2.0, 8.0), 1);
        assert_eq!(sub_index_at(&node, 5.0, 5.0), 1);
        assert_eq!(sub_index_at(&node, 22.0, 2.0), 2);
    }

    #[test]
    fn misses_the_gap_and_the_far_side_of_the_third_triangle() {
        let node = batch();
        assert_eq!(sub_index_at(&node, 15.0, 5.0), -1);
        assert_eq!(sub_index_at(&node, 28.0, 8.0), -1);
    }
}
