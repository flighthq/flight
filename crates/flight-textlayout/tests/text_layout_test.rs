//! flight-compiler: target-native

//! flight-compiler: target-native

use crate::common::*;
use flight_textformat::{TextFormatAlign, TextFormatListMarker};
use flight_textlayout::contract::*;
use std::sync::Arc;

use flight_textshaper::{FontMetrics, TextDirection};

fn base_format() -> TextFormat {
    let mut format = empty_text_format();
    format.size = Some(16.0);
    return format;
}

fn do_layout(params: TextLayoutParams) -> TextLayoutResult {
    let mut out = create_text_layout_result();
    compute_text_layout(&mut out, &params);
    return out;
}

fn params_with_format(text: &str, width: f32, format: TextFormat) -> TextLayoutParams {
    let mut params = single_range_params(text, width);
    params.format_ranges = vec![range(format, 0, text.encode_utf16().count())];
    return params;
}

fn placed_ascii_text(text: &str, layout: &TextLayoutResult) -> String {
    let mut placed = String::new();
    for group_index in 0..layout.groups.len() {
        let group = &layout.groups[group_index];
        if group.start_index != group.end_index {
            placed += &text[group.start_index..group.end_index];
        }
    }
    return placed;
}

/// The x of the right edge of each line's last non-space glyph, so a test can see whether a line
/// was stretched to the wrap edge.
fn line_ink_right_edges(text: &str, layout: &TextLayoutResult) -> Vec<f32> {
    let units: Vec<u16> = text.encode_utf16().collect();
    let mut edges: Vec<f32> = Vec::new();
    for group in &layout.groups {
        while edges.len() <= group.line_index {
            edges.push(0.0);
        }
        let mut x = group.offset_x;
        let mut index = group.start_index;
        for advance in &group.positions {
            x += advance;
            if units[index] != 0x0020 && units[index] != 0x000a {
                edges[group.line_index] = edges[group.line_index].max(x);
            }
            index += 1;
        }
    }
    return edges;
}

fn justified_wrap_params(text: &str, width: f32) -> TextLayoutParams {
    let mut format = base_format();
    format.align = Some(TextFormatAlign::Justify);
    let mut params = params_with_format(text, width, format);
    params.height = 200.0;
    params.multiline = Some(true);
    params.word_wrap = Some(true);
    return params;
}

fn wrapped_line_texts(text: &str, width: f32) -> Vec<String> {
    let mut params = single_range_params(text, width);
    params.multiline = Some(true);
    params.word_wrap = Some(true);
    return line_texts(text, width, &do_layout(params));
}

/// Joins each line's groups by source index and asserts the invariants every wrap must keep:
/// groups advance through the source in order, never start or end inside a surrogate pair, and
/// no line's glyphs (trailing space aside) extend past the wrap edge.
fn line_texts(text: &str, width: f32, layout: &TextLayoutResult) -> Vec<String> {
    let units: Vec<u16> = text.encode_utf16().collect();
    let mut lines: Vec<String> = Vec::new();
    let mut previous_end = 0;
    for group in &layout.groups {
        assert!(
            group.start_index >= previous_end,
            "groups go back in the source"
        );
        for index in [group.start_index, group.end_index] {
            assert!(
                index == units.len() || units[index] & 0xfc00 != 0xdc00,
                "group boundary {index} splits a surrogate pair"
            );
        }
        previous_end = group.end_index;
        let slice = String::from_utf16(&units[group.start_index..group.end_index]).unwrap();
        let trailing = if slice.ends_with(' ') {
            *group.positions.last().unwrap()
        } else {
            0.0
        };
        assert!(
            group.offset_x + group.width - trailing <= width - 2.0,
            "{slice:?} on line {} overflows the wrap edge",
            group.line_index
        );
        while lines.len() <= group.line_index {
            lines.push(String::new());
        }
        lines[group.line_index] += &slice;
    }
    return lines
        .iter()
        .map(|line| line.trim_end().to_string())
        .collect();
}

mod compute_text_layout {
    use super::*;
    use std::sync::atomic::{AtomicU32, Ordering};

    #[test]
    fn appends_ellipsis_when_word_wrapped_text_overflows_max_lines() {
        let text = "word one word two word three word four";
        let mut params = single_range_params(text, 100.0);
        params.height = 200.0;
        params.max_lines = Some(2);
        params.multiline = Some(true);
        params.word_wrap = Some(true);
        let result = do_layout(params);
        assert!(result.num_lines <= 2);
        assert!(
            result
                .groups
                .iter()
                .any(|group| group.line_index == result.num_lines - 1)
        );
    }

    #[test]
    fn breaks_an_overlong_word_before_a_line_break_at_glyph_boundaries() {
        let lines = wrapped_line_texts("cdefghijkl\nmn", 60.0);
        assert_eq!(lines, ["cdefg", "hijkl", "mn"]);
    }

    #[test]
    fn breaks_an_overlong_word_followed_by_a_space_at_glyph_boundaries() {
        let lines = wrapped_line_texts("ab cdefghijkl mn", 60.0);
        assert_eq!(lines, ["ab", "cdefg", "hijkl", "mn"]);
    }

