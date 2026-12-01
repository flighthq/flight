//! flight-compiler: rust-only
use flight_image_codec::contract::*;

mod create_decoded_image {
    use super::*;

    #[test]
    fn creates_an_empty_zero_sized_image() {
        let image = create_decoded_image();
        assert_eq!(image.width, 0);
        assert_eq!(image.height, 0);
        assert!(image.data.is_empty());
    }
}
