//! flight-compiler: target-native

use std::sync::{Arc, Mutex, RwLock};

use crate::interaction_fixture;
use flight_interaction::contract::*;
use flight_log::{
    LogData, LogEntry, LogStateRef, LogValue, add_log_sink, create_log_state,
    create_memory_log_sink, get_memory_log_sink_entries,
};
use flight_node::{NodeRef, add_node_child};

// The connect guard is process-wide, so tests that install it run one at a time.
static GUARD_LOCK: Mutex<()> = Mutex::new(());

fn clock() -> Arc<dyn Fn() -> f64 + Send + Sync> {
    return Arc::new(|| 0.0);
}

// Connects one listener on `target` with the guard enabled and returns the warnings it logged.
fn connect_with_guards(
    root: &NodeRef,
    target: &NodeRef,
    name: InteractionSignalName,
) -> Vec<String> {
    let log_state: LogStateRef = Arc::new(RwLock::new(create_log_state()));
    let sink = create_memory_log_sink(8);
    add_log_sink(&log_state, sink.sink.clone());
    enable_interaction_guards(&log_state, clock());
    let manager = interaction_fixture::shared_manager_for(root);
    let slot: AnyInteractionSignalSlot = Arc::new(|_data: &PointerEventData| {});
    connect_interaction_signal(&manager, target, name, slot, None);
    disable_interaction_guards();
    let mut entries: Vec<LogEntry> = Vec::new();
    get_memory_log_sink_entries(&mut entries, &sink);
    return entries
        .iter()
        .filter_map(|entry| match &entry.data {
            LogData::Record(record) => match record.get("message") {
                Some(LogValue::Str(message)) => Some(message.clone()),
                _ => None,
            },
            _ => None,
        })
        .collect();
}

mod disable_interaction_guards {
    use super::*;

    #[test]
    fn stops_the_guard_from_warning() {
        let _serial = GUARD_LOCK.lock().unwrap_or_else(|error| error.into_inner());
        let root = interaction_fixture::node();
        let log_state: LogStateRef = Arc::new(RwLock::new(create_log_state()));
        let sink = create_memory_log_sink(8);
        add_log_sink(&log_state, sink.sink.clone());
        enable_interaction_guards(&log_state, clock());
        disable_interaction_guards();
        let manager = interaction_fixture::shared_manager_for(&root);
        let slot: AnyInteractionSignalSlot = Arc::new(|_data: &PointerEventData| {});
        connect_interaction_signal(
            &manager,
            &root,
            InteractionSignalName::OnPointerDown,
            slot,
            None,
        );
        let mut entries: Vec<LogEntry> = Vec::new();
        get_memory_log_sink_entries(&mut entries, &sink);
        assert!(entries.is_empty());
    }
}

mod enable_interaction_guards {
    use super::*;

    #[test]
    fn warns_once_when_a_listener_targets_a_node_with_no_hit_testable_subtree() {
        let _serial = GUARD_LOCK.lock().unwrap_or_else(|error| error.into_inner());
        let root = interaction_fixture::node();
        let messages = connect_with_guards(&root, &root, InteractionSignalName::OnPointerDown);
        assert_eq!(messages.len(), 1);
        assert!(
            messages[0].contains("setNodeHitTestEnabled"),
            "{messages:?}"
        );
        assert!(messages[0].contains("'onPointerDown'"), "{messages:?}");
    }

    #[test]
    fn does_not_warn_when_the_target_subtree_has_an_opted_in_node() {
        let _serial = GUARD_LOCK.lock().unwrap_or_else(|error| error.into_inner());
        let root = interaction_fixture::node();
        let child = interaction_fixture::interactive_node();
        add_node_child(&root, &child);
        let messages = connect_with_guards(&root, &root, InteractionSignalName::OnPointerDown);
        assert!(messages.is_empty(), "{messages:?}");
    }
}

mod explain_interaction_hit_eligibility {
    use super::*;

    #[test]
    fn uninitialised_node_not_eligible() {
        let node = interaction_fixture::node();
        let result = explain_interaction_hit_eligibility(&node);
        assert!(!result.eligible);
        assert!(!result.has_eligible_in_subtree);
    }

    #[test]
    fn enabled_node_is_eligible() {
        let node = interaction_fixture::interactive_node();
        let result = explain_interaction_hit_eligibility(&node);
        assert!(result.eligible);
    }
}

mod set_interaction_connect_guard {
    use super::*;

    #[test]
    fn set_none_does_not_panic() {
        let _serial = GUARD_LOCK.lock().unwrap_or_else(|error| error.into_inner());
        set_interaction_connect_guard(None);
    }
}