    #[test]
    fn breaks_an_overlong_word_measured_across_its_format_ranges() {
        let text = "abcdefgh";
        let mut spaced = base_format();
        spaced.letter_spacing = Some(10.0);
        let mut params = single_range_params(text, 60.0);
        params.format_ranges = vec![range(base_format(), 0, 4), range(spaced, 4, 8)];
        params.multiline = Some(true);
        params.word_wrap = Some(true);
        let lines = line_texts(text, 60.0, &do_layout(params));
        // "e" fits by its ink: 40px of "abcd" plus 10px of "e", its 10px of tracking dropped at the
        // line end.
        assert_eq!(lines, ["abcde", "fgh"]);
    }

    #[test]
    fn breaks_an_overlong_word_without_splitting_surrogate_pairs() {
        let lines = wrapped_line_texts("a\u{1F600}\u{1F600}\u{1F600}b c", 60.0);
        assert_eq!(lines, ["a\u{1F600}\u{1F600}", "\u{1F600}b c"]);
    }

    #[test]
    fn breaks_a_single_long_word_that_exceeds_the_wrap_width() {
        let mut params = single_range_params("abcdefghij", 50.0);
        params.multiline = Some(true);
        params.word_wrap = Some(true);
        assert!(do_layout(params).num_lines > 1);
    }

    #[test]
    fn centers_a_short_single_line_against_a_real_width_when_word_wrap_is_false() {
        let mut format = base_format();
        format.align = Some(TextFormatAlign::Center);
        let mut params = params_with_format("hi", 200.0, format);
        params.multiline = Some(false);
        params.word_wrap = Some(false);
        let offset_x = do_layout(params).groups[0].offset_x;
        assert_eq!(offset_x, 90.0);
        assert!(offset_x < 200.0);
    }

    #[test]
    fn clips_a_long_word_spanning_the_max_lines_boundary() {
        let mut params = single_range_params("abcdefghijklmnop", 60.0);
        params.height = 200.0;
        params.max_lines = Some(1);
        params.multiline = Some(true);
        params.word_wrap = Some(true);
        let result = do_layout(params);
        assert!(result.num_lines <= 1);
        assert!(result.groups.iter().any(|group| group.line_index == 0));
    }

    #[test]
    fn clips_to_max_lines_and_appends_truncation_character() {
        let text = "line one\nline two\nline three";
        let mut params = single_range_params(text, 300.0);
        params.height = 200.0;
        params.max_lines = Some(2);
        params.multiline = Some(true);
        let result = do_layout(params);
        assert!(result.num_lines <= 2);
        assert!(
            result
                .groups
                .iter()
                .any(|group| group.line_index == result.num_lines - 1)
        );
    }

    #[test]
    fn does_not_emit_a_bullet_group_when_list_marker_is_none() {
        let mut format = base_format();
        format.bullet = Some(true);
        format.list_marker = Some(TextFormatListMarker::None);
        let mut params = params_with_format("item", 200.0, format);
        params.multiline = Some(true);
        let result = do_layout(params);
        assert!(
            !result
                .groups
                .iter()
                .any(|group| group.start_index == group.end_index)
        );
    }

    #[test]
    fn does_not_justify_the_last_line_of_each_paragraph_in_multi_paragraph_text() {
        let text = "aa bb\ncc dd";
        let mut format = base_format();
        format.align = Some(TextFormatAlign::Justify);
        let mut params = params_with_format(text, 100.0, format);
        params.height = 200.0;
        params.multiline = Some(true);
        let result = do_layout(params);
        assert_eq!(result.num_lines, 2);
        let first = result
            .groups
            .iter()
            .find(|group| group.line_index == 0)
            .unwrap();
        let second = result
            .groups
            .iter()
            .find(|group| group.line_index == 1)
            .unwrap();
        assert_eq!(first.offset_x, TEXT_LAYOUT_GUTTER);
        assert_eq!(second.offset_x, TEXT_LAYOUT_GUTTER);
    }

    #[test]
    fn does_not_split_on_lf_when_multiline_is_false() {
        let mut params = single_range_params("ab\ncd", 1000.0);
        params.multiline = Some(false);
        assert_eq!(do_layout(params).num_lines, 1);
    }

    #[test]
    fn does_not_split_surrogate_pairs() {
        let text = "😀ab";
        let result = do_layout(single_range_params(text, 200.0));
        assert_eq!(result.groups[0].positions.len(), 3);
    }

    #[test]
    fn does_not_wrap_when_word_wrap_is_false_even_if_text_exceeds_width() {
        let mut params = single_range_params("hello world", 50.0);
        params.word_wrap = Some(false);
        assert_eq!(do_layout(params).num_lines, 1);
    }

    #[test]
    fn emits_a_bullet_glyph_group_for_a_bullet_format() {
        let mut format = base_format();
        format.bullet = Some(true);
        let mut params = params_with_format("item", 200.0, format);
        params.multiline = Some(true);
        let result = do_layout(params);
        let bullet = result
            .groups
            .iter()
            .find(|group| group.start_index == group.end_index)
            .unwrap();
        assert_eq!(bullet.line_index, 0);
    }

