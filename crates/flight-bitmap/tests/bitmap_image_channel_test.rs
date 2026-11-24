//! flight-compiler: target-native

use flight_bitmap::contract::*;

mod image_channel {
    use super::*;

    #[test]
    fn maps_each_exact_key_to_its_byte_offset() {
        assert_eq!(image_channel("Red"), Some(ImageChannel::Red as u32));
        assert_eq!(image_channel("Green"), Some(ImageChannel::Green as u32));
        assert_eq!(image_channel("Blue"), Some(ImageChannel::Blue as u32));
        assert_eq!(image_channel("Alpha"), Some(3));
    }

    #[test]
    fn rejects_inexact_and_unknown_keys() {
        assert_eq!(image_channel("red"), None);
        assert_eq!(image_channel("A"), None);
        assert_eq!(image_channel(""), None);
    }
}

mod image_channel_values {
    use super::*;

    #[test]
    fn red_is_zero() {
        assert_eq!(ImageChannel::Red as u8, 0);
    }

    #[test]
    fn green_is_one() {
        assert_eq!(ImageChannel::Green as u8, 1);
    }

    #[test]
    fn blue_is_two() {
        assert_eq!(ImageChannel::Blue as u8, 2);
    }

    #[test]
    fn alpha_is_three() {
        assert_eq!(ImageChannel::Alpha as u8, 3);
    }
}
