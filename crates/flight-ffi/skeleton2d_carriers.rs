//! The skeleton2d records C builds and reads: attachments, bones, slots, published constraints
//! and Spine draw-order moves.
//!
//! These records are not re-exported from the skeleton2d crate root, so the generic struct scan
//! projects no field accessors for them. Each attachment listed here gets a caller-owned
//! constructor at its canonical kind, each bone and slot one at its default fields, and each record
//! C can hold, built or returned, has its field accessors projected. A built attachment is
//! published into a shared `Attachment2DRef`, the identity a slot shows and deform offsets match. Accessors spell the owner as
//! every other record's do (`slot2_d`), which is how the bindings generator matches each accessor
//! family to its source field. A bone or slot list crosses as an array of record handles (see
//! `HANDLE_SLICE_RECORDS`).

use std::fmt::Write;

/// Contract-lane attachment records as (record, the kind function its constructor stamps).
const ATTACHMENT_RECORDS: &[(&str, &str)] = &[
    ("BoundingBoxAttachment2D", "bounding_box_attachment_2d_kind"),
    ("ClippingAttachment2D", "clipping_attachment_2d_kind"),
    ("MeshAttachment2D", "mesh_attachment_2d_kind"),
    ("PathAttachment2D", "path_attachment_2d_kind"),
    ("PointAttachment2D", "point_attachment_2d_kind"),
    ("RegionAttachment2D", "region_attachment_2d_kind"),
];

/// The shared attachment identity C holds once it publishes an attachment record.
const SHARED: &str = "flight_sdk::skeleton2d::contract::Attachment2DRef";

/// Contract-lane rig records as (record, constructor stem); each starts at its `Default` fields.
const RIG_RECORDS: &[(&str, &str)] = &[
    ("Bone2D", "bone_2d"),
    ("Slot2D", "slot_2d"),
    ("TransformInherit2D", "transform_inherit_2d"),
];

/// The `&[T]` record parameters that cross as an array of record handles, each cloned for the
/// call, because the record holds owned strings and shared handles C cannot lay out by value.
pub const HANDLE_SLICE_RECORDS: &[&str] = &[
    "Bone2D",
    "Skeleton2DConstraintRef",
    "Slot2D",
    "SpineDrawOrderMove",
];

/// Concrete constraint records as (record, publish stem); each publishes into a shared
/// `Skeleton2DConstraintRef`, the identity `solve_skeleton_2d_constraints` takes a list of.
const CONSTRAINT_RECORDS: &[(&str, &str)] = &[
    ("Skeleton2DIkConstraint", "skeleton_2d_ik_constraint"),
    ("Skeleton2DPathConstraint", "skeleton_2d_path_constraint"),
    (
        "Skeleton2DTransformConstraint",
        "skeleton_2d_transform_constraint",
    ),
];

/// The shared constraint identity C holds once it publishes a constraint record.
const SHARED_CONSTRAINT: &str = "flight_sdk::Skeleton2DConstraintRef";

/// Contract-lane records a skeleton2d function already returns, so only their fields need a C view.
const RETURNED_RECORDS: &[&str] = &["Skeleton2DClippingAttachmentSlotRange"];

/// Whether `record` is a contract-lane record whose field accessors project because C can hold it.
pub fn is_accessor_record(record: &str) -> bool {
    return RETURNED_RECORDS.contains(&record)
        || ATTACHMENT_RECORDS.iter().any(|(known, _)| *known == record)
        || RIG_RECORDS.iter().any(|(known, _)| *known == record);
}