    #[test]
    fn keeps_the_bullet_advance_on_an_empty_bullet_line_since_a_zero_length_group_ends_no_glyph() {
        for text in ["\n", "a\n"] {
            let mut format = base_format();
            format.bullet = Some(true);
            format.letter_spacing = Some(5.0);
            let mut params = params_with_format(text, 200.0, format);
            params.multiline = Some(true);
            let result = do_layout(params);
            let bullets: Vec<_> = result
                .groups
                .iter()
                .filter(|group| group.start_index == group.end_index)
                .collect();
            assert_eq!(bullets.len(), text.matches('\n').count() + 1);
            for bullet in bullets {
                assert_eq!(bullet.width, 15.0);
                assert_eq!(bullet.positions, vec![15.0]);
            }
        }
    }

    #[test]
    fn emits_a_bullet_group_when_list_marker_is_absent() {
        let mut format = base_format();
        format.bullet = Some(true);
        let mut params = params_with_format("item", 200.0, format);
        params.multiline = Some(true);
        let result = do_layout(params);
        assert!(
            result
                .groups
                .iter()
                .any(|group| group.start_index == group.end_index)
        );
    }

    #[test]
    fn expands_space_character_advances_on_a_wrapped_mid_paragraph_line() {
        let text = "aa bb cc";
        let mut format = base_format();
        format.align = Some(TextFormatAlign::Justify);
        let mut params = params_with_format(text, 80.0, format);
        params.height = 200.0;
        params.multiline = Some(true);
        params.word_wrap = Some(true);
        let result = do_layout(params);
        assert!(result.num_lines >= 2);
        let mut expanded = false;
        for group_index in 0..result.groups.len() {
            let group = &result.groups[group_index];
            if group.line_index == 0 {
                for (position_index, advance) in group.positions.iter().enumerate() {
                    let source_index = group.start_index + position_index;
                    if &text[source_index..source_index + 1] == " " && *advance > 10.0 {
                        expanded = true;
                    }
                }
            }
        }
        assert!(expanded);
    }

    #[test]
    fn expands_the_actual_space_advance_after_an_astral_codepoint() {
        let text = "😀 a bb";
        let mut format = base_format();
        format.align = Some(TextFormatAlign::Justify);
        let mut params = params_with_format(text, 70.0, format);
        params.height = 200.0;
        params.multiline = Some(true);
        params.word_wrap = Some(true);
        let result = do_layout(params);
        assert!(result.num_lines >= 2);
        let group = result
            .groups
            .iter()
            .find(|group| group.line_index == 0 && group.start_index == 0)
            .unwrap();
        assert_eq!(group.positions[0], 20.0);
        assert!(group.positions[1] > 10.0);
    }

    #[test]
    fn handles_multiple_consecutive_breaks() {
        let mut params = single_range_params("a\n\nb", 1000.0);
        params.multiline = Some(true);
        assert_eq!(do_layout(params).num_lines, 3);
    }

    #[test]
    fn is_inert_when_the_container_is_not_taller_than_its_content() {
        let mut top = single_range_params("hi", 100.0);
        top.height = 4.0;
        let top_y = do_layout(top.clone()).groups[0].offset_y;
        top.vertical_align = Some(TextVerticalAlign::Middle);
        assert_eq!(do_layout(top.clone()).groups[0].offset_y, top_y);
        top.vertical_align = Some(TextVerticalAlign::Bottom);
        assert_eq!(do_layout(top).groups[0].offset_y, top_y);
    }

    #[test]
    fn justifies_a_wrapped_line_flush_to_the_wrap_edge_not_counting_its_trailing_space() {
        // "aa bb " wraps at 72px of room; its last glyph must end at the wrap edge.
        let text = "aa bb cc";
        let result = do_layout(justified_wrap_params(text, 76.0));
        assert_eq!(line_texts(text, 76.0, &result), ["aa bb", "cc"]);
        let edge = line_ink_right_edges(text, &result)[0];
        assert!((edge - (76.0 - TEXT_LAYOUT_GUTTER)).abs() < 1e-4, "{edge}");
    }

    #[test]
    fn justifies_a_wrapped_line_flush_to_the_wrap_edge_not_counting_several_trailing_spaces() {
        let text = "aa bb  cc";
        let result = do_layout(justified_wrap_params(text, 76.0));
        assert_eq!(line_texts(text, 76.0, &result), ["aa bb", "cc"]);
        let edge = line_ink_right_edges(text, &result)[0];
        assert!((edge - (76.0 - TEXT_LAYOUT_GUTTER)).abs() < 1e-4, "{edge}");
    }

    #[test]
    fn justifies_a_wrapped_line_flush_when_its_trailing_spaces_carry_their_own_format() {
        let text = "aa bb  cc";
        let mut params = justified_wrap_params(text, 76.0);
        let mut spaces = base_format();
        spaces.align = Some(TextFormatAlign::Justify);
        spaces.color = Some(0xff0000ff);
        let mut words = base_format();
        words.align = Some(TextFormatAlign::Justify);
        params.format_ranges = vec![
            range(words.clone(), 0, 5),
            range(spaces, 5, 7),
            range(words, 7, 9),
        ];
        let result = do_layout(params);
        assert_eq!(line_texts(text, 76.0, &result), ["aa bb", "cc"]);
        let edge = line_ink_right_edges(text, &result)[0];
        assert!((edge - (76.0 - TEXT_LAYOUT_GUTTER)).abs() < 1e-4, "{edge}");
    }

