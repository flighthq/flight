//! C-owned list storage for display-mode enumeration.

pub const SOURCE: &str = r#"#[doc = "flight-ffi contract|Creates an empty caller-owned screen-mode list for flight_get_screen_display_modes."]
#[doc = "flight-ffi ownership|owned-return|flight_free_screen_mode_list|FfiVecHandle<flight_sdk::ScreenMode>"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_create_screen_mode_list() -> *mut FfiVecHandle<flight_sdk::ScreenMode> {
    return unsafe { flight_vec_screen_mode_create() };
}
#[doc = "flight-ffi contract|Returns the number of modes in the list; a NULL list has none."]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_get_screen_mode_list_length(modes: *const FfiVecHandle<flight_sdk::ScreenMode>) -> usize {
    return unsafe { flight_vec_screen_mode_len(modes) };
}
#[doc = "flight-ffi contract|Borrows the mode at index until the list is next mutated or freed. Returns NULL for a NULL list or an index past the end."]
#[doc = "flight-ffi ownership|borrowed|the screen-mode list remains live and unchanged"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_get_screen_mode_list_item(modes: *const FfiVecHandle<flight_sdk::ScreenMode>, index: usize) -> *const flight_sdk::ScreenMode {
    return unsafe { flight_vec_screen_mode_get(modes, index) };
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_free_screen_mode_list(modes: *mut FfiVecHandle<flight_sdk::ScreenMode>) {
    unsafe { flight_vec_screen_mode_free(modes) };
}
"#;
