//! Shared handle lists for the optional per-instance material data on QuadBatch and Tilemap.

pub const C_HANDLES: &[(&str, &str)] = &[("FfiNodeMaterialDataList", "FlightNodeMaterialDataList")];

pub const SUPPORT: &str = r#"
pub type FfiNodeMaterialDataList = Vec<Option<flight_sdk::Ref<dyn flight_sdk::MaterialData>>>;

#[doc = "flight-ffi contract|Creates a caller-owned per-instance material list."]
#[doc = "flight-ffi ownership|owned-return|flight_free_node_material_data_list|FfiNodeMaterialDataList"]
#[unsafe(no_mangle)]
pub extern "C" fn flight_create_node_material_data_list() -> *mut FfiNodeMaterialDataList {
    Box::into_raw(Box::new(Vec::new()))
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_free_node_material_data_list(list: *mut FfiNodeMaterialDataList) {
    if !list.is_null() { drop(unsafe { Box::from_raw(list) }); }
}

#[doc = "flight-ffi contract|Appends a shared copy of a material-data handle. NULL value appends an empty slot. NULL list returns false."]
#[doc = "flight-ffi nullable|value"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_push_node_material_data_list(list: *mut FfiNodeMaterialDataList, value: *const flight_sdk::Ref<dyn flight_sdk::MaterialData>) -> bool {
    let Some(list) = (unsafe { list.as_mut() }) else { return false; };
    list.push((unsafe { value.as_ref() }).cloned());
    true
}

#[doc = "flight-ffi contract|Returns the number of entries including empty slots. NULL returns zero."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_get_node_material_data_list_len(list: *const FfiNodeMaterialDataList) -> usize {
    (unsafe { list.as_ref() }).map_or(0, Vec::len)
}

#[doc = "ffi-param value: ownership transferred; do not use or free after call"]
#[doc = "flight-ffi contract|Consumes one caller-owned ColorScaleBias and moves it into a shared material-data handle for per-instance material lists. NULL returns NULL."]
#[doc = "flight-ffi ownership|owned-return|flight_free_material_data_ref|flight_sdk::Ref<dyn flight_sdk::MaterialData>"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_color_scale_bias_into_material_data_ref(value: *mut flight_sdk::ColorScaleBias) -> *mut flight_sdk::Ref<dyn flight_sdk::MaterialData> {
    if value.is_null() { return std::ptr::null_mut(); }
    let value = *unsafe { Box::from_raw(value) };
    let handle: flight_sdk::Ref<dyn flight_sdk::MaterialData> = std::sync::Arc::new(std::sync::RwLock::new(value));
    Box::into_raw(Box::new(handle))
}

#[doc = "flight-ffi contract|Returns an owned copy of the ColorScaleBias a material-data handle holds. NULL, or a handle holding another material-data type, returns NULL."]
#[doc = "flight-ffi ownership|owned-return|flight_free_color_scale_bias|flight_sdk::ColorScaleBias"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_get_material_data_color_scale_bias(value: *const flight_sdk::Ref<dyn flight_sdk::MaterialData>) -> *mut flight_sdk::ColorScaleBias {
    let Some(value) = (unsafe { value.as_ref() }) else { return std::ptr::null_mut(); };
    let value = value.read().unwrap_or_else(std::sync::PoisonError::into_inner);
    value.as_any().downcast_ref::<flight_sdk::ColorScaleBias>().map_or(std::ptr::null_mut(), |value| Box::into_raw(Box::new(value.clone())))
}

#[doc = "flight-ffi contract|Returns a shared material-data handle that the caller owns. NULL, an empty slot, or an out-of-range index returns NULL."]
#[doc = "flight-ffi ownership|owned-return|flight_free_material_data_ref|flight_sdk::Ref<dyn flight_sdk::MaterialData>"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_get_node_material_data_list_at(list: *const FfiNodeMaterialDataList, index: usize) -> *mut flight_sdk::Ref<dyn flight_sdk::MaterialData> {
    let Some(value) = (unsafe { list.as_ref() }).and_then(|list| list.get(index)).and_then(Option::as_ref) else { return std::ptr::null_mut(); };
    Box::into_raw(Box::new(value.clone()))
}
"#;

pub fn generate_accessors(node: &str, snake: &str) -> Vec<(String, String)> {
    let get = crate::name_field_accessor(
        format!("flight_get_{snake}_material_data"),
        "material_data",
        "get",
        "-",
    );
    let set = crate::name_field_accessor(
        format!("flight_set_{snake}_material_data"),
        "material_data",
        "set",
        "-",
    );
    vec![
        (
            get.clone(),
            format!(
                r#"#[doc = "flight-ffi contract|Returns a caller-owned snapshot of {node}.data.material_data with shared entry identities. NULL means the field is absent or the node is NULL or the wrong kind."]
#[doc = "flight-ffi ownership|owned-return|flight_free_node_material_data_list|FfiNodeMaterialDataList"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn {get}(node: *const FlightNode) -> *mut FfiNodeMaterialDataList {{
    let Some(node) = (unsafe {{ ffi_node_handle(node) }}) else {{ return std::ptr::null_mut(); }};
    let Some(view) = ffi_node_concrete::<flight_sdk::{node}>(node) else {{ return std::ptr::null_mut(); }};
    let entries = view.read().unwrap_or_else(std::sync::PoisonError::into_inner).data.material_data.clone();
    entries.map_or(std::ptr::null_mut(), |entries| Box::into_raw(Box::new(entries)))
}}
"#
            ),
        ),
        (
            set.clone(),
            format!(
                r#"#[doc = "flight-ffi contract|Replaces {node}.data.material_data with a shared snapshot of the list and invalidates appearance. NULL clears the field. A NULL or wrong-kind node returns false."]
#[doc = "flight-ffi nullable|list"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn {set}(node: *mut FlightNode, list: *const FfiNodeMaterialDataList) -> bool {{
    let Some(node) = (unsafe {{ ffi_node_handle(node) }}) else {{ return false; }};
    let Some(view) = ffi_node_concrete::<flight_sdk::{node}>(node) else {{ return false; }};
    let entries = (unsafe {{ list.as_ref() }}).cloned();
    let mut target = view.write().unwrap_or_else(std::sync::PoisonError::into_inner);
    let old = std::mem::replace(&mut target.data.material_data, entries);
    let runtime = flight_sdk::Node::node_runtime_mut(&mut *target);
    runtime.appearance_id = runtime.appearance_id.wrapping_add(1);
    drop(target);
    drop(old);
    true
}}
"#
            ),
        ),
    ]
}