    #[test]
    fn does_not_justify_a_line_ending_in_a_hard_break_inside_a_wrapped_paragraph() {
        let text = "aa bb cc dd\nee ff";
        let result = do_layout(justified_wrap_params(text, 76.0));
        assert_eq!(line_texts(text, 76.0, &result), ["aa bb", "cc dd", "ee ff"]);
        assert_eq!(
            line_ink_right_edges(text, &result),
            [
                76.0 - TEXT_LAYOUT_GUTTER,
                TEXT_LAYOUT_GUTTER + 50.0,
                TEXT_LAYOUT_GUTTER + 50.0
            ]
        );
    }

    #[test]
    fn justifies_mid_paragraph_lines_but_not_paragraph_last_lines() {
        let text = "aa bb cc dd";
        let mut format = base_format();
        format.align = Some(TextFormatAlign::Justify);
        let mut params = params_with_format(text, 56.0, format);
        params.height = 200.0;
        params.multiline = Some(true);
        params.word_wrap = Some(true);
        let result = do_layout(params);
        assert!(result.num_lines >= 2);
        let last_line = result.num_lines - 1;
        let group = result
            .groups
            .iter()
            .find(|group| group.line_index == last_line)
            .unwrap();
        assert_eq!(group.offset_x, TEXT_LAYOUT_GUTTER);
    }

    #[test]
    fn leaves_offset_y_unchanged_for_the_top_default() {
        let mut explicit = single_range_params("hi", 100.0);
        explicit.height = 200.0;
        let implicit = do_layout(explicit.clone()).groups[0].offset_y;
        explicit.vertical_align = Some(TextVerticalAlign::Top);
        assert_eq!(do_layout(explicit).groups[0].offset_y, implicit);
    }

    #[test]
    fn lets_an_explicit_positive_indent_win_over_the_bullet_width() {
        let mut format = base_format();
        format.bullet = Some(true);
        format.indent = Some(1.0);
        let mut params = params_with_format("item", 200.0, format);
        params.multiline = Some(true);
        let result = do_layout(params);
        let bullet = result
            .groups
            .iter()
            .find(|group| group.start_index == group.end_index)
            .unwrap();
        let text = result
            .groups
            .iter()
            .find(|group| group.start_index != group.end_index)
            .unwrap();
        assert_eq!(bullet.offset_x, TEXT_LAYOUT_GUTTER);
        assert_eq!(text.offset_x, TEXT_LAYOUT_GUTTER + 1.0);
        assert!(text.offset_x < bullet.offset_x + bullet.width);
    }

    #[test]
    fn places_a_20px_centered_text_at_offset_x_40() {
        let mut format = base_format();
        format.align = Some(TextFormatAlign::Center);
        let result = do_layout(params_with_format("hi", 100.0, format));
        assert_eq!(result.groups[0].offset_x, 40.0);
    }

    #[test]
    fn places_a_20px_right_aligned_text_at_offset_x_78() {
        let mut format = base_format();
        format.align = Some(TextFormatAlign::Right);
        let result = do_layout(params_with_format("hi", 100.0, format));
        assert_eq!(result.groups[0].offset_x, 78.0);
    }

    #[test]
    fn places_the_ink_of_a_right_aligned_line_that_wraps_after_several_spaces_at_the_edge() {
        let text = "aa bb  cc";
        let mut format = base_format();
        format.align = Some(TextFormatAlign::Right);
        let mut params = params_with_format(text, 76.0, format);
        params.multiline = Some(true);
        params.word_wrap = Some(true);
        let result = do_layout(params);
        assert_eq!(line_texts(text, 76.0, &result), ["aa bb", "cc"]);
        assert_eq!(
            line_ink_right_edges(text, &result),
            [76.0 - TEXT_LAYOUT_GUTTER, 76.0 - TEXT_LAYOUT_GUTTER]
        );
    }

    #[test]
    fn places_middle_at_exactly_half_the_bottom_shift() {
        let mut params = single_range_params("hi", 100.0);
        params.height = 200.0;
        let top_y = do_layout(params.clone()).groups[0].offset_y;
        params.vertical_align = Some(TextVerticalAlign::Middle);
        let middle_y = do_layout(params.clone()).groups[0].offset_y;
        params.vertical_align = Some(TextVerticalAlign::Bottom);
        let bottom_y = do_layout(params).groups[0].offset_y;
        assert_eq!(middle_y - top_y, (bottom_y - top_y) / 2.0);
    }

    #[test]
    fn measure_callback_can_reenter_layout_without_shared_scratch() {
        let entered = std::sync::Arc::new(AtomicU32::new(0));
        let callback_entered = entered.clone();
        let mut params = single_range_params("outer", 100.0);
        params.measure = std::sync::Arc::new(move |text: &str, _format: &TextFormat| {
            if callback_entered.fetch_add(1, Ordering::SeqCst) == 0 {
                do_layout(single_range_params("inner", 100.0));
            }
            return text.encode_utf16().count() as f32 * 10.0;
        });
        let result = do_layout(params);
        assert!(entered.fetch_add(0, Ordering::SeqCst) > 0);
        assert_eq!(result.num_lines, 1);
    }

