//! flight-compiler: target-native

//! flight-compiler: target-native
//! flight-compiler: root-only createTextLayoutGroup

use flight_entity::{Ref, allocate_entity};
use flight_textformat::TextFormat;

use crate::text_units::utf16_code_point_len;
use crate::types::{TextLayoutGroup, TextLayoutGroupRun};

// flight-lint: allow(conform-params) Principalc0f9227c D23: retain the required defining format reference; authored range indices are assigned after construction
pub fn create_text_layout_group(format: Ref<TextFormat>) -> TextLayoutGroup {
    let mut out: TextLayoutGroup = allocate_entity();
    initialize_text_layout_group(&mut out, format);
    return out;
}

// flight-lint: allow(conform-params) Principalc0f9227c D23: construction retains the required format reference and initializes range defaults before authored assignment
pub fn initialize_text_layout_group(out: &mut TextLayoutGroup, format: Ref<TextFormat>) {
    out.ascent = 0.0;
    out.descent = 0.0;
    out.end_index = 0;
    out.format = format;
    out.height = 0.0;
    out.leading = 0.0;
    out.line_index = 0;
    out.offset_x = 0.0;
    out.offset_y = 0.0;
    out.positions.clear();
    out.start_index = 0;
    out.width = 0.0;
    return;
}

/// Writes the group's tab-free runs into `out` (TS `computeTextLayoutGroupRuns`). A run's x is summed
/// from the group's advances, so text after a tab lands on the layout's tab stop: a backend that drew
/// the whole group at once would substitute its own tab width. Draw each run at the group origin plus
/// its x.
pub fn compute_text_layout_group_runs(
    out: &mut Vec<TextLayoutGroupRun>,
    text: &[u16],
    group: &TextLayoutGroup,
) {
    out.clear();
    let end = group.end_index.min(text.len());
    let mut x = 0.0;
    let mut run: Option<(usize, f32)> = None;
    let mut advance = 0;
    let mut index = group.start_index.min(end);
    while index < end {
        if text[index] == 0x0009 {
            if let Some((start, run_x)) = run.take() {
                out.push(TextLayoutGroupRun {
                    end: index,
                    start,
                    x: run_x,
                });
            }
        } else if run.is_none() {
            run = Some((index, x));
        }
        x += group.positions.get(advance).copied().unwrap_or(0.0);
        advance += 1;
        index += utf16_code_point_len(text, index).min(end - index);
    }
    if let Some((start, run_x)) = run {
        out.push(TextLayoutGroupRun {
            end,
            start,
            x: run_x,
        });
    }
}
