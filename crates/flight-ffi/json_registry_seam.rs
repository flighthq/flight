//! The public ordinal table and kind-map operations specialized to FFI JSON values.

pub const C_HANDLES: &[(&str, &str)] = &[
    ("FfiJsonKindMap", "FlightJsonKindMap"),
    ("FfiJsonOrdinalTable", "FlightJsonOrdinalTable"),
];

pub const OPERATIONS: &[(&str, &str)] = &[
    ("create_ordinal_table", "flight_create_json_ordinal_table"),
    (
        "get_ordinal_table_entry",
        "flight_get_json_ordinal_table_entry",
    ),
    ("with_kind_map_entry", "flight_with_json_kind_map_entry"),
];

pub const SOURCE: &str = r#"
pub type FfiJsonKindMap = flight_sdk::KindMap<serde_json::Value>;
pub type FfiJsonOrdinalTable = flight_sdk::OrdinalTable<serde_json::Value>;

#[doc = "flight-ffi contract|Creates one empty JSON slot per vocabulary entry. Invalid input returns NULL. The caller owns the returned table."]
#[doc = "flight-ffi ownership|owned-return|flight_free_json_ordinal_table|FfiJsonOrdinalTable"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_create_json_ordinal_table(vocabulary: *const *const std::ffi::c_char, count: usize) -> *mut FfiJsonOrdinalTable {
    if vocabulary.is_null() && count != 0 { return std::ptr::null_mut(); }
    let names = unsafe { ffi_slice_from_raw_parts(vocabulary, count) };
    let Some(names) = names.iter().map(|&name| {
        unsafe { ffi_c_str(name) }.map(str::to_owned)
    }).collect::<Option<Vec<_>>>() else { return std::ptr::null_mut(); };
    Box::into_raw(Box::new(flight_sdk::create_ordinal_table::<serde_json::Value>(&names)))
}

#[doc = "flight-ffi contract|Copies a value into an existing slot. NULL value clears the slot. NULL table or an out-of-range ordinal returns false."]
#[doc = "flight-ffi nullable|value"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_set_json_ordinal_table_entry(table: *mut FfiJsonOrdinalTable, ordinal: usize, value: *const serde_json::Value) -> bool {
    let Some(slot) = (unsafe { table.as_mut() }).and_then(|table| table.entries.get_mut(ordinal)) else { return false; };
    *slot = (unsafe { value.as_ref() }).cloned();
    true
}

#[doc = "flight-ffi contract|Returns an owned copy of the JSON at an ordinal. A NULL table, missing slot or out-of-range ordinal returns NULL. A stored JSON null is an owned value."]
#[doc = "flight-ffi ownership|owned-return|flight_free_json_value|serde_json::Value"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_get_json_ordinal_table_entry(table: *const FfiJsonOrdinalTable, ordinal: usize) -> *mut serde_json::Value {
    (unsafe { table.as_ref() }).and_then(|table| flight_sdk::get_ordinal_table_entry(table, ordinal))
        .map_or(std::ptr::null_mut(), |value| Box::into_raw(Box::new(value.clone())))
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_free_json_ordinal_table(table: *mut FfiJsonOrdinalTable) {
    if !table.is_null() { drop(unsafe { Box::from_raw(table) }); }
}

#[doc = "flight-ffi contract|Creates an empty caller-owned JSON kind map."]
#[doc = "flight-ffi ownership|owned-return|flight_free_json_kind_map|FfiJsonKindMap"]
#[unsafe(no_mangle)]
pub extern "C" fn flight_create_json_kind_map() -> *mut FfiJsonKindMap {
    Box::into_raw(Box::new(flight_sdk::KindMap {
        entries: std::collections::HashMap::new(),
        key_order: Vec::new(),
    }))
}

#[doc = "flight-ffi contract|Returns an owned map with the given entry inserted or replaced. Replacing an entry preserves its key position. Invalid inputs return NULL."]
#[doc = "flight-ffi ownership|owned-return|flight_free_json_kind_map|FfiJsonKindMap"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_with_json_kind_map_entry(map: *const FfiJsonKindMap, key: *const std::ffi::c_char, value: *const serde_json::Value) -> *mut FfiJsonKindMap {
    let Some(map) = (unsafe { map.as_ref() }) else { return std::ptr::null_mut(); };
    let Some(key) = (unsafe { ffi_c_str(key) }) else { return std::ptr::null_mut(); };
    let Some(value) = (unsafe { value.as_ref() }) else { return std::ptr::null_mut(); };
    Box::into_raw(Box::new(flight_sdk::with_kind_map_entry(map, key.to_string(), value.clone())))
}

#[doc = "flight-ffi contract|Returns an owned copy of the JSON value for the key. NULL means absent key or invalid input. A stored JSON null is an owned value."]
#[doc = "flight-ffi ownership|owned-return|flight_free_json_value|serde_json::Value"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_get_json_kind_map_entry(map: *const FfiJsonKindMap, key: *const std::ffi::c_char) -> *mut serde_json::Value {
    let Some(map) = (unsafe { map.as_ref() }) else { return std::ptr::null_mut(); };
    let Some(key) = (unsafe { ffi_c_str(key) }) else { return std::ptr::null_mut(); };
    map.entries.get(key).map_or(std::ptr::null_mut(), |value| Box::into_raw(Box::new(value.clone())))
}

#[doc = "flight-ffi contract|Returns an owned copy of the key at its insertion position. Invalid inputs return NULL."]
#[doc = "flight-ffi ownership|owned-return|flight_free_string|std::ffi::c_char"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_get_json_kind_map_key_at(map: *const FfiJsonKindMap, index: usize) -> *mut std::ffi::c_char {
    (unsafe { map.as_ref() }).and_then(|map| map.key_order.get(index))
        .and_then(|key| std::ffi::CString::new(key.as_str()).ok())
        .map_or(std::ptr::null_mut(), std::ffi::CString::into_raw)
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_free_json_kind_map(map: *mut FfiJsonKindMap) {
    if !map.is_null() { drop(unsafe { Box::from_raw(map) }); }
}
"#;