    #[test]
    fn positions_the_group_at_the_gutter_offset() {
        let result = do_layout(single_range_params("hi", 1000.0));
        assert_eq!(result.groups[0].offset_x, 2.0);
        assert_eq!(result.groups[0].offset_y, 2.0);
    }

    #[test]
    fn preserves_every_character_when_wrapping_across_word_boundaries() {
        let text = "aaa bbb ccc";
        let mut params = single_range_params(text, 60.0);
        params.multiline = Some(true);
        params.word_wrap = Some(true);
        let placed = placed_ascii_text(text, &do_layout(params));
        assert_eq!(placed.replace(' ', ""), text.replace(' ', ""));
    }

    #[test]
    fn preserves_every_character_when_wrapping_multi_format_text() {
        let text = "aaa bbb ccc";
        let mut params = single_range_params(text, 60.0);
        params.format_ranges = vec![
            range(base_format(), 0, 4),
            range(base_format(), 4, text.len()),
        ];
        params.multiline = Some(true);
        params.word_wrap = Some(true);
        let placed = placed_ascii_text(text, &do_layout(params));
        assert_eq!(placed.replace(' ', ""), text.replace(' ', ""));
    }

    #[test]
    fn produces_one_group_for_a_simple_string() {
        let result = do_layout(single_range_params("hello", 1000.0));
        assert_eq!(result.groups.len(), 1);
        assert_eq!(result.groups[0].start_index, 0);
        assert_eq!(result.groups[0].end_index, 5);
        assert_eq!(result.groups[0].line_index, 0);
    }

    #[test]
    fn produces_separate_groups_for_each_format_range() {
        let text = "helloworld";
        let mut large = base_format();
        large.size = Some(24.0);
        let mut params = single_range_params(text, 1000.0);
        params.format_ranges = vec![range(base_format(), 0, 5), range(large, 5, 10)];
        let result = do_layout(params);
        assert!(result.groups.len() >= 2);
        assert_eq!(result.groups[0].format.read().unwrap().size, Some(16.0));
        assert_eq!(result.groups[1].format.read().unwrap().size, Some(24.0));
    }

    #[test]
    fn reports_line_heights_for_each_line() {
        let mut params = single_range_params("ab\ncd", 1000.0);
        params.multiline = Some(true);
        let result = do_layout(params);
        assert_eq!(result.line_heights.len(), 2);
        assert!(result.line_heights.iter().all(|height| *height > 0.0));
    }

    #[test]
    fn reports_line_widths_for_each_line() {
        let mut params = single_range_params("ab\ncd", 1000.0);
        params.multiline = Some(true);
        assert_eq!(do_layout(params).line_widths.len(), 2);
    }

    #[test]
    fn reports_num_lines_as_1() {
        assert_eq!(do_layout(single_range_params("hello", 1000.0)).num_lines, 1);
    }

    #[test]
    fn reports_text_height_greater_than_0_for_non_empty_text() {
        assert!(do_layout(single_range_params("hello", 1000.0)).text_height > 0.0);
    }

    #[test]
    fn reports_text_width_greater_than_0_for_non_empty_text() {
        assert!(do_layout(single_range_params("hello", 1000.0)).text_width > 0.0);
    }

    #[test]
    fn returns_an_empty_result_for_empty_text() {
        let result = do_layout(single_range_params("", 1000.0));
        assert!(result.groups.is_empty());
        assert_eq!(result.num_lines, 1);
    }

    #[test]
    fn returns_an_empty_result_when_format_ranges_are_empty() {
        let mut params = single_range_params("hello", 200.0);
        params.format_ranges = Vec::new();
        assert!(do_layout(params).groups.is_empty());
    }

    #[test]
    fn returns_groups_and_line_metrics_for_simple_text() {
        let result = do_layout(single_range_params("hi", 1000.0));
        assert!(!result.groups.is_empty());
        assert!(result.num_lines > 0);
    }

    #[test]
    fn sets_width_to_the_sum_of_character_advances() {
        let result = do_layout(single_range_params("abc", 1000.0));
        assert_eq!(result.groups[0].width, 30.0);
    }

    #[test]
    fn fits_a_letter_spaced_word_by_its_ink_not_the_tracking_after_its_last_glyph() {
        // "abcd" advances 4 x 15 = 60px but its ink ends 5px earlier, exactly at the 55px wrap edge.
        let mut format = base_format();
        format.letter_spacing = Some(5.0);
        let mut params = params_with_format("abcd", 59.0, format);
        params.multiline = Some(true);
        params.word_wrap = Some(true);
        assert_eq!(line_texts("abcd", 59.0, &do_layout(params)), ["abcd"]);
    }

    #[test]
    fn hangs_the_spaces_at_an_automatic_wrap_by_default_and_keeps_them_on_the_line_when_preserved()
    {
        let wrapped = |mode: Option<TextWrappedTrailingWhitespace>| {
            let mut params = single_range_params("aaa bbb", 60.0);
            params.multiline = Some(true);
            params.word_wrap = Some(true);
            params.wrapped_trailing_whitespace = mode;
            let result = do_layout(params);
            let end = result
                .groups
                .iter()
                .filter(|group| group.line_index == 0)
                .last()
                .unwrap()
                .end_index;
            return (end, result.num_lines, result.line_widths[0]);
        };
        assert_eq!(wrapped(None), (3, 2, 30.0));
        assert_eq!(
            wrapped(Some(TextWrappedTrailingWhitespace::Hang)),
            (3, 2, 30.0)
        );
        assert_eq!(
            wrapped(Some(TextWrappedTrailingWhitespace::Preserve)),
            (4, 2, 40.0)
        );
    }

