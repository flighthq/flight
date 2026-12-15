//! flight-compiler: target-native

use std::sync::Arc;

use crate::common::{empty_text_format, format_ref};
use flight_textlayout::contract::*;

mod compute_text_layout_group_runs {
    use super::*;

    fn group(positions: &[f32], start: usize, end: usize) -> TextLayoutGroup {
        let mut out = create_text_layout_group(format_ref(empty_text_format()));
        out.positions = positions.to_vec();
        out.start_index = start;
        out.end_index = end;
        return out;
    }

    fn units(text: &str) -> Vec<u16> {
        return text.encode_utf16().collect();
    }

    fn run(start: usize, end: usize, x: f32) -> TextLayoutGroupRun {
        return TextLayoutGroupRun { end, start, x };
    }

    #[test]
    fn splits_a_group_at_each_tab_and_places_each_run_at_its_summed_advance() {
        let mut runs = Vec::new();
        // "ab\tcd": a and b advance 7, the tab advances to the 40 px stop, c starts at 40.
        compute_text_layout_group_runs(
            &mut runs,
            &units("ab\tcd"),
            &group(&[7.0, 7.0, 26.0, 7.0, 7.0], 0, 5),
        );
        assert_eq!(runs, [run(0, 2, 0.0), run(3, 5, 40.0)]);
    }

    #[test]
    fn starts_after_leading_and_repeated_tabs_and_yields_nothing_for_tabs_alone() {
        let mut runs = Vec::new();
        compute_text_layout_group_runs(
            &mut runs,
            &units("\t\tx"),
            &group(&[40.0, 40.0, 7.0], 0, 3),
        );
        assert_eq!(runs, [run(2, 3, 80.0)]);
        compute_text_layout_group_runs(&mut runs, &units("\t\t"), &group(&[40.0, 40.0], 0, 2));
        assert!(runs.is_empty());
    }

    #[test]
    fn counts_one_advance_per_code_point_across_a_surrogate_pair() {
        let mut runs = Vec::new();
        compute_text_layout_group_runs(
            &mut runs,
            &units("\u{1F600}\tz"),
            &group(&[20.0, 12.0, 7.0], 0, 4),
        );
        assert_eq!(runs, [run(0, 2, 0.0), run(3, 4, 32.0)]);
    }

    #[test]
    fn reads_only_the_group_range() {
        let mut runs = Vec::new();
        compute_text_layout_group_runs(&mut runs, &units("xx\tyy"), &group(&[7.0, 7.0], 3, 5));
        assert_eq!(runs, [run(3, 5, 0.0)]);
    }
}

mod create_text_layout_group {
    use super::*;

    #[test]
    fn initializes_with_zero_metrics() {
        let group = create_text_layout_group(format_ref(empty_text_format()));
        assert_eq!((group.start_index, group.end_index), (0, 0));
        assert_eq!(group.ascent, 0.0);
        assert_eq!(group.descent, 0.0);
        assert_eq!(group.height, 0.0);
        assert_eq!(group.leading, 0.0);
        assert_eq!(group.line_index, 0);
        assert_eq!(group.offset_x, 0.0);
        assert_eq!(group.offset_y, 0.0);
        assert_eq!(group.width, 0.0);
        assert!(group.positions.is_empty());
    }

    #[test]
    fn returns_a_new_object_each_call() {
        let format = format_ref(empty_text_format());
        let first = create_text_layout_group(format.clone());
        let mut second = create_text_layout_group(format);
        second.width = 1.0;
        assert_eq!(first.width, 0.0);
        assert_eq!(second.width, 1.0);
    }

    #[test]
    fn retains_the_required_format_and_accepts_assigned_indices_without_replacing_identity() {
        let format = format_ref(empty_text_format());
        let mut group = create_text_layout_group(format.clone());
        group.start_index = 3;
        group.end_index = 10;
        assert!(Arc::ptr_eq(&group.format, &format));
        assert_eq!(group.start_index, 3);
        assert_eq!(group.end_index, 10);
    }
}

mod initialize_text_layout_group {
    use super::*;

    #[test]
    fn is_the_construction_initializer_of_create_text_layout_group() {
        let second = format_ref(empty_text_format());
        let mut out = create_text_layout_group(format_ref(empty_text_format()));
        out.positions.push(3.0);
        initialize_text_layout_group(&mut out, second.clone());
        assert_eq!((out.start_index, out.end_index), (0, 0));
        out.start_index = 4;
        out.end_index = 9;
        assert_eq!((out.start_index, out.end_index), (4, 9));
        assert!(Arc::ptr_eq(&out.format, &second));
        assert!(out.positions.is_empty());
    }
}
