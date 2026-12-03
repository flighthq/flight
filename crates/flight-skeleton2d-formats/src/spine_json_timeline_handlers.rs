//! flight-compiler: target-native

use std::sync::Arc;

use crate::spine_json_bone_timeline_handler::SPINE_JSON_BONE_TIMELINE_READER;
use crate::spine_json_draw_order_timeline_handler::SPINE_JSON_DRAW_ORDER_TIMELINE_READER;
use crate::spine_json_registry::register_spine_json_timeline_handler;
use crate::spine_json_slot_timeline_handler::SPINE_JSON_SLOT_TIMELINE_READER;
use crate::spine_json_stub_handlers::{
    SPINE_JSON_DEFORM_TIMELINE_READER, SPINE_JSON_EVENT_TIMELINE_READER,
    SPINE_JSON_IK_TIMELINE_READER, SPINE_JSON_PATH_TIMELINE_READER,
    SPINE_JSON_TRANSFORM_TIMELINE_READER,
};
use crate::types::*;

pub const SPINE_JSON_ALL_TIMELINE_HANDLERS: [for<'a, 'b> fn(
    &mut SpineJsonTimelineContext<'a, 'b>,
    &str,
    &JsonRecord,
); 8] = [
    SPINE_JSON_BONE_TIMELINE_READER,
    SPINE_JSON_SLOT_TIMELINE_READER,
    SPINE_JSON_DEFORM_TIMELINE_READER,
    SPINE_JSON_DRAW_ORDER_TIMELINE_READER,
    SPINE_JSON_EVENT_TIMELINE_READER,
    SPINE_JSON_IK_TIMELINE_READER,
    SPINE_JSON_PATH_TIMELINE_READER,
    SPINE_JSON_TRANSFORM_TIMELINE_READER,
];

pub fn register_spine_json_timeline_handlers(registry: &mut SpineJsonRegistry) {
    for (kind, handler) in [
        (
            SPINE_TIMELINE_KIND_BONE,
            SPINE_JSON_ALL_TIMELINE_HANDLERS[0],
        ),
        (
            SPINE_TIMELINE_KIND_SLOT,
            SPINE_JSON_ALL_TIMELINE_HANDLERS[1],
        ),
        (
            SPINE_TIMELINE_KIND_DEFORM,
            SPINE_JSON_ALL_TIMELINE_HANDLERS[2],
        ),
        (
            SPINE_TIMELINE_KIND_DRAW_ORDER,
            SPINE_JSON_ALL_TIMELINE_HANDLERS[3],
        ),
        (
            SPINE_TIMELINE_KIND_EVENT,
            SPINE_JSON_ALL_TIMELINE_HANDLERS[4],
        ),
        (SPINE_TIMELINE_KIND_IK, SPINE_JSON_ALL_TIMELINE_HANDLERS[5]),
        (
            SPINE_TIMELINE_KIND_PATH,
            SPINE_JSON_ALL_TIMELINE_HANDLERS[6],
        ),
        (
            SPINE_TIMELINE_KIND_TRANSFORM,
            SPINE_JSON_ALL_TIMELINE_HANDLERS[7],
        ),
    ] {
        register_spine_json_timeline_handler(registry, kind, Arc::new(handler));
    }
}