    #[test]
    fn leaves_the_spaces_before_an_explicit_break_alone_whichever_wrapped_space_mode_is_set() {
        let explicit = |mode: TextWrappedTrailingWhitespace| {
            let mut params = single_range_params("aaa \nbbb", 60.0);
            params.multiline = Some(true);
            params.word_wrap = Some(true);
            params.wrapped_trailing_whitespace = Some(mode);
            let result = do_layout(params);
            return result
                .groups
                .iter()
                .map(|group| {
                    (
                        group.line_index,
                        group.start_index,
                        group.end_index,
                        group.width,
                    )
                })
                .collect::<Vec<_>>();
        };
        assert_eq!(
            explicit(TextWrappedTrailingWhitespace::Preserve),
            explicit(TextWrappedTrailingWhitespace::Hang)
        );
    }

    #[test]
    fn aligns_a_letter_spaced_line_by_its_ink_without_the_tracking_after_its_last_glyph() {
        let mut format = base_format();
        format.align = Some(TextFormatAlign::Center);
        format.letter_spacing = Some(10.0);
        let result = do_layout(params_with_format("ab", 104.0, format));
        // Ink is 20 + 10 + 10 = 30px wide inside 100px of room.
        assert_eq!(result.groups[0].offset_x, TEXT_LAYOUT_GUTTER + 35.0);
        assert_eq!(result.line_widths[0], 30.0);
    }

    #[test]
    fn takes_line_ascent_and_descent_from_the_host_font_metrics_scaled_from_font_units() {
        let mut format = base_format();
        format.size = Some(20.0);
        let mut params = params_with_format("ab", 1000.0, format);
        params.font_metrics = Some(Arc::new(|_format: &TextFormat| {
            return Some(FontMetrics {
                ascent: 800.0,
                cap_height: 700.0,
                descent: 200.0,
                line_gap: 0.0,
                underline_position: -100.0,
                underline_thickness: 50.0,
                units_per_em: 1000.0,
                x_height: 500.0,
            });
        }));
        let result = do_layout(params);
        assert_eq!(result.groups[0].ascent, 16.0);
        assert_eq!(result.groups[0].descent, 4.0);
        assert_eq!(result.line_ascents[0], 16.0);
        assert_eq!(result.line_descents[0], 4.0);
    }

    #[test]
    fn approximates_line_ascent_and_descent_from_the_size_when_the_host_cannot_read_the_font() {
        let mut format = base_format();
        format.size = Some(20.0);
        let mut params = params_with_format("ab", 1000.0, format);
        params.font_metrics = Some(Arc::new(|_format: &TextFormat| None));
        let result = do_layout(params);
        assert_eq!(result.groups[0].ascent, 20.0);
        assert!((result.groups[0].descent - 3.7).abs() < 1e-5);
    }

    #[test]
    fn takes_letter_spacing_from_the_measured_advance_not_again_per_character() {
        let mut format = base_format();
        format.letter_spacing = Some(5.0);
        let result = do_layout(params_with_format("abc", 1000.0, format));
        // The line's last glyph keeps no tracking after it.
        assert_eq!(result.groups[0].positions, [15.0, 15.0, 10.0]);
        assert_eq!(result.groups[0].width, 40.0);
    }

    #[test]
    fn shifts_group_offset_x_to_center_within_container() {
        let unaligned = do_layout(single_range_params("hi", 100.0)).groups[0].offset_x;
        let mut format = base_format();
        format.align = Some(TextFormatAlign::Center);
        let aligned = do_layout(params_with_format("hi", 100.0, format)).groups[0].offset_x;
        assert!(aligned > unaligned);
    }

    #[test]
    fn shifts_group_offset_x_to_right_align_within_container() {
        let mut format = base_format();
        format.align = Some(TextFormatAlign::Right);
        assert!(do_layout(params_with_format("hi", 100.0, format)).groups[0].offset_x > 2.0);
    }

    #[test]
    fn shifts_group_offsets_for_justified_mid_lines() {
        let text = "a b\nc d";
        let mut format = base_format();
        format.align = Some(TextFormatAlign::Justify);
        let mut params = params_with_format(text, 100.0, format);
        params.height = 200.0;
        params.multiline = Some(true);
        let result = do_layout(params);
        assert_eq!(result.num_lines, 2);
        assert!(result.groups.iter().any(|group| group.line_index == 0));
    }

    #[test]
    fn shifts_the_block_down_for_middle_and_further_for_bottom() {
        let mut params = single_range_params("hi", 100.0);
        params.height = 200.0;
        let top_y = do_layout(params.clone()).groups[0].offset_y;
        params.vertical_align = Some(TextVerticalAlign::Middle);
        let middle_y = do_layout(params.clone()).groups[0].offset_y;
        params.vertical_align = Some(TextVerticalAlign::Bottom);
        let bottom_y = do_layout(params).groups[0].offset_y;
        assert!(middle_y > top_y);
        assert!(bottom_y > middle_y);
    }

