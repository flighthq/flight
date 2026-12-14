//! flight-compiler: target-native

use std::sync::{Arc, Mutex, RwLock};

use flight_log::contract::*;
use flight_signals::connect_signal;

fn test_state() -> LogStateRef {
    return Arc::new(RwLock::new(create_log_state()));
}

// Records the message of every entry a signal delivers.
fn record_signal(signal: &flight_signals::Signal<LogEntry>) -> Arc<Mutex<Vec<String>>> {
    let received: Arc<Mutex<Vec<String>>> = Arc::new(Mutex::new(Vec::new()));
    let sink = received.clone();
    connect_signal(
        signal,
        Arc::new(move |entry: &LogEntry| {
            if let LogData::Message(message) = &entry.data {
                sink.lock().unwrap().push(message.clone());
            }
        }),
        None,
    );
    return received;
}

mod enable_log_signals {
    use super::*;

    #[test]
    fn installs_the_group_as_an_ordinary_sink_on_the_state() {
        let state = test_state();
        let signals = enable_log_signals(&state);
        let sinks = state.read().unwrap().sinks.clone();
        assert_eq!(sinks.len(), 1);
        assert!(Arc::ptr_eq(&sinks[0], &signals.sink));
    }

    #[test]
    fn installs_a_separate_group_on_each_call() {
        let state = test_state();
        let a = enable_log_signals(&state);
        let b = enable_log_signals(&state);
        assert!(!Arc::ptr_eq(&a.on_log_entry.data, &b.on_log_entry.data));
        assert_eq!(state.read().unwrap().sinks.len(), 2);
    }

    #[test]
    fn fires_on_log_entry_for_every_emitted_entry_in_sink_order() {
        let state = test_state();
        let order: Arc<Mutex<Vec<String>>> = Arc::new(Mutex::new(Vec::new()));
        let before = order.clone();
        add_log_sink(
            &state,
            Arc::new(move |_: &LogEntry| before.lock().unwrap().push("before".to_string())),
        );
        let signals = enable_log_signals(&state);
        let during = order.clone();
        connect_signal(
            &signals.on_log_entry,
            Arc::new(move |_: &LogEntry| during.lock().unwrap().push("signal".to_string())),
            None,
        );
        let after = order.clone();
        add_log_sink(
            &state,
            Arc::new(move |_: &LogEntry| after.lock().unwrap().push("after".to_string())),
        );
        log(&state, 0.0, LogLevel::Info, "entry".into(), None);
        assert_eq!(*order.lock().unwrap(), vec!["before", "signal", "after"]);
    }

    #[test]
    fn fires_on_log_error_only_for_error_level_entries() {
        let state = test_state();
        let signals = enable_log_signals(&state);
        let errors = record_signal(&signals.on_log_error);
        log(&state, 0.0, LogLevel::Info, "not-error".into(), None);
        log(&state, 0.0, LogLevel::Error, "is-error".into(), None);
        assert_eq!(*errors.lock().unwrap(), vec!["is-error"]);
    }

    #[test]
    fn stops_delivery_once_its_sink_is_removed() {
        let state = test_state();
        let signals = enable_log_signals(&state);
        let received = record_signal(&signals.on_log_entry);
        assert!(remove_log_sink(&state, &signals.sink));
        log(&state, 0.0, LogLevel::Error, "dropped".into(), None);
        assert!(received.lock().unwrap().is_empty());
    }
}
