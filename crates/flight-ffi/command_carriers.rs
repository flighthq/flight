//! The command family's C carriers: the property-assignment record a batch takes, and the output
//! list history entries are read into.
//!
//! `CommandPropertyAssignment` holds a node handle and a canonical `Unknown`, so C builds one only
//! through its constructor and passes a batch as an array of those record handles, which the batch
//! wrapper clones (see `HANDLE_SLICE_RECORDS`). History entries are shared `CommandRef` handles; a
//! list item is a new owned handle to the same command, so it outlives the list that held it.

/// The `&[T]` record parameters that cross as an array of record handles, each cloned for the
/// call, because the record holds shared handles C cannot lay out by value.
pub const HANDLE_SLICE_RECORDS: &[&str] = &["CommandPropertyAssignment"];

pub const SOURCE: &str = r#"#[doc = "flight-ffi contract|Creates a caller-owned property assignment of value to property on target, for flight_create_set_node_property_command_batch. A NULL value is TypeScript undefined; the value is copied and target is shared. A NULL target, a NULL property or a property that is not valid UTF-8 returns NULL."]
#[doc = "flight-ffi ownership|owned-return|flight_free_command_property_assignment|flight_sdk::CommandPropertyAssignment"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_create_command_property_assignment(target: *const FlightNode, property: *const std::ffi::c_char, value: *const flight_sdk::Unknown) -> *mut flight_sdk::CommandPropertyAssignment {
    let Some(target) = (unsafe { ffi_node_handle(target) }) else { return std::ptr::null_mut(); };
    let Some(property) = (unsafe { ffi_c_str(property) }) else { return std::ptr::null_mut(); };
    let value = if value.is_null() { None } else { Some(unsafe { &*value }.clone()) };
    return Box::into_raw(Box::new(flight_sdk::CommandPropertyAssignment {
        property: property.to_string(),
        target: target.node.clone(),
        value,
    }));
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_free_command_property_assignment(assignment: *mut flight_sdk::CommandPropertyAssignment) {
    if !assignment.is_null() { unsafe { drop(Box::from_raw(assignment)); } }
}
#[doc = "flight-ffi contract|Creates an empty caller-owned command list, the output of flight_get_command_history_entries."]
#[doc = "flight-ffi ownership|owned-return|flight_free_command_list|Vec<flight_sdk::CommandRef>"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_create_command_list() -> *mut Vec<flight_sdk::CommandRef> {
    return Box::into_raw(Box::new(Vec::new()));
}
#[doc = "flight-ffi contract|Returns the number of commands in the list; a NULL list has none."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_get_command_list_length(commands: *const Vec<flight_sdk::CommandRef>) -> usize {
    if commands.is_null() { return 0; }
    return unsafe { &*commands }.len();
}
#[doc = "flight-ffi contract|Returns a new handle to the command at index, sharing it with the list; the handle outlives the list. NULL for a NULL list or an index past the end."]
#[doc = "flight-ffi ownership|owned-return|flight_free_command_ref|flight_sdk::CommandRef"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_get_command_list_item(commands: *const Vec<flight_sdk::CommandRef>, index: usize) -> *mut flight_sdk::CommandRef {
    if commands.is_null() { return std::ptr::null_mut(); }
    match unsafe { &*commands }.get(index) {
        Some(command) => Box::into_raw(Box::new(command.clone())),
        None => std::ptr::null_mut(),
    }
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_free_command_list(commands: *mut Vec<flight_sdk::CommandRef>) {
    if !commands.is_null() { unsafe { drop(Box::from_raw(commands)); } }
}
"#;
