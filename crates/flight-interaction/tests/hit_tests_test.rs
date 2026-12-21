//! flight-compiler: target-native

use std::sync::Arc;

use crate::interaction_fixture;
use flight_clip::create_clip_region_from_rectangle;
use flight_geometry::create_rectangle;
use flight_interaction::contract::HitTestResult;
use flight_interaction::contract::register_default_hit_tests;
use flight_interaction::contract::*;
use flight_scene2d::{as_node2d_ref, set_node2d_clip};

mod create_hit_test_context {
    use super::*;

    #[test]
    fn returns_a_context() {
        let _ctx = create_hit_test_context();
    }
}

mod describe_graph_hit {
    use super::*;

    #[test]
    fn does_not_panic() {
        let root = interaction_fixture::interactive_node();
        let ctx = flight_interaction::contract::create_hit_test_context();
        let mut result = HitTestResult {
            local_x: 0.0,
            local_y: 0.0,
            node: None,
            sub_index: -1,
        };
        describe_graph_hit(&ctx, &root, 0.0, 0.0, &mut result);
    }

    #[test]
    fn reports_a_quarter_unit_local_point_on_a_node_at_one_billion() {
        // f32 spacing at 1e9 is 64: an f32 pointer would land on the node origin.
        let root = interaction_fixture::interactive_node();
        as_node2d_ref(&root)
            .unwrap()
            .write()
            .unwrap()
            .node2d_fields_mut()
            .x = 1.0e9;
        let ctx = flight_interaction::contract::create_hit_test_context();
        let mut result = HitTestResult {
            local_x: 0.0,
            local_y: 0.0,
            node: None,
            sub_index: -1,
        };
        describe_graph_hit(&ctx, &root, 1.0e9 + 0.25, 0.0, &mut result);
        assert_eq!(result.local_x, 0.25);
        // 0.1 has no exact f32: an f32 local result would read back 0.10000000149011612.
        let origin = interaction_fixture::interactive_node();
        describe_graph_hit(&ctx, &origin, 0.1, 0.0, &mut result);
        assert_eq!(result.local_x, 0.1);
    }
}

mod find_graph_hit_target {
    use super::*;

    #[test]
    fn empty_context_returns_none() {
        let root = interaction_fixture::interactive_node();
        let ctx = flight_interaction::contract::create_hit_test_context();
        let result = find_graph_hit_target(&ctx, &root, 0.0, 0.0);
        assert!(result.is_none());
    }

    #[test]
    fn rejects_a_registered_geometry_hit_outside_the_public_clip_region() {
        let root = interaction_fixture::interactive_node();
        let node2d = as_node2d_ref(&root).unwrap();
        set_node2d_clip(
            &node2d,
            Some(create_clip_region_from_rectangle(&create_rectangle(
                0.0, 0.0, 10.0, 10.0,
            ))),
        );
        let mut ctx = flight_interaction::contract::create_hit_test_context();
        register_hit_test(
            &mut ctx,
            "DisplayObject".to_string(),
            Arc::new(|_node, _x, _y| return true),
        );

        assert!(find_graph_hit_target(&ctx, &root, 5.0, 5.0).is_some());
        assert!(find_graph_hit_target(&ctx, &root, 15.0, 5.0).is_none());
    }
}

mod find_graph_hit_target_nearest {
    use super::*;
    use flight_geometry::set_rectangle;
    use flight_node::{NodeRef, add_node_child};

    // An opted-in node at (x, 0) whose local bounds are 0..10 x 0..10.
    fn small_target(x: f64) -> NodeRef {
        let node = interaction_fixture::interactive_node();
        as_node2d_ref(&node)
            .unwrap()
            .write()
            .unwrap()
            .node2d_fields_mut()
            .x = x;
        let mut guard = node.write().unwrap();
        let rect = guard
            .as_bounds_node_mut()
            .expect("display object has bounds")
            .bounds_runtime_mut()
            .local_bounds_rectangle
            .get_or_insert_with(Default::default);
        set_rectangle(rect, 0.0, 0.0, 10.0, 10.0);
        let local_bounds_id = guard.node_runtime().local_bounds_id as i32;
        guard.node_runtime_mut().local_bounds_using_local_bounds_id = local_bounds_id;
        drop(guard);
        return node;
    }

    // Targets at x 0..10 (back) and 30..40 (front), with a bounds hit test registered.
    fn small_targets() -> (HitTestContext, NodeRef, NodeRef, NodeRef) {
        let root = interaction_fixture::node();
        let back = small_target(0.0);
        let front = small_target(30.0);
        add_node_child(&root, &back);
        add_node_child(&root, &front);
        let mut ctx = create_hit_test_context();
        register_hit_test(
            &mut ctx,
            "DisplayObject".to_string(),
            Arc::new(|node, x, y| return hit_test_graph_local_bounds(node, x, y)),
        );
        return (ctx, root, back, front);
    }

    fn is(found: Option<NodeRef>, expected: &NodeRef) -> bool {
        return found.is_some_and(|node| Arc::ptr_eq(&node, expected));
    }

    #[test]
    fn returns_the_direct_hit_when_there_is_one() {
        let (ctx, root, back, _) = small_targets();
        assert!(is(
            find_graph_hit_target_nearest(&ctx, &root, 5.0, 5.0, 8.0, None),
            &back
        ));
    }

    #[test]
    fn picks_a_node_missed_by_at_most_the_slop() {
        let (ctx, root, back, front) = small_targets();
        assert!(is(
            find_graph_hit_target_nearest(&ctx, &root, 14.0, 5.0, 4.0, None),
            &back
        ));
        assert!(is(
            find_graph_hit_target_nearest(&ctx, &root, 26.0, 5.0, 4.0, None),
            &front
        ));
    }

