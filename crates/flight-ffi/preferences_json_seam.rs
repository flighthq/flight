//! The generic preferences JSON operations over the owned FFI JSON value.

pub const OPERATIONS: &[&str] = &[
    "get_storage_json",
    "get_storage_json_or",
    "set_storage_json",
];

pub const SOURCE: &str = r#"
#[doc = "flight-ffi contract|Returns 1 for a successful read, 2 for a storage-read failure, or 0 for invalid arguments. On success the optional value out pointer receives owned JSON, or NULL for an absent key. A stored JSON null is an owned value. A failure writes its StorageReadFailureReason to the optional reason out pointer."]
#[doc = "flight-ffi ownership|owned-output|flight_free_json_value|serde_json::Value"]
#[doc = "flight-ffi nullable|out_values"]
#[doc = "flight-ffi nullable|reason_out"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_get_storage_json(host_preferences: *const flight_sdk::HostPreferencesCapability, key: *const std::ffi::c_char, out_values: *mut *mut std::ffi::c_void, reason_out: *mut u32) -> u32 {
    if host_preferences.is_null() { return 0; }
    let Some(key) = (unsafe { ffi_c_str(key) }) else { return 0; };
    let result = flight_sdk::get_storage_json::<serde_json::Value>(unsafe { &*host_preferences }, key);
    let (status, value, reason) = match result {
        flight_sdk::StorageValueOutcome::Ok(ok) => (1, ok.value, None),
        flight_sdk::StorageValueOutcome::Err(error) => (2, None, Some(error.reason as u32)),
    };
    if !out_values.is_null() {
        unsafe { *out_values = value.map_or(std::ptr::null_mut(), |value| Box::into_raw(Box::new(value)).cast()); }
    }
    if let (Some(reason), Some(out)) = (reason, unsafe { reason_out.as_mut() }) {
        *out = reason;
    }
    status
}

#[doc = "flight-ffi contract|Reads JSON or uses the supplied fallback. Returns 1 for a stored value or a missing-key fallback, 2 for a parse-failure fallback, 3 for a provider failure, or 0 for invalid arguments. The optional value out pointer receives owned JSON or NULL when the provider fails. Only a provider failure writes the optional StorageGetItemFailureReason out pointer."]
#[doc = "flight-ffi ownership|owned-output|flight_free_json_value|serde_json::Value"]
#[doc = "flight-ffi nullable|out_values"]
#[doc = "flight-ffi nullable|reason_out"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_get_storage_json_or(host_preferences: *const flight_sdk::HostPreferencesCapability, key: *const std::ffi::c_char, fallback: *const serde_json::Value, out_values: *mut *mut std::ffi::c_void, reason_out: *mut u32) -> u32 {
    if host_preferences.is_null() { return 0; }
    let Some(key) = (unsafe { ffi_c_str(key) }) else { return 0; };
    let Some(fallback) = (unsafe { fallback.as_ref() }) else { return 0; };
    let result = flight_sdk::get_storage_json_or(unsafe { &*host_preferences }, key, fallback.clone());
    let (status, value, reason) = match result {
        flight_sdk::StorageFallbackOutcome::Ok(ok) => (1, ok.value, None),
        flight_sdk::StorageFallbackOutcome::ParseFailed(error) => (2, error.value, None),
        flight_sdk::StorageFallbackOutcome::ProviderError(error) => (3, None, Some(error.reason as u32)),
    };
    if !out_values.is_null() {
        unsafe { *out_values = value.map_or(std::ptr::null_mut(), |value| Box::into_raw(Box::new(value)).cast()); }
    }
    if let (Some(reason), Some(out)) = (reason, unsafe { reason_out.as_mut() }) {
        *out = reason;
    }
    status
}

#[doc = "flight-ffi contract|Serializes the borrowed JSON value through the preferences provider. Returns 1 for success, 2 for a write failure or 0 for invalid arguments. A write failure writes the optional StorageWriteFailureReason out pointer. NULL signals omits change notifications."]
#[doc = "flight-ffi nullable|signals"]
#[doc = "flight-ffi nullable|reason_out"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_set_storage_json(host_preferences: *const flight_sdk::HostPreferencesCapability, key: *const std::ffi::c_char, value: *const serde_json::Value, signals: *const flight_sdk::StorageSignals, reason_out: *mut u32) -> u32 {
    if host_preferences.is_null() { return 0; }
    let Some(key) = (unsafe { ffi_c_str(key) }) else { return 0; };
    let Some(value) = (unsafe { value.as_ref() }) else { return 0; };
    let result = flight_sdk::set_storage_json(unsafe { &*host_preferences }, key, value, unsafe { signals.as_ref() });
    match result {
        flight_sdk::StorageMutationOutcome::Ok => 1,
        flight_sdk::StorageMutationOutcome::Err(error) => {
            if let Some(out) = unsafe { reason_out.as_mut() } {
                *out = error.reason as u32;
            }
            2
        }
    }
}
"#;
