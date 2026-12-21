//! flight-compiler: rust-only
//! TypeScript uses the CFF constants directly.

use flight_font_formats::*;

mod cff_operator_charstrings {
    use super::*;

    #[test]
    fn returns_the_dict_operator_key() {
        assert_eq!(cff_operator_charstrings(), 17);
    }
}

mod cff_operator_fd_array {
    use super::*;

    #[test]
    fn returns_the_dict_operator_key() {
        assert_eq!(cff_operator_fd_array(), 1236);
    }
}

mod cff_operator_fd_select {
    use super::*;

    #[test]
    fn returns_the_dict_operator_key() {
        assert_eq!(cff_operator_fd_select(), 1237);
    }
}

mod cff_operator_private {
    use super::*;

    #[test]
    fn returns_the_dict_operator_key() {
        assert_eq!(cff_operator_private(), 18);
    }
}

mod cff_operator_ros {
    use super::*;

    #[test]
    fn returns_the_dict_operator_key() {
        assert_eq!(cff_operator_ros(), 1230);
    }
}

mod cff_operator_subrs {
    use super::*;

    #[test]
    fn returns_the_dict_operator_key() {
        assert_eq!(cff_operator_subrs(), 19);
    }
}
