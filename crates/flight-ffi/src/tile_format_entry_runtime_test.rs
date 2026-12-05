use std::ffi::CStr;
use std::sync::Arc;

use super::*;

fn take_string(text: *mut std::ffi::c_char) -> String {
    assert!(!text.is_null());
    let value = unsafe { CStr::from_ptr(text) }
        .to_str()
        .unwrap()
        .to_string();
    unsafe { flight_free_string(text) };
    return value;
}

#[test]
fn c_registers_a_built_in_tilemap_format_entry_under_a_new_kind() {
    let descriptor = unsafe { flight_tiled_tmj_tilemap_format() };
    assert_eq!(
        take_string(unsafe { flight_get_tilemap_format_descriptor_kind(descriptor) }),
        unsafe { &*descriptor }.kind
    );
    let borrowed = unsafe { flight_get_tilemap_format_descriptor_entry(descriptor) };
    assert!(std::ptr::eq(borrowed, &unsafe { &*descriptor }.entry));
    assert!(unsafe { flight_get_tilemap_format_descriptor_entry(std::ptr::null()) }.is_null());
    assert!(unsafe { flight_clone_tilemap_format_entry(std::ptr::null()) }.is_null());

    let registry = unsafe { flight_create_default_tilemap_registry() };
    unsafe { flight_register_tilemap_format(registry, c"acme.tmj".as_ptr(), std::ptr::null_mut()) };
    assert!(unsafe { flight_get_tilemap_format(registry, c"acme.tmj".as_ptr()) }.is_null());

    let entry = unsafe { flight_clone_tilemap_format_entry(borrowed) };
    assert!(Arc::ptr_eq(
        &unsafe { &*entry }.parse,
        &unsafe { &*borrowed }.parse
    ));
    unsafe { flight_register_tilemap_format(registry, c"acme.tmj".as_ptr(), entry) };
    let registered = unsafe { flight_get_tilemap_format(registry, c"acme.tmj".as_ptr()) };
    assert!(!registered.is_null());
    assert!(Arc::ptr_eq(
        &unsafe { &*registered }.detect,
        &unsafe { &*borrowed }.detect
    ));

    let spare = unsafe { flight_clone_tilemap_format_entry(borrowed) };
    unsafe { flight_free_tilemap_format_entry(spare) };
    unsafe { flight_free_tilemap_format_entry_kind_map(registry) };
    unsafe { flight_free_tilemap_format_descriptor(descriptor) };
}

#[test]
fn c_registers_a_built_in_tileset_format_entry_under_a_new_kind() {
    let descriptor = unsafe { flight_tiled_tsx_tileset_format() };
    assert_eq!(
        take_string(unsafe { flight_get_tileset_format_descriptor_kind(descriptor) }),
        unsafe { &*descriptor }.kind
    );
    let borrowed = unsafe { flight_get_tileset_format_descriptor_entry(descriptor) };
    let registry = unsafe { flight_create_default_tileset_registry() };
    let entry = unsafe { flight_clone_tileset_format_entry(borrowed) };
    unsafe { flight_register_tileset_format(registry, c"acme.tsx".as_ptr(), entry) };
    let registered = unsafe { flight_get_tileset_format(registry, c"acme.tsx".as_ptr()) };
    assert!(!registered.is_null());
    assert!(Arc::ptr_eq(
        &unsafe { &*registered }.parse,
        &unsafe { &*borrowed }.parse
    ));
    unsafe { flight_free_tileset_format_entry_kind_map(registry) };
    unsafe { flight_free_tileset_format_descriptor(descriptor) };
}
