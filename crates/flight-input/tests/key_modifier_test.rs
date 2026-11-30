//! flight-compiler: target-native

mod key_modifier {
    use flight_input::key_modifier;

    #[test]
    fn returns_the_zero_mask_and_each_individual_mask() {
        for (key, mask) in [
            ("NONE", 0),
            ("LEFT_SHIFT", 0x0001),
            ("RIGHT_SHIFT", 0x0002),
            ("LEFT_CTRL", 0x0040),
            ("RIGHT_CTRL", 0x0080),
            ("LEFT_ALT", 0x0100),
            ("RIGHT_ALT", 0x0200),
            ("LEFT_META", 0x0400),
            ("RIGHT_META", 0x0800),
            ("NUM_LOCK", 0x1000),
            ("CAPS_LOCK", 0x2000),
            ("MODE", 0x4000),
        ] {
            assert_eq!(key_modifier(key), Some(mask), "{key}");
        }
    }

    #[test]
    fn combines_the_left_and_right_bits() {
        for (key, left, right) in [
            ("SHIFT", "LEFT_SHIFT", "RIGHT_SHIFT"),
            ("CTRL", "LEFT_CTRL", "RIGHT_CTRL"),
            ("ALT", "LEFT_ALT", "RIGHT_ALT"),
            ("META", "LEFT_META", "RIGHT_META"),
        ] {
            let combined = key_modifier(left).unwrap() | key_modifier(right).unwrap();
            assert_eq!(key_modifier(key), Some(combined), "{key}");
        }
    }

    #[test]
    fn rejects_non_exact_keys() {
        for key in ["none", "Shift", "SHIFT ", "LEFT_CONTROL", "", "UNKNOWN"] {
            assert_eq!(key_modifier(key), None, "{key:?}");
        }
    }
}
