//! flight-compiler: rust-only

mod create_text_input_keyboard_data {
    use flight_input::{InputKeyboardData, KEY_CODE_LEFT};
    use flight_text::create_rich_text;

    use flight_textinput::{
        create_text_input_keyboard_data, enable_text_input, get_text_input_caret_index,
        handle_text_input_keyboard, insert_text_input, set_text_input_selection,
    };

    #[test]
    fn accepts_a_numeric_key_code_with_default_options() {
        let mut data = create_text_input_keyboard_data();
        assert_eq!(
            data,
            InputKeyboardData {
                alt_key: false,
                caps_lock: false,
                code: String::new(),
                ctrl_key: false,
                key: String::new(),
                key_code: 0,
                location: 0,
                meta_key: false,
                modifier: 0,
                num_lock: false,
                repeat: false,
                shift_key: false,
                time_stamp: 0.0,
            }
        );

        let text = create_rich_text(None);
        enable_text_input(&text, None);
        insert_text_input(&text, "abc");
        set_text_input_selection(&text, 2, 2);

        data.key_code = KEY_CODE_LEFT;
        assert!(handle_text_input_keyboard(&text, &data, None));
        assert_eq!(get_text_input_caret_index(&text), 1);
    }
}