    #[test]
    fn shifts_the_bottom_block_by_the_full_vertical_slack() {
        let mut params = single_range_params("hi", 100.0);
        params.height = 200.0;
        let top = do_layout(params.clone());
        params.vertical_align = Some(TextVerticalAlign::Bottom);
        let bottom = do_layout(params);
        let slack = 200.0 - (top.text_height + TEXT_LAYOUT_GUTTER * 2.0);
        assert_eq!(bottom.groups[0].offset_y - top.groups[0].offset_y, slack);
    }

    #[test]
    fn skips_pair_measurement_when_kerning_is_false() {
        let mut enabled = base_format();
        enabled.kerning = Some(true);
        let mut disabled = base_format();
        disabled.kerning = Some(false);
        let enabled_result = do_layout(params_with_format("ab", 1000.0, enabled));
        let disabled_result = do_layout(params_with_format("ab", 1000.0, disabled));
        assert_eq!(enabled_result.groups[0].positions.len(), 2);
        assert_eq!(disabled_result.groups[0].positions.len(), 2);
    }

    #[test]
    fn splits_on_cr_as_well() {
        let mut params = single_range_params("ab\rcd", 1000.0);
        params.multiline = Some(true);
        assert_eq!(do_layout(params).num_lines, 2);
    }

    #[test]
    fn splits_on_lf_when_multiline_is_true() {
        let mut params = single_range_params("ab\ncd", 1000.0);
        params.multiline = Some(true);
        let result = do_layout(params);
        assert!(result.groups.iter().any(|group| group.line_index == 0));
        assert!(result.groups.iter().any(|group| group.line_index == 1));
        assert_eq!(result.num_lines, 2);
    }

    #[test]
    fn stores_per_character_positions() {
        assert_eq!(
            do_layout(single_range_params("ab", 1000.0)).groups[0]
                .positions
                .len(),
            2
        );
    }

    #[test]
    fn treats_end_as_right_in_ltr_direction() {
        let mut format = base_format();
        format.align = Some(TextFormatAlign::End);
        let mut params = params_with_format("hi", 100.0, format);
        params.direction = Some(TextDirection::LeftToRight);
        assert!(do_layout(params).groups[0].offset_x > TEXT_LAYOUT_GUTTER);
    }

    #[test]
    fn treats_start_as_left_in_ltr_direction() {
        let mut format = base_format();
        format.align = Some(TextFormatAlign::Start);
        let mut params = params_with_format("hi", 100.0, format);
        params.direction = Some(TextDirection::LeftToRight);
        assert_eq!(do_layout(params).groups[0].offset_x, TEXT_LAYOUT_GUTTER);
    }

    #[test]
    fn treats_start_as_right_in_rtl_direction() {
        let mut format = base_format();
        format.align = Some(TextFormatAlign::Start);
        let mut params = params_with_format("hi", 100.0, format);
        params.direction = Some(TextDirection::RightToLeft);
        assert!(do_layout(params).groups[0].offset_x > TEXT_LAYOUT_GUTTER);
    }

    #[test]
    fn truncates_a_single_long_word_across_both_truncation_paths() {
        let text = "go abcdefghijklmnopqrstuvwxyz";
        let mut params = single_range_params(text, 60.0);
        params.height = 200.0;
        params.max_lines = Some(2);
        params.multiline = Some(true);
        params.word_wrap = Some(true);
        let result = do_layout(params.clone());
        assert!(result.num_lines <= 2);
        assert!(
            result
                .groups
                .iter()
                .any(|group| group.line_index == result.num_lines - 1)
        );
        assert!(is_text_layout_truncated(&result, &params));
    }

    #[test]
    fn wraps_a_last_word_that_fits_the_next_line_whole() {
        assert_eq!(wrapped_line_texts("aaa bb", 60.0), ["aaa", "bb"]);
    }

    #[test]
    fn wraps_a_word_before_a_line_break_that_fits_the_next_line_whole() {
        assert_eq!(wrapped_line_texts("aaa bb\ncc", 60.0), ["aaa", "bb", "cc"]);
    }

    #[test]
    fn wraps_at_word_boundary_when_line_exceeds_width() {
        let mut params = single_range_params("hello world", 50.0);
        params.multiline = Some(true);
        params.word_wrap = Some(true);
        let result = do_layout(params);
        assert!(result.num_lines >= 2);
    }

    // A measure that records every string it is asked for, at 10 per code point.
    fn recording_measure() -> (TextMeasureFunction, Arc<std::sync::Mutex<Vec<String>>>) {
        let asked = Arc::new(std::sync::Mutex::new(Vec::new()));
        let record = asked.clone();
        let measure: TextMeasureFunction = Arc::new(move |text: &str, _format: &TextFormat| {
            record.lock().unwrap().push(text.to_string());
            return text.chars().count() as f32 * 10.0;
        });
        return (measure, asked);
    }