/// The caller-owned constructor and free for every attachment, bone and slot record.
pub fn source() -> String {
    let mut out = String::new();
    for (record, kind) in ATTACHMENT_RECORDS {
        let stem = kind.strip_suffix("_kind").unwrap();
        let ty = format!("flight_sdk::skeleton2d::contract::{record}");
        writeln!(
            out,
            r#"#[doc = "flight-ffi contract|Creates a caller-owned {record} at its canonical kind and default fields. Fill its fields through its accessors before computing it."]
#[doc = "flight-ffi ownership|owned-return|flight_free_{stem}|{ty}"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_create_{stem}() -> *mut {ty} {{
    let mut attachment = {ty}::default();
    attachment.kind = String::from(flight_sdk::{kind}());
    Box::into_raw(Box::new(attachment))
}}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_free_{stem}(attachment: *mut {ty}) {{
    if !attachment.is_null() {{
        unsafe {{ drop(Box::from_raw(attachment)); }}
    }}
}}"#
        )
        .unwrap();
    }
    for (record, kind) in ATTACHMENT_RECORDS {
        let stem = kind.strip_suffix("_kind").unwrap();
        let ty = format!("flight_sdk::skeleton2d::contract::{record}");
        writeln!(
            out,
            r#"#[doc = "flight-ffi contract|Publishes a {record} C built as a shared Attachment2DRef, the identity a slot shows and its deform offsets are authored for. The record moves into the shared handle, so the caller no longer frees it; NULL returns NULL."]
#[doc = "ffi-param attachment: ownership transferred; do not use or free after call"]
#[doc = "flight-ffi ownership|owned-return|flight_free_attachment_2d_ref|{SHARED}"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_publish_{stem}(attachment: *mut {ty}) -> *mut {SHARED} {{
    if attachment.is_null() {{
        return std::ptr::null_mut();
    }}
    let attachment = unsafe {{ *Box::from_raw(attachment) }};
    let shared: {SHARED} = std::sync::Arc::new(std::sync::RwLock::new(attachment));
    Box::into_raw(Box::new(shared))
}}"#
        )
        .unwrap();
    }
    out.push_str(SHARED_SOURCE);
    for (record, stem) in CONSTRAINT_RECORDS {
        let ty = format!("flight_sdk::{record}");
        writeln!(
            out,
            r#"#[doc = "flight-ffi contract|Publishes a {record} C built as a shared Skeleton2DConstraintRef, the handle a constraint list holds for solving. The record moves into the shared handle, so the caller no longer frees it; NULL returns NULL."]
#[doc = "ffi-param constraint: ownership transferred; do not use or free after call"]
#[doc = "flight-ffi ownership|owned-return|flight_free_skeleton_2d_constraint_ref|{SHARED_CONSTRAINT}"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_publish_{stem}(constraint: *mut {ty}) -> *mut {SHARED_CONSTRAINT} {{
    if constraint.is_null() {{
        return std::ptr::null_mut();
    }}
    let constraint = unsafe {{ *Box::from_raw(constraint) }};
    let shared: {SHARED_CONSTRAINT} = std::sync::Arc::new(std::sync::RwLock::new(constraint));
    Box::into_raw(Box::new(shared))
}}"#
        )
        .unwrap();
    }
    out.push_str(CONSTRAINT_AND_MOVE_SOURCE);
    out.push_str(CALLBACK_SOURCE);
    out.push_str(FORMAT_SOURCE);
    out.push_str(DRAW_ORDER_SOURCE);
    out.push_str(SEGMENT_EASING_SOURCE);
    for (record, stem) in RIG_RECORDS {
        let ty = format!("flight_sdk::skeleton2d::contract::{record}");
        writeln!(
            out,
            r#"#[doc = "flight-ffi contract|Creates a caller-owned {record} at its default fields. Fill its fields through its accessors."]
#[doc = "flight-ffi ownership|owned-return|flight_free_{stem}|{ty}"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_create_{stem}() -> *mut {ty} {{
    Box::into_raw(Box::new({ty}::default()))
}}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_free_{stem}(record: *mut {ty}) {{
    if !record.is_null() {{
        unsafe {{ drop(Box::from_raw(record)); }}
    }}
}}"#
        )
        .unwrap();
    }
    out.push_str(BONE_TRANSFORM_MODE_SOURCE);
    out.push_str(IMPORT_SKELETON_SOURCE);
    return out;
}

