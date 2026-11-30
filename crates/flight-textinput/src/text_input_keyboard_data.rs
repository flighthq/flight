//! flight-compiler: rust-only

use flight_input::InputKeyboardData;

/// Creates a default keyboard record for callers to populate before handling it as text input.
// flight-lint: allow(conform-extra) D5: native callers need an owner for the text-input keyboard record
// flight-ffi: root-state-seam
pub fn create_text_input_keyboard_data() -> InputKeyboardData {
    return InputKeyboardData::default();
}