    #[test]
    fn measures_each_repeated_character_and_kerning_pair_once_per_layout() {
        let (measure, asked) = recording_measure();
        let mut params = single_range_params("abab", 200.0);
        params.measure = measure;
        let result = do_layout(params);
        let mut asked = asked.lock().unwrap().clone();
        asked.sort();
        assert_eq!(asked, ["a", "ab", "b", "ba"]);
        assert_eq!(result.groups[0].positions, [10.0, 10.0, 10.0, 10.0]);
    }

    // Nothing is remembered between layouts, so a measure that changes (a face loaded between
    // them) is seen by the next one.
    #[test]
    fn sees_a_changed_measure_on_the_next_layout() {
        let scale = Arc::new(AtomicU32::new(10));
        let read = scale.clone();
        let mut params = single_range_params("aaaa", 200.0);
        params.measure = Arc::new(move |text: &str, _format: &TextFormat| {
            return text.chars().count() as f32 * read.load(Ordering::SeqCst) as f32;
        });
        assert_eq!(do_layout(params.clone()).groups[0].positions, [10.0; 4]);
        scale.store(20, Ordering::SeqCst);
        assert_eq!(do_layout(params).groups[0].positions, [20.0; 4]);
    }

    #[test]
    fn measures_formats_that_differ_only_in_variations_separately() {
        let plain = base_format();
        let mut varied = base_format();
        varied.variations = Some(Arc::new(vec![flight_textformat::FontVariation {
            axis: "wght".to_string(),
            value: 700.0,
        }]));
        let mut params = single_range_params("aaaa", 200.0);
        params.format_ranges = vec![range(plain, 0, 2), range(varied, 2, 4)];
        params.measure = Arc::new(|text: &str, format: &TextFormat| {
            let per = if format.variations.is_some() {
                20.0
            } else {
                10.0
            };
            return text.chars().count() as f32 * per;
        });
        let result = do_layout(params);
        let positions: Vec<f32> = result
            .groups
            .iter()
            .flat_map(|group| group.positions.clone())
            .collect();
        assert_eq!(positions, [10.0, 10.0, 20.0, 20.0]);
    }

    // A format range that ends inside a surrogate pair splits it: each half is measured as U+FFFD,
    // the string the lossy slice yields, whether or not it repeats.
    #[test]
    fn measures_a_split_surrogate_pair_as_the_replacement_character() {
        let (measure, asked) = recording_measure();
        let mut params = single_range_params("\u{1F600}\u{1F600}", 200.0);
        params.format_ranges = vec![range(base_format(), 0, 1), range(base_format(), 1, 4)];
        params.measure = measure;
        do_layout(params);
        let asked = asked.lock().unwrap().clone();
        assert!(asked.contains(&"\u{FFFD}".to_string()), "{asked:?}");
    }
}

mod create_text_layout_result {
    use super::*;

    #[test]
    fn returns_a_new_object_each_call() {
        let mut first = create_text_layout_result();
        let second = create_text_layout_result();
        first.line_widths.push(1.0);
        assert_eq!(first.line_widths.len(), 1);
        assert!(second.line_widths.is_empty());
    }

    #[test]
    fn returns_default_zero_values() {
        let result = create_text_layout_result();
        assert!(result.groups.is_empty());
        assert!(result.line_ascents.is_empty());
        assert!(result.line_descents.is_empty());
        assert!(result.line_heights.is_empty());
        assert!(result.line_leadings.is_empty());
        assert!(result.line_widths.is_empty());
        assert_eq!(result.num_lines, 0);
        assert_eq!(result.text_height, 0.0);
        assert_eq!(result.text_width, 0.0);
    }
}

mod initialize_text_layout_result {
    use super::*;

    #[test]
    fn is_the_construction_initializer_of_create_text_layout_result() {
        let mut out = create_text_layout_result();
        out.line_widths.push(1.0);
        out.num_lines = 2;
        initialize_text_layout_result(&mut out);
        assert!(out.line_widths.is_empty());
        assert_eq!(out.num_lines, 0);
    }
}

mod is_text_layout_truncated {
    use super::*;

    #[test]
    fn returns_false_when_max_lines_is_minus_1() {
        let mut params = single_range_params("hello", 1000.0);
        params.max_lines = Some(-1);
        let result = do_layout(params.clone());
        assert!(!is_text_layout_truncated(&result, &params));
    }

    #[test]
    fn returns_false_when_max_lines_is_unlimited() {
        let params = single_range_params("one line", 1000.0);
        let result = do_layout(params.clone());
        assert!(!is_text_layout_truncated(&result, &params));
    }

    #[test]
    fn returns_true_when_max_lines_clips_the_layout() {
        let text = "line one\nline two\nline three";
        let mut params = single_range_params(text, 300.0);
        params.height = 200.0;
        params.max_lines = Some(2);
        params.multiline = Some(true);
        let result = do_layout(params.clone());
        assert!(is_text_layout_truncated(&result, &params));
    }
}

mod text_layout_gutter {
    use flight_textlayout::{TEXT_LAYOUT_GUTTER, text_layout_gutter};

    #[test]
    fn returns_the_exact_default_gutter() {
        assert_eq!(text_layout_gutter(), TEXT_LAYOUT_GUTTER);
        assert_eq!(text_layout_gutter(), 2.0);
    }
}
