//! Concrete JSON parser calls whose frame lists or slot inputs need a C adapter.

pub const C_HANDLES: &[(&str, &str)] = &[("FfiDragonBonesFrames", "FlightDragonBonesFrames")];

pub const OPERATIONS: &[(&str, &str)] = &[
    ("dragon_bones_frames", "flight_dragon_bones_frames"),
    (
        "parse_spine_draw_order_timeline",
        "flight_parse_spine_draw_order_timeline",
    ),
];

pub const SUPPORT: &[&str] = &[
    "flight_free_dragon_bones_frames",
    "flight_get_dragon_bones_frames_json_at",
    "flight_get_dragon_bones_frames_len",
];

pub const SOURCE: &str = r#"
pub type FfiDragonBonesFrames = Vec<flight_sdk::skeleton2d_formats::contract::JsonRecord>;

#[doc = "flight-ffi contract|Extracts frames in JSON array order. Malformed entries retain their position as empty objects and emit a recovery diagnostic on the optional list. The caller owns the returned list. A NULL JSON value yields an empty frame list."]
#[doc = "flight-ffi ownership|owned-return|flight_free_dragon_bones_frames|FfiDragonBonesFrames"]
#[doc = "flight-ffi nullable|raw"]
#[doc = "flight-ffi nullable|diagnostics"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_dragon_bones_frames(raw: *const serde_json::Value, diagnostics: *mut FfiImportDiagnosticList) -> *mut FfiDragonBonesFrames {
    let diagnostics = unsafe { ffi_import_diagnostic_list_values(diagnostics) };
    let result = flight_sdk::dragon_bones_frames::<serde_json::Value>(unsafe { raw.as_ref() }, diagnostics);
    Box::into_raw(Box::new(result))
}

#[doc = "flight-ffi contract|Releases an owned DragonBones frame list."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_free_dragon_bones_frames(frames: *mut FfiDragonBonesFrames) {
    if !frames.is_null() { drop(unsafe { Box::from_raw(frames) }); }
}

#[doc = "flight-ffi contract|Returns the number of extracted frames. NULL returns zero."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_get_dragon_bones_frames_len(frames: *const FfiDragonBonesFrames) -> usize {
    (unsafe { frames.as_ref() }).map_or(0, Vec::len)
}

#[doc = "flight-ffi contract|Returns an owned JSON string for the selected frame. NULL lists and out-of-range indices return NULL."]
#[doc = "flight-ffi ownership|owned-return|flight_free_string|std::ffi::c_char"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_get_dragon_bones_frames_json_at(frames: *const FfiDragonBonesFrames, index: usize) -> *mut std::ffi::c_char {
    let Some(frame) = (unsafe { frames.as_ref() }).and_then(|frames| frames.get(index)) else { return std::ptr::null_mut(); };
    serde_json::to_string(&**frame).ok()
        .and_then(|text| std::ffi::CString::new(text).ok())
        .map_or(std::ptr::null_mut(), std::ffi::CString::into_raw)
}

#[doc = "flight-ffi contract|Parses a Spine JSON draw order timeline against the setup slot names in array order. Each frame contains a sort key per setup slot. A NULL element represents an unnamed slot. A malformed name or missing timeline returns NULL. The caller owns any result."]
#[doc = "flight-ffi ownership|owned-return|flight_free_skeleton2_ddraw_order_timeline|flight_sdk::Skeleton2DDrawOrderTimeline"]
#[doc = "flight-ffi nullable|raw"]
#[doc = "flight-ffi nullable|diagnostics"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_parse_spine_draw_order_timeline(raw: *const serde_json::Value, slot_names: *const *const std::ffi::c_char, count: usize, diagnostics: *mut FfiImportDiagnosticList) -> *mut flight_sdk::Skeleton2DDrawOrderTimeline {
    if slot_names.is_null() && count != 0 { return std::ptr::null_mut(); }
    let slot_names = unsafe { ffi_slice_from_raw_parts(slot_names, count) };
    let mut slots = Vec::with_capacity(count);
    for &name in slot_names {
        let name = if name.is_null() {
            None
        } else {
            let Some(name) = (unsafe { ffi_c_str(name) }) else { return std::ptr::null_mut(); };
            Some(name.to_string())
        };
        slots.push(flight_sdk::skeleton2d::contract::Slot2D { name, ..Default::default() });
    }
    let diagnostics = unsafe { ffi_import_diagnostic_list_values(diagnostics) };
    flight_sdk::parse_spine_draw_order_timeline::<serde_json::Value>(unsafe { raw.as_ref() }, &slots, diagnostics)
        .map_or(std::ptr::null_mut(), |timeline| Box::into_raw(Box::new(timeline)))
}
"#;