// A bone's transform_mode is a TransformInherit2D value, which the field scan does not project for a
// nested record. It crosses by copy both ways: the setter copies a borrowed mode, a TRANSFORM_MODE_2D
// preset or one C built, and the getter returns an owned copy, so no handle aliases the bone.
// An imported rig's skeleton is lent from the import the way a record's list elements are:
// read-only or for writing, valid while the import is alive and no call takes it mutably. A caller
// that wants the rig to outlive the import clones it with flight_clone_skeleton_2d. An imported
// animation's clip is a value the shared-clip functions cannot read in place, so C takes a shared
// copy of it. Its draw order timeline, when it authored one, is lent the same way as the skeleton.
const IMPORT_SKELETON_SOURCE: &str = r#"#[doc = "flight-ffi contract|Lends the import's skeleton, for reading with its own accessors or cloning with flight_clone_skeleton_2d. NULL returns NULL."]
#[doc = "flight-ffi ownership|borrowed|the record remains alive and no call takes it mutably"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_get_skeleton2_dimport_skeleton(ptr: *const flight_sdk::Skeleton2DImport) -> *const flight_sdk::Skeleton2D {
    match unsafe { ptr.as_ref() } {
        Some(import) => &import.skeleton,
        None => std::ptr::null(),
    }
}
#[doc = "flight-ffi contract|Returns a caller-owned shared copy of an imported animation's clip, for the animation clip functions; the copy outlives the import. NULL returns NULL."]
#[doc = "flight-ffi ownership|owned-return|flight_free_animation_clip_ref|flight_sdk::Ref<flight_sdk::AnimationClip>"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_clone_skeleton2_dimport_animation_clip(animation: *const flight_sdk::Skeleton2DImportAnimation) -> *mut std::ffi::c_void {
    let Some(animation) = (unsafe { animation.as_ref() }) else { return std::ptr::null_mut(); };
    let clip: flight_sdk::Ref<flight_sdk::AnimationClip> = std::sync::Arc::new(std::sync::RwLock::new(flight_sdk::clone_animation_clip(&animation.clip)));
    Box::into_raw(Box::new(clip)) as *mut std::ffi::c_void
}
#[doc = "flight-ffi contract|Lends an imported animation's draw order timeline, for reading with its own accessors. NULL, or an animation that authored no draw order, returns NULL."]
#[doc = "flight-ffi ownership|borrowed|the record remains alive and no call takes it mutably"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_get_skeleton2_dimport_animation_draw_order(animation: *const flight_sdk::Skeleton2DImportAnimation) -> *const flight_sdk::Skeleton2DDrawOrderTimeline {
    match unsafe { animation.as_ref() }.and_then(|animation| animation.draw_order.as_ref()) {
        Some(timeline) => timeline,
        None => std::ptr::null(),
    }
}
#[doc = "flight-ffi contract|Lends the import's skeleton for writing, such as computing its world transforms. NULL returns NULL."]
#[doc = "flight-ffi ownership|borrowed|the record remains alive and no call takes it mutably"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_get_skeleton2_dimport_skeleton_mut(ptr: *mut flight_sdk::Skeleton2DImport) -> *mut flight_sdk::Skeleton2D {
    match unsafe { ptr.as_mut() } {
        Some(import) => &mut import.skeleton,
        None => std::ptr::null_mut(),
    }
}
"#;

const BONE_TRANSFORM_MODE_SOURCE: &str = r#"#[doc = "flight-ffi contract|Returns an owned copy of the bone's transform_mode; NULL returns NULL."]
#[doc = "flight-ffi ownership|owned-return|flight_free_transform_inherit_2d|flight_sdk::skeleton2d::contract::TransformInherit2D"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_get_bone2_d_transform_mode(bone: *const flight_sdk::skeleton2d::contract::Bone2D) -> *mut flight_sdk::skeleton2d::contract::TransformInherit2D {
    let Some(bone) = (unsafe { bone.as_ref() }) else { return std::ptr::null_mut(); };
    Box::into_raw(Box::new(bone.transform_mode))
}
#[doc = "flight-ffi contract|Copies the borrowed mode, a TRANSFORM_MODE_2D preset or one C built, into the bone's transform_mode and returns true; the bone keeps no reference to it. A NULL bone or mode returns false and changes nothing."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_set_bone2_d_transform_mode(bone: *mut flight_sdk::skeleton2d::contract::Bone2D, mode: *const flight_sdk::skeleton2d::contract::TransformInherit2D) -> bool {
    let (Some(bone), Some(mode)) = (unsafe { bone.as_mut() }, unsafe { mode.as_ref() }) else { return false; };
    bone.transform_mode = *mode;
    true
}
"#;

