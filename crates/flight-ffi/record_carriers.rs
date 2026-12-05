//! Plain input records C builds for consumers that only borrow them: a spritesheet frame name
//! pattern and the pointer modifiers a selection policy reads.
//!
//! Neither record has a constructor in its crate (TypeScript writes them as object literals), so
//! each gets a caller-owned constructor over its full field set and a paired free.

pub const SOURCE: &str = r#"#[doc = "flight-ffi contract|Creates a caller-owned SpritesheetFramePatternName from a copy of value, for flight_create_spritesheet_frame_pattern_from_name: a region name matches when it equals or starts with value. NULL or invalid UTF-8 value returns NULL."]
#[doc = "flight-ffi ownership|owned-return|flight_free_spritesheet_frame_pattern_name|flight_sdk::SpritesheetFramePatternName"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_create_spritesheet_frame_pattern_name(value: *const std::ffi::c_char) -> *mut flight_sdk::SpritesheetFramePatternName {
    let Some(value) = (unsafe { ffi_c_str(value) }) else { return std::ptr::null_mut(); };
    Box::into_raw(Box::new(flight_sdk::SpritesheetFramePatternName { value: value.to_owned() }))
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_free_spritesheet_frame_pattern_name(pattern: *mut flight_sdk::SpritesheetFramePatternName) {
    if !pattern.is_null() {
        unsafe { drop(Box::from_raw(pattern)); }
    }
}
#[doc = "flight-ffi contract|Creates a caller-owned SelectionModifierState holding which pointer modifier keys are down, for the pointer selection policies."]
#[doc = "flight-ffi ownership|owned-return|flight_free_selection_modifier_state|flight_sdk::SelectionModifierState"]
#[unsafe(no_mangle)]
pub extern "C" fn flight_create_selection_modifier_state(alt_key: bool, ctrl_key: bool, meta_key: bool, shift_key: bool) -> *mut flight_sdk::SelectionModifierState {
    Box::into_raw(Box::new(flight_sdk::SelectionModifierState { alt_key, ctrl_key, meta_key, shift_key }))
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn flight_free_selection_modifier_state(state: *mut flight_sdk::SelectionModifierState) {
    if !state.is_null() {
        unsafe { drop(Box::from_raw(state)); }
    }
}
"#;
