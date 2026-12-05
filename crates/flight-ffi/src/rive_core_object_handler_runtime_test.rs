use std::sync::Arc;

use super::*;

#[test]
fn c_reregisters_an_sdk_handler_read_from_a_registry_entry() {
    let registry = unsafe { flight_create_rive_import_registry() };
    unsafe { flight_register_rive_layout_handlers(registry) };
    let before = unsafe { flight_get_rive_import_registry_handlers_len(registry) };
    assert!(before > 0);
    let entry = unsafe { flight_get_rive_import_registry_handlers_at(registry, 0) };
    let handler = unsafe { flight_get_rive_core_object_handler_entry_handle(entry) };
    assert!(!handler.is_null());
    assert!(
        unsafe { flight_get_rive_core_object_handler_entry_handle(std::ptr::null()) }.is_null()
    );

    unsafe { flight_register_rive_core_object_handler(registry, 990_001, std::ptr::null()) };
    assert_eq!(
        unsafe { flight_get_rive_import_registry_handlers_len(registry) },
        before,
        "a NULL handler registers nothing"
    );

    unsafe { flight_register_rive_core_object_handler(registry, 990_001, handler.cast()) };
    assert_eq!(
        unsafe { flight_get_rive_import_registry_handlers_len(registry) },
        before + 1
    );
    let added = unsafe { &*flight_get_rive_import_registry_handlers_at(registry, before) };
    assert_eq!(added.type_key, 990_001);
    assert!(Arc::ptr_eq(&added.handle, unsafe { &*handler }));

    unsafe { flight_free_rive_core_object_handler(handler) };
    unsafe { flight_free_rive_import_registry(registry) };
}