/// The shared attachment handle's own surface: its kind and name, identity, the slot field that
/// shows it, and its free.
const SHARED_SOURCE: &str = r#"#[doc = "flight-ffi contract|Returns the shared attachment's kind as a caller-owned string; NULL returns NULL."]
#[doc = "flight-ffi ownership|owned-return|flight_free_string|std::ffi::c_char"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_get_attachment_2d_ref_kind(attachment: *const flight_sdk::skeleton2d::contract::Attachment2DRef) -> *mut std::ffi::c_char {
    if attachment.is_null() {
        return std::ptr::null_mut();
    }
    let guard = unsafe { &*attachment }.read().unwrap_or_else(std::sync::PoisonError::into_inner);
    return std::ffi::CString::new(flight_sdk::skeleton2d::contract::Attachment2D::kind(&*guard)).unwrap_or_default().into_raw();
}
#[doc = "flight-ffi contract|Returns the shared attachment's name as a caller-owned string; an unnamed attachment or NULL returns NULL."]
#[doc = "flight-ffi ownership|owned-return|flight_free_string|std::ffi::c_char"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_get_attachment_2d_ref_name(attachment: *const flight_sdk::skeleton2d::contract::Attachment2DRef) -> *mut std::ffi::c_char {
    if attachment.is_null() {
        return std::ptr::null_mut();
    }
    let guard = unsafe { &*attachment }.read().unwrap_or_else(std::sync::PoisonError::into_inner);
    match flight_sdk::skeleton2d::contract::Attachment2D::name(&*guard) {
        Some(name) => std::ffi::CString::new(name).unwrap_or_default().into_raw(),
        None => std::ptr::null_mut(),
    }
}
#[doc = "flight-ffi contract|Whether two handles name the same shared attachment, the identity slot deform offsets are matched by. A NULL handle equals nothing."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_equals_attachment_2d_ref(a: *const flight_sdk::skeleton2d::contract::Attachment2DRef, b: *const flight_sdk::skeleton2d::contract::Attachment2DRef) -> bool {
    if a.is_null() || b.is_null() {
        return false;
    }
    return std::sync::Arc::ptr_eq(unsafe { &*a }, unsafe { &*b });
}
#[doc = "flight-ffi contract|Returns a new handle to the attachment the slot shows, sharing it with the slot; a slot showing none, or a NULL slot, returns NULL."]
#[doc = "flight-ffi ownership|owned-return|flight_free_attachment_2d_ref|flight_sdk::skeleton2d::contract::Attachment2DRef"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_get_slot2_d_attachment(slot: *const flight_sdk::skeleton2d::contract::Slot2D) -> *mut flight_sdk::skeleton2d::contract::Attachment2DRef {
    if slot.is_null() {
        return std::ptr::null_mut();
    }
    match unsafe { &*slot }.attachment.as_ref() {
        Some(attachment) => Box::into_raw(Box::new(attachment.clone())),
        None => std::ptr::null_mut(),
    }
}
#[doc = "flight-ffi contract|Shows attachment on the slot, sharing it; NULL shows none. The caller keeps and still frees its handle. A NULL slot changes nothing."]
#[doc = "ffi-param attachment: cloned; caller retains its handle"]
#[doc = "flight-ffi nullable|attachment"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_set_slot2_d_attachment(slot: *mut flight_sdk::skeleton2d::contract::Slot2D, attachment: *const flight_sdk::skeleton2d::contract::Attachment2DRef) {
    if slot.is_null() {
        return;
    }
    unsafe { &mut *slot }.attachment = if attachment.is_null() { None } else { Some(unsafe { &*attachment }.clone()) };
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_free_attachment_2d_ref(attachment: *mut flight_sdk::skeleton2d::contract::Attachment2DRef) {
    if !attachment.is_null() {
        unsafe { drop(Box::from_raw(attachment)); }
    }
}
"#;

