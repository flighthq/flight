//! flight-compiler: rust-only
//! Checks Rust kind accessors and enum key mappings.

use flight_statechart::{
    StatechartAtomicStateKind, StatechartComparison, StatechartInputKind,
    StatechartNestedStateKind, StatechartTransitionStatus, statechart_atomic_state_kind,
    statechart_comparison, statechart_input_kind, statechart_nested_state_kind,
    statechart_transition_status,
};

mod statechart_atomic_state_kind {
    use super::*;

    #[test]
    fn returns_the_built_in_atomic_state_kind() {
        assert_eq!(statechart_atomic_state_kind(), StatechartAtomicStateKind);
        assert_eq!(statechart_atomic_state_kind(), "Statechart.Atomic");
    }
}

mod statechart_comparison {
    use super::*;

    #[test]
    fn maps_every_exact_key_to_its_value_and_refuses_others() {
        for (label, value) in [
            ("Equal", StatechartComparison::Equal),
            ("GreaterThan", StatechartComparison::GreaterThan),
            (
                "GreaterThanOrEqual",
                StatechartComparison::GreaterThanOrEqual,
            ),
            ("LessThan", StatechartComparison::LessThan),
            ("LessThanOrEqual", StatechartComparison::LessThanOrEqual),
            ("NotEqual", StatechartComparison::NotEqual),
        ] {
            assert_eq!(statechart_comparison(label), Some(value as u32), "{label}");
        }
        assert_eq!(statechart_comparison("equal"), None);
        assert_eq!(statechart_comparison(""), None);
    }
}

mod statechart_input_kind {
    use super::*;

    #[test]
    fn maps_every_exact_key_to_its_value_and_refuses_others() {
        for (label, value) in [
            ("Boolean", StatechartInputKind::Boolean),
            ("Number", StatechartInputKind::Number),
            ("Trigger", StatechartInputKind::Trigger),
        ] {
            assert_eq!(statechart_input_kind(label), Some(value as u32), "{label}");
        }
        assert_eq!(statechart_input_kind("Bool"), None);
    }
}

mod statechart_nested_state_kind {
    use super::*;

    #[test]
    fn returns_the_built_in_nested_state_kind() {
        assert_eq!(statechart_nested_state_kind(), StatechartNestedStateKind);
        assert_eq!(statechart_nested_state_kind(), "Statechart.Nested");
    }
}

mod statechart_transition_status {
    use super::*;

    #[test]
    fn maps_every_exact_key_to_its_value_and_refuses_others() {
        for (label, value) in [
            (
                "ConditionsUnmet",
                StatechartTransitionStatus::ConditionsUnmet,
            ),
            (
                "ExitTimePending",
                StatechartTransitionStatus::ExitTimePending,
            ),
            ("InvalidRegion", StatechartTransitionStatus::InvalidRegion),
            (
                "MissingRegionDuration",
                StatechartTransitionStatus::MissingRegionDuration,
            ),
            ("NoTransitions", StatechartTransitionStatus::NoTransitions),
            ("Ready", StatechartTransitionStatus::Ready),
            ("Transitioning", StatechartTransitionStatus::Transitioning),
        ] {
            assert_eq!(
                statechart_transition_status(label),
                Some(value as u32),
                "{label}"
            );
        }
        assert_eq!(statechart_transition_status("Pending"), None);
    }
}
