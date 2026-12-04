//! flight-compiler: target-native

use crate::dragon_bones_parse_helpers::skip_crumb_dragon_bones_group;
use crate::types::{DragonBonesSectionContext, DragonBonesTimelineContext, JsonRecord};

pub const DRAGON_BONES_DEFORM_TIMELINE_READER: for<'a, 'b> fn(
    &mut DragonBonesTimelineContext<'a, 'b>,
    &str,
    &JsonRecord,
) = dragon_bones_deform_timeline_handler;

pub fn dragon_bones_deform_timeline_handler(
    context: &mut DragonBonesTimelineContext<'_, '_>,
    _anim_name: &str,
    anim_entry: &JsonRecord,
) {
    skip_crumb_dragon_bones_group(
        context.section.diagnostics.as_deref_mut(),
        anim_entry.get("ffd"),
        "dragonbones.deform-timeline-unsupported",
    );
}

pub const DRAGON_BONES_IK_CONSTRAINTS_SECTION_READER: for<'a> fn(
    &mut DragonBonesSectionContext<'a>,
) = dragon_bones_ik_constraints_section_handler;

pub fn dragon_bones_ik_constraints_section_handler(context: &mut DragonBonesSectionContext<'_>) {
    skip_crumb_dragon_bones_group(
        context.diagnostics.as_deref_mut(),
        context.armature.get("ik"),
        "dragonbones.ik-constraint-unsupported",
    );
}

pub const DRAGON_BONES_IK_TIMELINE_READER: for<'a, 'b> fn(
    &mut DragonBonesTimelineContext<'a, 'b>,
    &str,
    &JsonRecord,
) = dragon_bones_ik_timeline_handler;

pub fn dragon_bones_ik_timeline_handler(
    context: &mut DragonBonesTimelineContext<'_, '_>,
    _anim_name: &str,
    anim_entry: &JsonRecord,
) {
    skip_crumb_dragon_bones_group(
        context.section.diagnostics.as_deref_mut(),
        anim_entry.get("ik"),
        "dragonbones.ik-timeline-unsupported",
    );
}

pub const DRAGON_BONES_Z_ORDER_TIMELINE_READER: for<'a, 'b> fn(
    &mut DragonBonesTimelineContext<'a, 'b>,
    &str,
    &JsonRecord,
) = dragon_bones_z_order_timeline_handler;

pub fn dragon_bones_z_order_timeline_handler(
    context: &mut DragonBonesTimelineContext<'_, '_>,
    _anim_name: &str,
    anim_entry: &JsonRecord,
) {
    skip_crumb_dragon_bones_group(
        context.section.diagnostics.as_deref_mut(),
        anim_entry.get("zOrder"),
        "dragonbones.zorder-timeline-unsupported",
    );
}