/// The shared constraint handle's kind and free, and the Spine draw-order move a resolve takes a
/// list of.
const CONSTRAINT_AND_MOVE_SOURCE: &str = r#"#[doc = "flight-ffi contract|Returns the shared constraint's kind, the key its solver is registered under, as a caller-owned string; NULL returns NULL."]
#[doc = "flight-ffi ownership|owned-return|flight_free_string|std::ffi::c_char"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_get_skeleton_2d_constraint_ref_kind(constraint: *const flight_sdk::Skeleton2DConstraintRef) -> *mut std::ffi::c_char {
    if constraint.is_null() {
        return std::ptr::null_mut();
    }
    let guard = unsafe { &*constraint }.read().unwrap_or_else(std::sync::PoisonError::into_inner);
    return std::ffi::CString::new(flight_sdk::skeleton2d::contract::Skeleton2DConstraint::kind(&*guard)).unwrap_or_default().into_raw();
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_free_skeleton_2d_constraint_ref(constraint: *mut flight_sdk::Skeleton2DConstraintRef) {
    if !constraint.is_null() {
        unsafe { drop(Box::from_raw(constraint)); }
    }
}
#[doc = "flight-ffi contract|Creates a caller-owned Spine draw-order move: the slot at slot_index moves offset places from its setup position."]
#[doc = "flight-ffi ownership|owned-return|flight_free_spine_draw_order_move|flight_sdk::SpineDrawOrderMove"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_create_spine_draw_order_move(slot_index: i32, offset: i32) -> *mut flight_sdk::SpineDrawOrderMove {
    Box::into_raw(Box::new(flight_sdk::SpineDrawOrderMove { offset, slot_index }))
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_free_spine_draw_order_move(draw_order_move: *mut flight_sdk::SpineDrawOrderMove) {
    if !draw_order_move.is_null() {
        unsafe { drop(Box::from_raw(draw_order_move)); }
    }
}
"#;

/// C callbacks wrapped as the binder and solver handles the skeleton2d registries hold. Each wrapper
/// retains `ctx` for as long as any handle or registry entry shares the callback, and calls
/// `release` with it once the last one drops.
const CALLBACK_SOURCE: &str = r#"#[doc = "flight-ffi contract|Wraps a C animation target binder as a caller-owned Skeleton2DAnimationTargetBinder handle to register under a target kind. bind_fn is called with ctx, the channel, the setup skeleton, the pose skeleton it writes (valid only during the call), the channel's target reference, the sample time and the guard state. The handle and every registry entry it is registered into share ctx; release, if not NULL, is called with ctx once the last of them drops. A NULL bind_fn returns NULL and releases nothing."]
#[doc = "flight-ffi ownership|owned-return|flight_free_skeleton2_danimation_target_binder|flight_sdk::Skeleton2DAnimationTargetBinder"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_create_skeleton_2d_animation_target_binder(bind_fn: Option<extern "C" fn(*mut std::ffi::c_void, *const flight_sdk::AnimationChannel, *const flight_sdk::Skeleton2D, *mut flight_sdk::Skeleton2D, *const flight_sdk::Unknown, f64, *const flight_sdk::skeleton2d::contract::Skeleton2DGuardState)>, ctx: *mut std::ffi::c_void, release: Option<extern "C" fn(*mut std::ffi::c_void)>) -> *mut flight_sdk::Skeleton2DAnimationTargetBinder {
    let Some(bind_fn) = bind_fn else {
        return std::ptr::null_mut();
    };
    let guard = FfiSignalCallbackRelease { ctx: ctx as usize, release };
    let binder: flight_sdk::Skeleton2DAnimationTargetBinder = std::sync::Arc::new(move |channel: &flight_sdk::AnimationChannel, setup: &flight_sdk::Skeleton2D, pose: &mut flight_sdk::Skeleton2D, target: &flight_sdk::Unknown, time: f64, guards: &flight_sdk::skeleton2d::contract::Skeleton2DGuardState| {
        bind_fn(guard.ctx(), channel, setup, pose, target, time, guards);
    });
    Box::into_raw(Box::new(binder))
}
#[doc = "flight-ffi contract|Wraps a C constraint solver as a caller-owned Skeleton2DConstraintSolver handle to register under a constraint kind. solve_fn is called with ctx, the skeleton it solves (valid only during the call) and the constraint record C published (a Skeleton2DIkConstraint, Skeleton2DPathConstraint or Skeleton2DTransformConstraint, whichever this kind was given; borrowed for the call). The handle and every registry entry it is registered into share ctx; release, if not NULL, is called with ctx once the last of them drops. A NULL solve_fn returns NULL and releases nothing."]
#[doc = "flight-ffi ownership|owned-return|flight_free_skeleton2_dconstraint_solver|flight_sdk::skeleton2d::contract::Skeleton2DConstraintSolver"]
#[doc = "flight-ffi lowering|context|solve_fn|0"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_create_skeleton_2d_constraint_solver(solve_fn: Option<extern "C" fn(*mut std::ffi::c_void, *mut flight_sdk::Skeleton2D, *const std::ffi::c_void)>, ctx: *mut std::ffi::c_void, release: Option<extern "C" fn(*mut std::ffi::c_void)>) -> *mut flight_sdk::skeleton2d::contract::Skeleton2DConstraintSolver {
    let Some(solve_fn) = solve_fn else {
        return std::ptr::null_mut();
    };
    let guard = FfiSignalCallbackRelease { ctx: ctx as usize, release };
    let solver: flight_sdk::skeleton2d::contract::Skeleton2DConstraintSolver = std::sync::Arc::new(move |skeleton: &mut flight_sdk::Skeleton2D, constraint: &dyn flight_sdk::skeleton2d::contract::Skeleton2DConstraint| {
        let any = constraint.as_any();
        let record: *const std::ffi::c_void = if let Some(ik) = any.downcast_ref::<flight_sdk::Skeleton2DIkConstraint>() {
            ik as *const _ as *const std::ffi::c_void
        } else if let Some(path) = any.downcast_ref::<flight_sdk::Skeleton2DPathConstraint>() {
            path as *const _ as *const std::ffi::c_void
        } else if let Some(transform) = any.downcast_ref::<flight_sdk::Skeleton2DTransformConstraint>() {
            transform as *const _ as *const std::ffi::c_void
        } else {
            return;
        };
        solve_fn(guard.ctx(), skeleton, record);
    });
    Box::into_raw(Box::new(solver))
}
"#;

