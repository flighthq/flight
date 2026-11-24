//! flight-compiler: target-native

use flight_scene3d_formats::*;

mod awd2_block_header_bytes {
    use super::*;

    #[test]
    fn returns_the_block_header_byte_length() {
        assert_eq!(awd2_block_header_bytes(), 11);
        assert_eq!(awd2_block_header_bytes(), AWD2_BLOCK_HEADER_BYTES);
    }
}
