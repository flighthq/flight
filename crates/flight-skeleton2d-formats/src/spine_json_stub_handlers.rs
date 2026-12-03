//! flight-compiler: target-native

use crate::spine_parse_helpers::skip_crumb_spine_timeline_group;
use crate::types::{JsonRecord, SpineJsonSectionContext, SpineJsonTimelineContext};

pub const SPINE_JSON_DEFORM_TIMELINE_READER: for<'a, 'b> fn(
    &mut SpineJsonTimelineContext<'a, 'b>,
    &str,
    &JsonRecord,
) = spine_json_deform_timeline_handler;

pub const SPINE_JSON_EVENT_TIMELINE_READER: for<'a, 'b> fn(
    &mut SpineJsonTimelineContext<'a, 'b>,
    &str,
    &JsonRecord,
) = spine_json_event_timeline_handler;

pub const SPINE_JSON_EVENTS_SECTION_READER: for<'a> fn(&mut SpineJsonSectionContext<'a>) =
    spine_json_events_section_handler;

pub const SPINE_JSON_IK_CONSTRAINTS_SECTION_READER: for<'a> fn(&mut SpineJsonSectionContext<'a>) =
    spine_json_ik_constraints_section_handler;

pub const SPINE_JSON_IK_TIMELINE_READER: for<'a, 'b> fn(
    &mut SpineJsonTimelineContext<'a, 'b>,
    &str,
    &JsonRecord,
) = spine_json_ik_timeline_handler;

pub const SPINE_JSON_PATH_CONSTRAINTS_SECTION_READER: for<'a> fn(&mut SpineJsonSectionContext<'a>) =
    spine_json_path_constraints_section_handler;

pub const SPINE_JSON_PATH_TIMELINE_READER: for<'a, 'b> fn(
    &mut SpineJsonTimelineContext<'a, 'b>,
    &str,
    &JsonRecord,
) = spine_json_path_timeline_handler;

pub const SPINE_JSON_TRANSFORM_CONSTRAINTS_SECTION_READER: for<'a> fn(
    &mut SpineJsonSectionContext<'a>,
) = spine_json_transform_constraints_section_handler;

pub const SPINE_JSON_TRANSFORM_TIMELINE_READER: for<'a, 'b> fn(
    &mut SpineJsonTimelineContext<'a, 'b>,
    &str,
    &JsonRecord,
) = spine_json_transform_timeline_handler;

pub fn spine_json_deform_timeline_handler(
    context: &mut SpineJsonTimelineContext<'_, '_>,
    _anim_name: &str,
    anim_entry: &JsonRecord,
) {
    skip_crumb_spine_timeline_group(
        context.section.diagnostics.as_deref_mut(),
        anim_entry.get("deform"),
        "spine.deform-timeline-unsupported",
    );
}

pub fn spine_json_event_timeline_handler(
    context: &mut SpineJsonTimelineContext<'_, '_>,
    _anim_name: &str,
    anim_entry: &JsonRecord,
) {
    skip_crumb_spine_timeline_group(
        context.section.diagnostics.as_deref_mut(),
        anim_entry.get("events"),
        "spine.event-timeline-unsupported",
    );
}

pub fn spine_json_events_section_handler(_context: &mut SpineJsonSectionContext<'_>) {}

pub fn spine_json_ik_constraints_section_handler(_context: &mut SpineJsonSectionContext<'_>) {}

pub fn spine_json_ik_timeline_handler(
    context: &mut SpineJsonTimelineContext<'_, '_>,
    _anim_name: &str,
    anim_entry: &JsonRecord,
) {
    skip_crumb_spine_timeline_group(
        context.section.diagnostics.as_deref_mut(),
        anim_entry.get("ik"),
        "spine.ik-timeline-unsupported",
    );
}

pub fn spine_json_path_constraints_section_handler(_context: &mut SpineJsonSectionContext<'_>) {}

pub fn spine_json_path_timeline_handler(
    context: &mut SpineJsonTimelineContext<'_, '_>,
    _anim_name: &str,
    anim_entry: &JsonRecord,
) {
    skip_crumb_spine_timeline_group(
        context.section.diagnostics.as_deref_mut(),
        anim_entry.get("path"),
        "spine.path-timeline-unsupported",
    );
}

pub fn spine_json_transform_constraints_section_handler(
    _context: &mut SpineJsonSectionContext<'_>,
) {
}

pub fn spine_json_transform_timeline_handler(
    context: &mut SpineJsonTimelineContext<'_, '_>,
    _anim_name: &str,
    anim_entry: &JsonRecord,
) {
    skip_crumb_spine_timeline_group(
        context.section.diagnostics.as_deref_mut(),
        anim_entry.get("transform"),
        "spine.transform-timeline-unsupported",
    );
}
