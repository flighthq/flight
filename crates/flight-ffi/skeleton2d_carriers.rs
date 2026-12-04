//! The skeleton2d contract-lane attachment records C builds and reads.
//!
//! These records are not re-exported from the skeleton2d crate root, so the generic struct scan
//! projects no field accessors for them. Each attachment listed here gets a caller-owned
//! constructor at its canonical kind, and each record C can hold, built or returned, has its field
//! accessors projected under the crate's own `_2d` spelling.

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

/// Contract-lane records a skeleton2d function already returns, so only their fields need a C view.
const RETURNED_RECORDS: &[&str] = &["Skeleton2DClippingAttachmentSlotRange"];

/// Whether `record` is a contract-lane record whose field accessors project because C can hold it.
pub fn is_accessor_record(record: &str) -> bool {
    return RETURNED_RECORDS.contains(&record)
        || ATTACHMENT_RECORDS.iter().any(|(known, _)| *known == record);
}

/// The caller-owned constructor and free for every attachment record.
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
    return out;
}
