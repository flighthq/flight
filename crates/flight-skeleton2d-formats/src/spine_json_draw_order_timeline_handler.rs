//! flight-compiler: target-native

use crate::spine_parse::parse_spine_draw_order_timeline;
use crate::types::{JsonRecord, SpineJsonTimelineContext};

pub const SPINE_JSON_DRAW_ORDER_TIMELINE_READER: for<'a, 'b> fn(
    &mut SpineJsonTimelineContext<'a, 'b>,
    &str,
    &JsonRecord,
) = spine_json_draw_order_timeline_handler;

pub fn spine_json_draw_order_timeline_handler(
    context: &mut SpineJsonTimelineContext<'_, '_>,
    _anim_name: &str,
    anim_entry: &JsonRecord,
) {
    context.draw_order = parse_spine_draw_order_timeline(
        anim_entry
            .get("drawOrder")
            .or_else(|| anim_entry.get("draworder")),
        &context.section.slots,
        context.section.diagnostics.as_deref_mut(),
    );
}
