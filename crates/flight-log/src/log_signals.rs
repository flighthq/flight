//! flight-compiler: target-native
//! TypeScript allocates its own signal entity and binds the sink to its signal objects.

use std::sync::Arc;

use flight_signals::{create_signal, emit_signal};

use crate::log::{
    LogEntry, LogLevel, LogSignals, LogSink, LogStateRef, add_log_sink, create_log_signals_entity,
};

/// Installs a new log signals group on `state` as an ordinary sink and returns it (TS
/// `enableLogSignals`). Each call installs its own group; remove one with
/// `remove_log_sink(state, &signals.sink)`. The signals receive entries in sink order,
/// synchronously, like any other sink.
// flight-lint: allow(conform-params) D5: caller-owned LogState replaces the hidden singleton
pub fn enable_log_signals(state: &LogStateRef) -> LogSignals {
    let on_log_entry = create_signal::<LogEntry>();
    let on_log_error = create_signal::<LogEntry>();
    let entry_signal = on_log_entry.clone();
    let error_signal = on_log_error.clone();
    let sink: LogSink = Arc::new(move |entry: &LogEntry| {
        emit_signal(&entry_signal, entry);
        if entry.level == LogLevel::Error {
            emit_signal(&error_signal, entry);
        }
    });
    add_log_sink(state, sink.clone());
    return create_log_signals_entity(on_log_entry, on_log_error, sink);
}
