//! flight-compiler: rust-only

use flight_input::InputKeyboardData;

/// Creates a default keyboard record for callers to populate before handling it as text input.
// flight-lint: allow(conform-extra) D5: native callers need an owner for the text-input keyboard record
// flight-ffi: root-state-seam
pub fn create_text_input_keyboard_data() -> InputKeyboardData {
    return InputKeyboardData::default();
}

#[cfg(test)]
mod tests {
    use flight_input::{InputKeyboardData, KEY_CODE_LEFT};
    use flight_text::create_rich_text;

    use crate::{
        create_text_input_keyboard_data, enable_text_input, get_text_input_caret_index,
        handle_text_input_keyboard, insert_text_input, set_text_input_selection,
    };

    #[test]
    fn accepts_a_numeric_key_code_with_default_options() {
        let mut data = create_text_input_keyboard_data();
        assert_eq!(data, InputKeyboardData::default());

        let text = create_rich_text(None);
        enable_text_input(&text, None);
        insert_text_input(&text, "abc");
        set_text_input_selection(&text, 2, 2);

        data.key_code = KEY_CODE_LEFT;
        assert!(handle_text_input_keyboard(&text, &data, None));
        assert_eq!(get_text_input_caret_index(&text), 1);
    }
}