/// C format callbacks wrapped as the detector and parser handles `register_skeleton_2d_format`
/// takes. The document text crosses as a NUL-terminated copy valid only for the call, with its
/// byte length; text holding a NUL byte cannot cross, so it is never detected and never parsed.
const FORMAT_SOURCE: &str = r#"#[doc = "flight-ffi contract|Wraps a C skeleton format detector as a caller-owned Skeleton2DFormatDetector handle to register with a parser. detect_fn is called with ctx, the document text (NUL-terminated, valid only during the call) and its byte length, and returns whether its format claims the text. The handle and the format registration share ctx; release, if not NULL, is called with ctx once the last of them drops. A NULL detect_fn returns NULL and releases nothing."]
#[doc = "flight-ffi ownership|owned-return|flight_free_skeleton_2d_format_detector|flight_sdk::Skeleton2DFormatDetector"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_create_skeleton_2d_format_detector(detect_fn: Option<extern "C" fn(*mut std::ffi::c_void, *const std::ffi::c_char, usize) -> bool>, ctx: *mut std::ffi::c_void, release: Option<extern "C" fn(*mut std::ffi::c_void)>) -> *mut flight_sdk::Skeleton2DFormatDetector {
    let Some(detect_fn) = detect_fn else {
        return std::ptr::null_mut();
    };
    let guard = FfiSignalCallbackRelease { ctx: ctx as usize, release };
    let detector: flight_sdk::Skeleton2DFormatDetector = std::sync::Arc::new(move |text: &str| {
        let Ok(text_c) = std::ffi::CString::new(text) else {
            return false;
        };
        return detect_fn(guard.ctx(), text_c.as_ptr(), text.len());
    });
    Box::into_raw(Box::new(detector))
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_free_skeleton_2d_format_detector(detector: *mut flight_sdk::Skeleton2DFormatDetector) {
    if !detector.is_null() {
        unsafe { drop(Box::from_raw(detector)); }
    }
}
#[doc = "flight-ffi contract|Wraps a C skeleton format parser as a caller-owned Skeleton2DFormatParser handle to register with a detector. parse_fn is called with ctx, the document text (NUL-terminated, valid only during the call), its byte length and the caller's import diagnostic list (NULL when the caller collects none; valid only during the call), and returns a newly owned Skeleton2DImport, which the wrapper takes, or NULL when it cannot parse the text. The handle and the format registration share ctx; release, if not NULL, is called with ctx once the last of them drops. A NULL parse_fn returns NULL and releases nothing."]
#[doc = "flight-ffi ownership|owned-return|flight_free_skeleton_2d_format_parser|flight_sdk::Skeleton2DFormatParser"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_create_skeleton_2d_format_parser(parse_fn: Option<extern "C" fn(*mut std::ffi::c_void, *const std::ffi::c_char, usize, *mut FfiImportDiagnosticList) -> *mut flight_sdk::Skeleton2DImport>, ctx: *mut std::ffi::c_void, release: Option<extern "C" fn(*mut std::ffi::c_void)>) -> *mut flight_sdk::Skeleton2DFormatParser {
    let Some(parse_fn) = parse_fn else {
        return std::ptr::null_mut();
    };
    let guard = FfiSignalCallbackRelease { ctx: ctx as usize, release };
    let parser: flight_sdk::Skeleton2DFormatParser = std::sync::Arc::new(move |text: &str, diagnostics: Option<&mut Vec<flight_sdk::ImportDiagnostic>>| {
        let Ok(text_c) = std::ffi::CString::new(text) else {
            return None;
        };
        let parsed = match diagnostics {
            Some(values) => ffi_with_import_diagnostic_list(values, |list| parse_fn(guard.ctx(), text_c.as_ptr(), text.len(), list)),
            None => parse_fn(guard.ctx(), text_c.as_ptr(), text.len(), std::ptr::null_mut()),
        };
        if parsed.is_null() {
            return None;
        }
        return Some(unsafe { *Box::from_raw(parsed) });
    });
    Box::into_raw(Box::new(parser))
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_free_skeleton_2d_format_parser(parser: *mut flight_sdk::Skeleton2DFormatParser) {
    if !parser.is_null() {
        unsafe { drop(Box::from_raw(parser)); }
    }
}
"#;

