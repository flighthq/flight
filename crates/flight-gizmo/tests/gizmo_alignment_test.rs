//! flight-compiler: target-native

use flight_geometry::create_rectangle;
use flight_gizmo::*;

mod compute_gizmo_alignment_deltas {
    use super::*;

    #[test]
    fn aligns_every_selection_bound_to_the_combined_selection_edge() {
        let mut out = Vec::new();
        let bounds = [
            create_rectangle(10.0, 4.0, 10.0, 8.0),
            create_rectangle(-5.0, 20.0, 4.0, 6.0),
            create_rectangle(20.0, -2.0, -8.0, 10.0),
        ];

        compute_gizmo_alignment_deltas(&mut out, &bounds, GizmoAlignment::Left);

        assert_eq!(out, vec![-15.0, 0.0, 0.0, 0.0, -17.0, 0.0]);
    }

    #[test]
    fn aligns_every_selection_bound_using_each_remaining_alignment() {
        let bounds = [
            create_rectangle(-10.0, 10.0, 4.0, 20.0),
            create_rectangle(6.0, -20.0, 8.0, 10.0),
        ];
        let cases = [
            (GizmoAlignment::HorizontalCenter, vec![10.0, 0.0, -8.0, 0.0]),
            (GizmoAlignment::Right, vec![20.0, 0.0, 0.0, 0.0]),
            (GizmoAlignment::Top, vec![0.0, -30.0, 0.0, 0.0]),
            (GizmoAlignment::VerticalCenter, vec![0.0, -15.0, 0.0, 20.0]),
            (GizmoAlignment::Bottom, vec![0.0, 0.0, 0.0, 40.0]),
        ];

        for (alignment, expected) in cases {
            let mut out = Vec::new();
            compute_gizmo_alignment_deltas(&mut out, &bounds, alignment);
            assert_eq!(out, expected);
        }
    }

    #[test]
    fn writes_a_delta_of_one_billion_and_a_half_as_an_exact_double() {
        // f32 spacing at 1e9 is 64: an f32 delta store would round this to -1e9.
        let mut out = Vec::new();
        let bounds = [
            create_rectangle(0.0, 0.0, 1.0, 1.0),
            create_rectangle(1_000_000_000.5, 0.0, 1.0, 1.0),
        ];

        compute_gizmo_alignment_deltas(&mut out, &bounds, GizmoAlignment::Left);

        assert_eq!(out, vec![0.0, 0.0, -1_000_000_000.5, 0.0]);
    }

    #[test]
    fn clears_stale_output_for_an_empty_selection() {
        let mut out = vec![1.0, 2.0, 3.0, 4.0];

        compute_gizmo_alignment_deltas(&mut out, &[], GizmoAlignment::Bottom);

        assert!(out.is_empty());
    }
}

mod find_gizmo_smart_guides {
    use super::*;

    #[test]
    fn writes_a_guide_delta_as_an_exact_double() {
        // 0.1 has no exact f32: an f32 delta store would read back 0.10000000149011612.
        let mut out = GizmoSmartGuideResult {
            delta_x: 99.0,
            delta_y: 99.0,
            guide_x: None,
            guide_y: None,
        };
        let moving = create_rectangle(0.0, 0.0, 10.0, 10.0);
        let candidates = [create_rectangle(0.1, 500.0, 20.0, 10.0)];

        assert!(find_gizmo_smart_guides(&mut out, &moving, &candidates, 1.0));
        assert_eq!((out.delta_x, out.guide_x), (0.1, Some(0.1)));
    }

    #[test]
    fn chooses_the_closest_edge_or_center_independently_on_each_axis() {
        let mut out = GizmoSmartGuideResult {
            delta_x: 99.0,
            delta_y: 99.0,
            guide_x: Some(99.0),
            guide_y: Some(99.0),
        };
        let moving = create_rectangle(10.0, 20.0, 10.0, 10.0);
        let candidates = [
            create_rectangle(23.0, 100.0, 10.0, 10.0),
            create_rectangle(100.0, 32.0, 10.0, 5.0),
        ];

        assert!(find_gizmo_smart_guides(&mut out, &moving, &candidates, 3.0));
        assert_eq!(
            out,
            GizmoSmartGuideResult {
                delta_x: 3.0,
                delta_y: 2.0,
                guide_x: Some(23.0),
                guide_y: Some(32.0),
            }
        );
    }

    #[test]
    fn resets_stale_output_when_no_guide_is_within_a_finite_non_negative_threshold() {
        let moving = create_rectangle(0.0, 0.0, 10.0, 10.0);
        let candidates = [create_rectangle(100.0, 100.0, 10.0, 10.0)];
        let mut out = GizmoSmartGuideResult {
            delta_x: 99.0,
            delta_y: 99.0,
            guide_x: Some(99.0),
            guide_y: Some(99.0),
        };

        assert!(!find_gizmo_smart_guides(
            &mut out,
            &moving,
            &candidates,
            2.0
        ));
        assert_eq!(
            out,
            GizmoSmartGuideResult {
                delta_x: 0.0,
                delta_y: 0.0,
                guide_x: None,
                guide_y: None,
            }
        );
        assert!(!find_gizmo_smart_guides(
            &mut out,
            &moving,
            &candidates,
            f64::INFINITY
        ));
    }

    #[test]
    fn uses_candidate_and_anchor_order_to_break_equal_distance_ties_deterministically() {
        let mut out = GizmoSmartGuideResult {
            delta_x: 0.0,
            delta_y: 0.0,
            guide_x: None,
            guide_y: None,
        };
        let moving = create_rectangle(-10.0, 20.0, -10.0, -10.0);
        let candidates = [
            create_rectangle(-7.0, 100.0, 4.0, 4.0),
            create_rectangle(-30.0, 100.0, 7.0, 4.0),
        ];

        assert!(find_gizmo_smart_guides(&mut out, &moving, &candidates, 3.0));
        assert_eq!(out.delta_x, 3.0);
        assert_eq!(out.delta_y, 0.0);
        assert_eq!(out.guide_x, Some(-7.0));
        assert_eq!(out.guide_y, None);
    }
}

mod gizmo_alignment_strings {
    use flight_gizmo::{GizmoAlignment, get_gizmo_alignment_string, parse_gizmo_alignment};

    #[test]
    fn round_trips_exact_typescript_literals() {
        for (alignment, expected) in [
            (GizmoAlignment::Bottom, "bottom"),
            (GizmoAlignment::HorizontalCenter, "horizontal-center"),
            (GizmoAlignment::Left, "left"),
            (GizmoAlignment::Right, "right"),
            (GizmoAlignment::Top, "top"),
            (GizmoAlignment::VerticalCenter, "vertical-center"),
        ] {
            let encoded = get_gizmo_alignment_string(alignment);
            assert_eq!(encoded, expected);
            assert_eq!(parse_gizmo_alignment(encoded), Some(alignment));
        }
    }

    #[test]
    fn rejects_invalid_literals() {
        for invalid in [
            "",
            "Bottom",
            "horizontalCenter",
            "vertical_center",
            "top ",
            "center",
        ] {
            assert_eq!(parse_gizmo_alignment(invalid), None);
        }
    }
}
