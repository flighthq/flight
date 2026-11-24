//! flight-compiler: rust-only

use flight_textlayout::TextSelectionRectangle;

/// Creates a zeroed output rectangle for a caret query.
// flight-lint: allow(conform-extra) D5: native callers need an owner for the caret query output
// flight-ffi: root-state-seam
pub fn create_text_input_caret_rectangle() -> TextSelectionRectangle {
    return TextSelectionRectangle::default();
}

#[cfg(test)]
mod tests {
    use flight_textlayout::TextSelectionRectangle;

    #[test]
    fn creates_a_zeroed_caret_rectangle() {
        assert_eq!(
            crate::create_text_input_caret_rectangle(),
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
