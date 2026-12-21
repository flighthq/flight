//! flight-compiler: rust-only
//! Checks Rust accessors for AWD wire constants.

use flight_scene3d_formats::*;

mod awd2_block_header_bytes {
    use super::*;

    #[test]
    fn returns_the_block_header_byte_length() {
        assert_eq!(awd2_block_header_bytes(), 11);
        assert_eq!(awd2_block_header_bytes(), AWD2_BLOCK_HEADER_BYTES);
    }
}

mod awd2_compression_deflate {
    use super::*;

    #[test]
    fn returns_the_deflate_compression_byte() {
        assert_eq!(awd2_compression_deflate(), 1);
        assert_eq!(awd2_compression_deflate(), AWD2_COMPRESSION_DEFLATE);
    }
}

mod awd2_compression_lzma {
    use super::*;

    #[test]
    fn returns_the_lzma_compression_byte() {
        assert_eq!(awd2_compression_lzma(), 2);
        assert_eq!(awd2_compression_lzma(), AWD2_COMPRESSION_LZMA);
    }
}

mod awd2_compression_none {
    use super::*;

    #[test]
    fn returns_the_uncompressed_body_byte() {
        assert_eq!(awd2_compression_none(), 0);
        assert_eq!(awd2_compression_none(), AWD2_COMPRESSION_NONE);
    }
}

mod awd2_header_bytes {
    use super::*;

    #[test]
    fn returns_the_file_header_byte_length() {
        assert_eq!(awd2_header_bytes(), 12);
        assert_eq!(awd2_header_bytes(), AWD2_HEADER_BYTES);
    }
}
