//! flight-compiler: rust-only
use crate::types::*;

/// Creates an empty caller-owned image: no pixels, zero width and height. A caller sets its width,
/// height and `width * height * 4` straight RGBA bytes before encoding it.
// flight-lint: allow(conform-extra) D5: native callers author the DecodedImage TS callers write as an object literal
// flight-ffi: root-state-seam
pub fn create_decoded_image() -> DecodedImage {
    return DecodedImage {
        data: Box::new([]),
        height: 0,
        width: 0,
    };
}
