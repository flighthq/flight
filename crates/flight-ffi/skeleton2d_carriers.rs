//! The skeleton2d contract-lane records C builds and reads: attachments, bones and slots.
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
const RIG_RECORDS: &[(&str, &str)] = &[("Bone2D", "bone_2d"), ("Slot2D", "slot_2d")];

/// The `&[T]` record parameters that cross as an array of record handles, each cloned for the
/// call, because the record holds owned strings and shared handles C cannot lay out by value.
pub const HANDLE_SLICE_RECORDS: &[&str] = &["Bone2D", "Slot2D"];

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
    return out;
}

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
