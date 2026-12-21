//! flight-compiler: rust-only
//! Rust lookup helpers expose the wire values held in TypeScript tables.

use flight_abc::{abc_multiname_kind, abc_opcode, abc_trait_kind};

mod abc_multiname_kind {
    use super::*;

    #[test]
    fn returns_the_wire_byte_for_exact_multiname_labels() {
        assert_eq!(abc_multiname_kind("QName"), Some(0x07));
        assert_eq!(abc_multiname_kind("MultinameLA"), Some(0x1c));
        assert_eq!(abc_multiname_kind("TypeName"), Some(0x1d));
        assert_eq!(abc_multiname_kind("Qname"), None);
    }
}

mod abc_opcode {
    use super::*;

    #[test]
    fn returns_sparse_opcode_bytes_and_preserves_case() {
        assert_eq!(abc_opcode("Nop"), Some(0x02));
        assert_eq!(abc_opcode("LookupSwitch"), Some(0x1b));
        assert_eq!(abc_opcode("URShift"), Some(0xa7));
        assert_eq!(abc_opcode("Timestamp"), Some(0xf3));
        assert_eq!(abc_opcode("UrShift"), None);
        assert_eq!(abc_opcode(" Timestamp"), None);
    }
}

mod abc_trait_kind {
    use super::*;

    #[test]
    fn distinguishes_the_zero_slot_tag_from_an_unknown_label() {
        assert_eq!(abc_trait_kind("Slot"), Some(0));
        assert_eq!(abc_trait_kind("Class"), Some(4));
        assert_eq!(abc_trait_kind("Const"), Some(6));
        assert_eq!(abc_trait_kind("slot"), None);
        assert_eq!(abc_trait_kind(""), None);
    }
}
