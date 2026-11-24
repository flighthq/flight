//! flight-compiler: target-native

use flight_path::contract::*;

mod build_path_morph {
    use super::*;

    #[test]
    fn succeeds_for_compatible_closed_paths() {
        let mut start = create_path(Some(PathWinding::NonZero));
        append_path_rectangle(&mut start, 0.0, 0.0, 100.0, 100.0);
        let mut end = create_path(Some(PathWinding::NonZero));
        append_path_rectangle(&mut end, 50.0, 50.0, 200.0, 200.0);
        let result = build_path_morph(&start, &end);
        assert_eq!(result.issue, PathMorphCreationReason::Ok);
        assert!(result.morph.is_some());
    }

    #[test]
    fn returns_success_for_compatible_open_paths() {
        let mut start = create_path(Some(PathWinding::NonZero));
        append_path_move_to(&mut start, 0.0, 0.0);
        append_path_line_to(&mut start, 1.0, 0.0);
        let mut end = create_path(Some(PathWinding::NonZero));
        append_path_move_to(&mut end, 0.0, 0.0);
        append_path_line_to(&mut end, 2.0, 0.0);
        let result = build_path_morph(&start, &end);
        assert_eq!(result.issue, PathMorphCreationReason::Ok);
        assert!(result.morph.is_some());
    }

    #[test]
    fn fails_for_winding_mismatch() {
        let mut start = create_path(Some(PathWinding::NonZero));
        append_path_rectangle(&mut start, 0.0, 0.0, 100.0, 100.0);
        let mut end = create_path(Some(PathWinding::NonZero));
        end.winding = PathWinding::EvenOdd;
        append_path_rectangle(&mut end, 0.0, 0.0, 100.0, 100.0);
        let result = build_path_morph(&start, &end);
        assert_eq!(result.issue, PathMorphCreationReason::WindingMismatch);
        assert!(result.morph.is_none());
    }

    #[test]
    fn fails_for_contour_count_mismatch() {
        let mut start = create_path(Some(PathWinding::NonZero));
        append_path_rectangle(&mut start, 0.0, 0.0, 100.0, 100.0);
        let mut end = create_path(Some(PathWinding::NonZero));
        append_path_rectangle(&mut end, 0.0, 0.0, 100.0, 100.0);
        append_path_rectangle(&mut end, 200.0, 200.0, 50.0, 50.0);
        let result = build_path_morph(&start, &end);
        assert_eq!(result.issue, PathMorphCreationReason::ContourCountMismatch);
    }
}

mod initialize_path_morph {
    use super::*;

    #[test]
    fn writes_commands_data_and_winding() {
        let mut start = create_path(Some(PathWinding::NonZero));
        append_path_rectangle(&mut start, 0.0, 0.0, 10.0, 10.0);
        let mut end = create_path(Some(PathWinding::NonZero));
        append_path_rectangle(&mut end, 5.0, 5.0, 20.0, 20.0);
        let mut out = create_path_morph(&start, &end).unwrap();
        initialize_path_morph(
            &mut out,
            vec![1, 6],
            vec![0.0, 1.0],
            vec![2.0, 3.0],
            PathWinding::EvenOdd,
        );
        assert_eq!(out.commands, vec![1, 6]);
        assert_eq!(out.end_data, vec![0.0, 1.0]);
        assert_eq!(out.start_data, vec![2.0, 3.0]);
        assert_eq!(out.winding, PathWinding::EvenOdd);
    }
}

mod path_morph_issue_contour_closedness_mismatch {
    use flight_path::{
        PATH_MORPH_ISSUE_CONTOUR_CLOSEDNESS_MISMATCH, path_morph_issue_contour_closedness_mismatch,
    };

    #[test]
    fn returns_the_canonical_path_morph_code() {
        let code = path_morph_issue_contour_closedness_mismatch();
        assert_eq!(code, PATH_MORPH_ISSUE_CONTOUR_CLOSEDNESS_MISMATCH);
        assert_eq!(code, 3);
    }
}

mod path_morph_issue_contour_count_mismatch {
    use flight_path::{
        PATH_MORPH_ISSUE_CONTOUR_COUNT_MISMATCH, path_morph_issue_contour_count_mismatch,
    };

    #[test]
    fn returns_the_canonical_path_morph_code() {
        let code = path_morph_issue_contour_count_mismatch();
        assert_eq!(code, PATH_MORPH_ISSUE_CONTOUR_COUNT_MISMATCH);
        assert_eq!(code, 2);
    }
}

mod path_morph_issue_contour_orientation_mismatch {
    use flight_path::{
        PATH_MORPH_ISSUE_CONTOUR_ORIENTATION_MISMATCH,
        path_morph_issue_contour_orientation_mismatch,
    };

    #[test]
    fn returns_the_canonical_path_morph_code() {
        let code = path_morph_issue_contour_orientation_mismatch();
        assert_eq!(code, PATH_MORPH_ISSUE_CONTOUR_ORIENTATION_MISMATCH);
        assert_eq!(code, 4);
    }
}

mod path_morph_issue_none {
    use flight_path::{PATH_MORPH_ISSUE_NONE, path_morph_issue_none};

    #[test]
    fn returns_the_canonical_path_morph_code() {
        let code = path_morph_issue_none();
        assert_eq!(code, PATH_MORPH_ISSUE_NONE);
        assert_eq!(code, 0);
    }
}

mod path_morph_issue_winding_mismatch {
    use flight_path::{PATH_MORPH_ISSUE_WINDING_MISMATCH, path_morph_issue_winding_mismatch};

    #[test]
    fn returns_the_canonical_path_morph_code() {
        let code = path_morph_issue_winding_mismatch();
        assert_eq!(code, PATH_MORPH_ISSUE_WINDING_MISMATCH);
        assert_eq!(code, 1);
    }
}