    #[test]
    fn measures_the_distance_to_a_corner_diagonally() {
        let (ctx, root, back, _) = small_targets();
        assert!(is(
            find_graph_hit_target_nearest(&ctx, &root, 13.0, 14.0, 5.0, None),
            &back
        ));
        assert!(find_graph_hit_target_nearest(&ctx, &root, 13.0, 14.0, 4.9, None).is_none());
    }

    #[test]
    fn picks_the_nearest_and_breaks_a_tie_for_the_front_most() {
        let (ctx, root, back, front) = small_targets();
        assert!(is(
            find_graph_hit_target_nearest(&ctx, &root, 18.0, 5.0, 20.0, None),
            &back
        ));
        assert!(is(
            find_graph_hit_target_nearest(&ctx, &root, 22.0, 5.0, 20.0, None),
            &front
        ));
        assert!(is(
            find_graph_hit_target_nearest(&ctx, &root, 20.0, 5.0, 20.0, None),
            &front
        ));
    }

    #[test]
    fn returns_none_beyond_the_slop_or_with_no_slop() {
        let (ctx, root, _, _) = small_targets();
        assert!(find_graph_hit_target_nearest(&ctx, &root, 20.0, 5.0, 4.0, None).is_none());
        assert!(find_graph_hit_target_nearest(&ctx, &root, 14.0, 5.0, 0.0, None).is_none());
    }
}

mod find_graph_hit_target_precise {
    use super::*;

    #[test]
    fn empty_context_returns_none() {
        let root = interaction_fixture::interactive_node();
        let ctx = flight_interaction::contract::create_hit_test_context();
        let result = find_graph_hit_target_precise(&ctx, &root, 0.0, 0.0);
        assert!(result.is_none());
    }
}

mod find_graph_hit_targets {
    use super::*;

    #[test]
    fn returns_empty_for_no_match() {
        let root = interaction_fixture::interactive_node();
        let ctx = flight_interaction::contract::create_hit_test_context();
        let mut out = Vec::new();
        find_graph_hit_targets(&ctx, &root, 999.0, 999.0, &mut out);
        assert!(out.is_empty());
    }
}

mod find_graph_hit_targets_precise {
    use super::*;

    #[test]
    fn returns_empty_for_no_match() {
        let root = interaction_fixture::interactive_node();
        let ctx = flight_interaction::contract::create_hit_test_context();
        let mut out = Vec::new();
        find_graph_hit_targets_precise(&ctx, &root, 999.0, 999.0, &mut out);
        assert!(out.is_empty());
    }
}

mod hit_test_graph_local_bounds {
    use super::*;

    #[test]
    fn zero_size_node_returns_false() {
        let node = interaction_fixture::node();
        let result = hit_test_graph_local_bounds(&node, 0.0, 0.0);
        assert!(!result);
    }
}

mod hit_test_graph_point {
    use super::*;

    #[test]
    fn returns_false_with_no_handlers() {
        let root = interaction_fixture::interactive_node();
        let ctx = flight_interaction::contract::create_hit_test_context();
        let result = hit_test_graph_point(&ctx, &root, 0.0, 0.0);
        assert!(!result);
    }

    #[test]
    fn uses_registered_handler() {
        let root = interaction_fixture::interactive_node();
        let mut ctx = flight_interaction::contract::create_hit_test_context();
        register_default_hit_tests(&mut ctx);
        let result = hit_test_graph_point(&ctx, &root, 0.0, 0.0);
        assert!(!result);
    }
}

mod hit_test_graph_point_precise {
    use super::*;

    #[test]
    fn returns_false_with_no_handlers() {
        let root = interaction_fixture::interactive_node();
        let ctx = flight_interaction::contract::create_hit_test_context();
        let result = hit_test_graph_point_precise(&ctx, &root, 0.0, 0.0);
        assert!(!result);
    }
}

mod hit_test_node2ds {
    use super::*;

    #[test]
    fn no_parents_returns_false() {
        let a = interaction_fixture::node();
        let b = interaction_fixture::node();
        assert!(!hit_test_node2ds(&a, &b));
    }
}

mod hit_test_node_region {
    use super::*;

    #[test]
    fn returns_false_for_no_interaction_state() {
        let node = interaction_fixture::node();
        let ctx = flight_interaction::contract::create_hit_test_context();
        assert!(!hit_test_node_region(&ctx, &node, 0.0, 0.0, false));
    }
}

mod register_hit_test {
    use super::*;

    #[test]
    fn registered_handler_is_used_by_hit_test() {
        let mut ctx = flight_interaction::contract::create_hit_test_context();
        register_hit_test(
            &mut ctx,
            "DisplayObject".to_string(),
            Arc::new(|_node, _x, _y| return true),
        );
        let node = interaction_fixture::interactive_node();
        assert!(hit_test_graph_point(&ctx, &node, 0.0, 0.0));
    }
}

mod register_hit_test_precise {
    use super::*;

    #[test]
    fn registered_handler_is_used_by_precise_test() {
        let mut ctx = flight_interaction::contract::create_hit_test_context();
        register_hit_test_precise(
            &mut ctx,
            "DisplayObject".to_string(),
            Arc::new(|_node, _x, _y| return 1),
        );
        let node = interaction_fixture::interactive_node();
        assert!(hit_test_graph_point_precise(&ctx, &node, 0.0, 0.0));
    }
}
