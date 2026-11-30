//! flight-compiler: rust-only

mod key_code {
    #[test]
    fn matches_all_declared_key_codes() {
        // Read the canonical declarations independently of the lookup table.
        let mut count = 0;
        for declaration in include_str!("../src/key_code.rs")
            .lines()
            .filter_map(|line| line.strip_prefix("pub const KEY_CODE_"))
        {
            let (label, literal) = declaration
                .strip_suffix(';')
                .unwrap()
                .split_once(": i32 = ")
                .unwrap();
            let expected = i32::from_str_radix(literal.strip_prefix("0x").unwrap(), 16).unwrap();
            assert_eq!(flight_input::key_code(label), Some(expected), "{label}");
            count += 1;
        }
        assert_eq!(count, 235);
    }

    #[test]
    fn rejects_non_exact_keys() {
        assert_eq!(flight_input::key_code("UNKNOWN"), Some(0));
        for label in ["", "a", "KEY_CODE_A", "A ", "F25", "NOT_A_KEY_CODE"] {
            assert_eq!(flight_input::key_code(label), None, "{label:?}");
        }
    }
}