/// The shared slot-to-node list and order list a draw-order target retains. The target keeps both
/// identities, so a binder writes the order into the list the caller shares, and the caller reads it
/// back through a snapshot.
const DRAW_ORDER_SOURCE: &str = r#"#[doc = "flight-ffi contract|Creates a caller-owned shared slot-to-node list for draw-order targets: entry i is the node slot i draws, or none for a NULL entry. Each node is shared, so the caller keeps and still frees its handles. A NULL array with a nonzero length, or an invalid node handle, returns NULL."]
#[doc = "flight-ffi ownership|owned-return|flight_free_skeleton_2d_slot_nodes|flight_sdk::Ref<Vec<Option<flight_sdk::NodeRef>>>"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_create_skeleton_2d_slot_nodes(nodes: *const *const FlightNode, nodes_len: usize) -> *mut flight_sdk::Ref<Vec<Option<flight_sdk::NodeRef>>> {
    if nodes.is_null() && nodes_len != 0 {
        return std::ptr::null_mut();
    }
    let handles: &[*const FlightNode] = unsafe { ffi_slice_from_raw_parts(nodes, nodes_len) };
    let mut slots: Vec<Option<flight_sdk::NodeRef>> = Vec::with_capacity(handles.len());
    for handle in handles {
        if handle.is_null() {
            slots.push(None);
            continue;
        }
        let Some(node) = (unsafe { ffi_node_handle(*handle) }) else {
            return std::ptr::null_mut();
        };
        slots.push(Some(node.node.clone()));
    }
    let shared: flight_sdk::Ref<Vec<Option<flight_sdk::NodeRef>>> = std::sync::Arc::new(std::sync::RwLock::new(slots));
    Box::into_raw(Box::new(shared))
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_free_skeleton_2d_slot_nodes(nodes: *mut flight_sdk::Ref<Vec<Option<flight_sdk::NodeRef>>>) {
    if !nodes.is_null() {
        unsafe { drop(Box::from_raw(nodes)); }
    }
}
#[doc = "flight-ffi contract|Moves a NodeOrderList C built into a shared handle a draw-order target retains, so the order its binder writes lands in the list the caller shares. The caller no longer frees the list it passed; NULL returns NULL."]
#[doc = "ffi-param list: ownership transferred; do not use or free after call"]
#[doc = "flight-ffi ownership|owned-return|flight_free_shared_node_order_list|flight_sdk::Ref<flight_sdk::NodeOrderList>"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_share_node_order_list(list: *mut flight_sdk::NodeOrderList) -> *mut flight_sdk::Ref<flight_sdk::NodeOrderList> {
    if list.is_null() {
        return std::ptr::null_mut();
    }
    let list = unsafe { *Box::from_raw(list) };
    let shared: flight_sdk::Ref<flight_sdk::NodeOrderList> = std::sync::Arc::new(std::sync::RwLock::new(list));
    Box::into_raw(Box::new(shared))
}
#[doc = "flight-ffi contract|Returns a caller-owned snapshot of a shared order list's entries, read with the NodeOrderList functions; later writes to the shared list do not reach it. NULL returns NULL."]
#[doc = "flight-ffi ownership|owned-return|flight_free_node_order_list|flight_sdk::NodeOrderList"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_clone_shared_node_order_list(shared: *const flight_sdk::Ref<flight_sdk::NodeOrderList>) -> *mut flight_sdk::NodeOrderList {
    if shared.is_null() {
        return std::ptr::null_mut();
    }
    let source = unsafe { &*shared }.read().unwrap_or_else(std::sync::PoisonError::into_inner);
    let mut snapshot = flight_sdk::create_node_order_list();
    snapshot.entry_count = source.entry_count;
    snapshot.nodes = source.nodes.clone();
    snapshot.sort_keys = source.sort_keys.clone();
    Box::into_raw(Box::new(snapshot))
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_free_shared_node_order_list(shared: *mut flight_sdk::Ref<flight_sdk::NodeOrderList>) {
    if !shared.is_null() {
        unsafe { drop(Box::from_raw(shared)); }
    }
}
"#;

