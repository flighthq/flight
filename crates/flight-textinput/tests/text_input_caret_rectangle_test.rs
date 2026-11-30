//! flight-compiler: rust-only

mod create_text_input_caret_rectangle {
    use flight_textlayout::TextSelectionRectangle;

    #[test]
    fn creates_a_zeroed_caret_rectangle() {
        assert_eq!(
            flight_textinput::create_text_input_caret_rectangle(),
            TextSelectionRectangle {
                height: 0.0,
                line_index: 0,
                width: 0.0,
                x: 0.0,
                y: 0.0,
            }
        );
    }
}
