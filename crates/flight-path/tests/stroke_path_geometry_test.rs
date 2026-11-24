//! flight-compiler: target-native

use flight_path::contract::*;

mod build_stroke_path_geometry {
    use super::*;

    #[test]
    fn returns_invalid_style_for_zero_width() {
        let mut path = create_path(Some(PathWinding::NonZero));
        append_path_move_to(&mut path, 0.0, 0.0);
        append_path_line_to(&mut path, 100.0, 0.0);
        let mut style = StrokeStyle {
            width: Some(1.0),
            cap: Some(StrokeCap::Butt),
            join: Some(StrokeJoin::Miter),
            miter_limit: Some(4.0),
            dash: Some(Vec::new()),
            dash_offset: Some(0.0),
        };
        style.width = Some(0.0);
        let geometry = build_stroke_path_geometry(&path, &style, 0.25);
        assert_eq!(geometry.issue, StrokePathTessellationReason::InvalidStyle);
    }

    #[test]
    fn returns_ok_for_valid_line() {
        let mut path = create_path(Some(PathWinding::NonZero));
        append_path_move_to(&mut path, 0.0, 0.0);
        append_path_line_to(&mut path, 100.0, 0.0);
        let style = StrokeStyle {
            width: Some(1.0),
            cap: Some(StrokeCap::Butt),
            join: Some(StrokeJoin::Miter),
            miter_limit: Some(4.0),
            dash: Some(Vec::new()),
            dash_offset: Some(0.0),
        };
        let geometry = build_stroke_path_geometry(&path, &style, 0.25);
        assert_eq!(geometry.issue, StrokePathTessellationReason::Ok);
        assert!(!geometry.pieces.is_empty());
    }

    #[test]
    fn builds_paired_closed_ring_sections_and_reports_pathological_centerlines() {
        let mut rectangle = create_path(Some(PathWinding::NonZero));
        append_path_rectangle(&mut rectangle, 0.0, 0.0, 100.0, 50.0);
        let mut style = StrokeStyle {
            width: Some(1.0),
            cap: Some(StrokeCap::Butt),
            join: Some(StrokeJoin::Miter),
            miter_limit: Some(4.0),
            dash: Some(Vec::new()),
            dash_offset: Some(0.0),
        };
        style.width = Some(10.0);
        let valid = build_stroke_path_geometry(&rectangle, &style, 0.25);
        assert_eq!(valid.issue, StrokePathTessellationReason::Ok);
        assert_eq!(valid.pieces.len(), 1);
        assert!(valid.pieces[0].closed);
        assert_eq!(valid.pieces[0].left.len(), valid.pieces[0].right.len());

        let mut crossing = create_path(Some(PathWinding::NonZero));
        append_path_move_to(&mut crossing, 0.0, 0.0);
        append_path_line_to(&mut crossing, 40.0, 40.0);
        append_path_line_to(&mut crossing, 0.0, 40.0);
        append_path_line_to(&mut crossing, 40.0, 0.0);
        let mut crossing_style = StrokeStyle {
            width: Some(1.0),
            cap: Some(StrokeCap::Butt),
            join: Some(StrokeJoin::Miter),
            miter_limit: Some(4.0),
            dash: Some(Vec::new()),
            dash_offset: Some(0.0),
        };
        crossing_style.width = Some(10.0);
        let invalid = build_stroke_path_geometry(&crossing, &crossing_style, 0.25);
        assert_eq!(
            invalid.issue,
            StrokePathTessellationReason::SelfIntersectingCenterline
        );
        assert_eq!(invalid.issue_subpath, Some(0));
    }

    #[test]
    fn produces_left_and_right_sides() {
        let mut path = create_path(Some(PathWinding::NonZero));
        append_path_move_to(&mut path, 0.0, 0.0);
        append_path_line_to(&mut path, 100.0, 0.0);
        let style = StrokeStyle {
            width: Some(1.0),
            cap: Some(StrokeCap::Butt),
            join: Some(StrokeJoin::Miter),
            miter_limit: Some(4.0),
            dash: Some(Vec::new()),
            dash_offset: Some(0.0),
        };
        let geometry = build_stroke_path_geometry(&path, &style, 0.25);
        assert!(!geometry.pieces[0].left.is_empty());
        assert!(!geometry.pieces[0].right.is_empty());
    }
}

mod stroke_path_tessellation_issue_invalid_path {
    use flight_path::{
        STROKE_PATH_TESSELLATION_ISSUE_INVALID_PATH, stroke_path_tessellation_issue_invalid_path,
    };

    #[test]
    fn returns_the_canonical_stroke_tessellation_code() {
        let code = stroke_path_tessellation_issue_invalid_path();
        assert_eq!(code, STROKE_PATH_TESSELLATION_ISSUE_INVALID_PATH);
        assert_eq!(code, 2);
    }
}

mod stroke_path_tessellation_issue_invalid_style {
    use flight_path::{
        STROKE_PATH_TESSELLATION_ISSUE_INVALID_STYLE, stroke_path_tessellation_issue_invalid_style,
    };

    #[test]
    fn returns_the_canonical_stroke_tessellation_code() {
        let code = stroke_path_tessellation_issue_invalid_style();
        assert_eq!(code, STROKE_PATH_TESSELLATION_ISSUE_INVALID_STYLE);
        assert_eq!(code, 1);
    }
}

mod stroke_path_tessellation_issue_none {
    use flight_path::{STROKE_PATH_TESSELLATION_ISSUE_NONE, stroke_path_tessellation_issue_none};

    #[test]
    fn returns_the_canonical_stroke_tessellation_code() {
        let code = stroke_path_tessellation_issue_none();
        assert_eq!(code, STROKE_PATH_TESSELLATION_ISSUE_NONE);
        assert_eq!(code, 0);
    }
}

mod stroke_path_tessellation_issue_reversing_join {
    use flight_path::{
        STROKE_PATH_TESSELLATION_ISSUE_REVERSING_JOIN,
        stroke_path_tessellation_issue_reversing_join,
    };

    #[test]
    fn returns_the_canonical_stroke_tessellation_code() {
        let code = stroke_path_tessellation_issue_reversing_join();
        assert_eq!(code, STROKE_PATH_TESSELLATION_ISSUE_REVERSING_JOIN);
        assert_eq!(code, 4);
    }
}

mod stroke_path_tessellation_issue_self_intersecting_centerline {
    use flight_path::{
        STROKE_PATH_TESSELLATION_ISSUE_SELF_INTERSECTING_CENTERLINE,
        stroke_path_tessellation_issue_self_intersecting_centerline,
    };

    #[test]
    fn returns_the_canonical_stroke_tessellation_code() {
        let code = stroke_path_tessellation_issue_self_intersecting_centerline();
        assert_eq!(
            code,
            STROKE_PATH_TESSELLATION_ISSUE_SELF_INTERSECTING_CENTERLINE
        );
        assert_eq!(code, 3);
    }
}

mod stroke_path_tessellation_issue_self_intersecting_outline {
    use flight_path::{
        STROKE_PATH_TESSELLATION_ISSUE_SELF_INTERSECTING_OUTLINE,
        stroke_path_tessellation_issue_self_intersecting_outline,
    };

    #[test]
    fn returns_the_canonical_stroke_tessellation_code() {
        let code = stroke_path_tessellation_issue_self_intersecting_outline();
        assert_eq!(
            code,
            STROKE_PATH_TESSELLATION_ISSUE_SELF_INTERSECTING_OUTLINE
        );
        assert_eq!(code, 5);
    }
}