const SEGMENT_EASING_SOURCE: &str = r#"#[doc = "flight-ffi contract|Creates an empty caller-owned Spine binary value timeline. Fill its times and values through its accessors and its per-segment curves with flight_push_spine_binary_value_timeline_curve, then build its segment easings."]
#[doc = "flight-ffi ownership|owned-return|flight_free_spine_binary_value_timeline|flight_sdk::SpineBinaryValueTimeline"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_create_spine_binary_value_timeline() -> *mut flight_sdk::SpineBinaryValueTimeline {
    Box::into_raw(Box::new(flight_sdk::SpineBinaryValueTimeline { curves: Vec::new(), times: Vec::new(), values: Vec::new() }))
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_free_spine_binary_value_timeline(timeline: *mut flight_sdk::SpineBinaryValueTimeline) {
    if !timeline.is_null() {
        unsafe { drop(Box::from_raw(timeline)); }
    }
}
#[doc = "flight-ffi contract|Appends the next segment's curve to timeline: a copy of points, four absolute Bezier control values (time, value, time, value) per component, or no curve for NULL points. False when timeline is NULL, or points is NULL with a nonzero length."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_push_spine_binary_value_timeline_curve(timeline: *mut flight_sdk::SpineBinaryValueTimeline, points: *const f64, len: usize) -> bool {
    let Some(timeline) = (unsafe { timeline.as_mut() }) else { return false; };
    if points.is_null() {
        if len != 0 {
            return false;
        }
        timeline.curves.push(None);
        return true;
    }
    timeline.curves.push(Some(unsafe { std::slice::from_raw_parts(points, len) }.to_vec()));
    true
}
#[doc = "flight-ffi contract|Returns the number of segment curves in timeline, curved or not; 0 for NULL."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_get_spine_binary_value_timeline_curve_count(timeline: *const flight_sdk::SpineBinaryValueTimeline) -> usize {
    unsafe { timeline.as_ref() }.map_or(0, |timeline| timeline.curves.len())
}
#[doc = "flight-ffi contract|Samples segment index of a segment easings result (from flight_build_spine_binary_segment_easings, flight_build_spine_segment_easings or flight_build_dragon_bones_segment_easings) at progress t into out. False, leaving out unwritten, when result or out is NULL, index is out of range, or the segment has no easing (it interpolates linearly)."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_sample_skeleton_2d_segment_easing(result: *const std::ffi::c_void, index: usize, t: f32, out: *mut f32) -> bool {
    if result.is_null() {
        return false;
    }
    if out.is_null() {
        return false;
    }
    let easings = unsafe { &*(result as *const Vec<Option<flight_sdk::EasingFn>>) };
    let Some(Some(easing)) = easings.get(index) else { return false; };
    unsafe { *out = easing(t); }
    true
}
"#;
