use flight_resource::*;

fn get_state_ordinal(state: ResourceResolutionState) -> u32 {
    return match state {
        ResourceResolutionState::Failed => 0,
        ResourceResolutionState::Loading => 1,
        ResourceResolutionState::Resolved => 2,
        ResourceResolutionState::Unresolved => 3,
    };
}

mod resource_resolution_state {
    use super::*;

    #[test]
    fn is_a_closed_four_member_vocabulary() {
        assert_eq!(get_state_ordinal(ResourceResolutionState::Failed), 0);
        assert_eq!(get_state_ordinal(ResourceResolutionState::Loading), 1);
        assert_eq!(get_state_ordinal(ResourceResolutionState::Resolved), 2);
        assert_eq!(get_state_ordinal(ResourceResolutionState::Unresolved), 3);
    }

    /// flight-compiler: rust-only
    #[test]
    fn projects_exact_serialized_labels_to_stable_ordinals() {
        let cases = [
            ("Failed", ResourceResolutionState::Failed),
            ("Loading", ResourceResolutionState::Loading),
            ("Resolved", ResourceResolutionState::Resolved),
            ("Unresolved", ResourceResolutionState::Unresolved),
        ];
        for (ordinal, (label, state)) in cases.into_iter().enumerate() {
            let parsed = flight_resource::resource_resolution_state(label);
            assert_eq!(parsed, Some(state));
            assert_eq!(parsed.map(|value| value as usize), Some(ordinal));
        }
        for label in ["failed", "Resolved ", ""] {
            assert_eq!(flight_resource::resource_resolution_state(label), None);
        }
    }
}
