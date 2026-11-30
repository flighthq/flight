//! flight-compiler: rust-only

use flight_textlayout::TextSelectionRectangle;

/// Creates a zeroed output rectangle for a caret query.
// flight-lint: allow(conform-extra) D5: native callers need an owner for the caret query output
// flight-ffi: root-state-seam
pub fn create_text_input_caret_rectangle() -> TextSelectionRectangle {
    return TextSelectionRectangle::default();
}
