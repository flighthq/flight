//! flight-compiler: target-native

use flight_shading::contract::*;

mod is_built_in_modifier_slot {
    use super::*;

    #[test]
    fn accepts_every_built_in_slot() {
        let slots = flight_shading::MODIFIER_SLOT;
        assert_eq!(
            slots.iter().map(|(name, _)| *name).collect::<Vec<_>>(),
            [
                "Diffuse", "Effect", "Emissive", "Normal", "Specular", "Vertex"
            ]
        );
        for &(name, slot) in slots {
            assert_eq!(name, slot);
            assert!(is_built_in_modifier_slot(slot));
        }
    }

    #[test]
    fn rejects_arbitrary_strings() {
        assert!(!is_built_in_modifier_slot(""));
        assert!(!is_built_in_modifier_slot("diffuse"));
    }

    #[test]
    fn rejects_reserved_and_vendor_prefixed_slots() {
        assert!(!is_built_in_modifier_slot("Ambient"));
        assert!(!is_built_in_modifier_slot("Shadow"));
        assert!(!is_built_in_modifier_slot("acme.Weird"));
    }
}
