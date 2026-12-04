//! flight-compiler: target-native

use std::future::Future;
use std::pin::Pin;
use std::sync::{Arc, Mutex, RwLock};

use flight_entity::{Entity, EntityRuntimeSlot, FlightError, Ref};
use flight_stream::{SharedFuture, create_shared_future};
use futures::channel::oneshot;

use crate::log::{
    LogEntry, LogFormatter, LogSink, LogStateRef, format_console_capture_envelope,
    format_json_log_entry, remove_log_sink,
};

/// Result of synchronous admission of one complete line.
// flight-lint: allow(f64) retryAfterMs is a millisecond duration shared with TypeScript
#[derive(Clone, Debug, PartialEq)]
pub enum LogTransportWriteOutcome {
    Accepted,
    Backpressure { retry_after_ms: Option<f64> },
    Destroyed,
    OperationFailed { message: String },
}

/// Strongest boundary that all lines covered by a flush reached.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(u32)]
pub enum LogTransportDeliveryBoundary {
    DurableStorage,
    OperatingSystem,
    ProcessBuffer,
    RemoteAcknowledged,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum LogTransportFlushOutcome {
    Drained {
        delivery: LogTransportDeliveryBoundary,
    },
    Destroyed,
    OperationFailed {
        message: String,
    },
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum LogTransportDestroyOutcome {
    AlreadyDestroyed,
    Destroyed,
    OperationFailed { message: String },
}

pub type LogTransportFuture<'a, T> =
    Pin<Box<dyn Future<Output = Result<T, FlightError>> + Send + 'a>>;

/// Caller-configured line destination. An accepted write enters the transport's FIFO.
pub trait LogTransport: Entity + Send + Sync {
    fn write(&self, line: String) -> LogTransportWriteOutcome;
    fn flush(&self) -> LogTransportFuture<'_, LogTransportFlushOutcome>;
    fn destroy(&self) -> LogTransportFuture<'_, LogTransportDestroyOutcome>;
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(u32)]
pub enum FileLogSinkDestroyReason {
    AlreadyDestroyed,
    Destroyed,
    OperationFailed,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct FileLogSinkDestroyOutcome {
    pub reason: FileLogSinkDestroyReason,
    pub flush: LogTransportFlushOutcome,
    pub destroy: LogTransportDestroyOutcome,
}

#[derive(Clone, Default)]
pub struct FileLogSinkOptions {
    pub formatter: Option<LogFormatter>,
}

/// A log sink that owns a single transport until teardown.
pub struct FileLogSink {
    runtime: EntityRuntimeSlot,
    pub sink: LogSink,
    intake: Arc<Mutex<FileLogSinkIntake>>,
}

flight_entity::impl_entity!(FileLogSink);

struct FileLogSinkIntake {
    transport: Option<Arc<dyn LogTransport>>,
    writes_in_flight: usize,
    signal_writes_finished: Option<oneshot::Sender<()>>,
    teardown: Option<SharedFuture<FileLogSinkDestroyOutcome>>,
}

/// Keeps the flush boundary behind a write even if the transport panics during admission.
struct ActiveLogWrite {
    transport: Arc<dyn LogTransport>,
    intake: Arc<Mutex<FileLogSinkIntake>>,
}

impl Drop for ActiveLogWrite {
    fn drop(&mut self) {
        let signal = {
            let mut intake = self.intake.lock().unwrap();
            intake.writes_in_flight -= 1;
            if intake.writes_in_flight == 0 {
                intake.signal_writes_finished.take()
            } else {
                None
            }
        };
        if let Some(signal) = signal {
            let _ = signal.send(());
        }
    }
}

/// Creates a sink that submits each formatted entry as one complete line to the owned transport.
pub fn create_file_log_sink(
    state: &LogStateRef,
    transport: Box<dyn LogTransport>,
    options: Option<&FileLogSinkOptions>,
) -> Ref<FileLogSink> {
    let state = Arc::downgrade(state);
    let formatter = options
        .and_then(|options| options.formatter.clone())
        .unwrap_or_else(|| {
            Arc::new(move |entry: &LogEntry| match state.upgrade() {
                Some(state) => format_json_log_entry(&state, entry),
                None => format_console_capture_envelope(entry),
            })
        });
    let intake = Arc::new(Mutex::new(FileLogSinkIntake {
        transport: Some(Arc::from(transport)),
        writes_in_flight: 0,
        signal_writes_finished: None,
        teardown: None,
    }));
    let admissions = intake.clone();
    let sink = Arc::new(move |entry: &LogEntry| {
        if admissions.lock().unwrap().transport.is_none() {
            return;
        }
        let mut line = formatter(entry);
        line.push('\n');
        let write = {
            let mut intake = admissions.lock().unwrap();
            let Some(transport) = intake.transport.clone() else {
                return;
            };
            intake.writes_in_flight += 1;
            ActiveLogWrite {
                transport,
                intake: admissions.clone(),
            }
        };
        write.transport.write(line);
    });
    return Arc::new(RwLock::new(FileLogSink {
        runtime: EntityRuntimeSlot::default(),
        intake,
        sink,
    }));
}

/// Stops admission, unregisters the sink and waits for its one flush and terminal teardown.
pub async fn destroy_file_log_sink(
    state: &LogStateRef,
    handle: &Ref<FileLogSink>,
) -> FileLogSinkDestroyOutcome {
    let (intake, sink) = {
        let handle = handle.read().unwrap();
        (handle.intake.clone(), handle.sink.clone())
    };
    let (teardown, repeated) = {
        let mut intake = intake.lock().unwrap();
        if let Some(previous) = &intake.teardown {
            (previous.clone(), true)
        } else {
            let transport = intake.transport.take().unwrap();
            remove_log_sink(state, &sink);
            let writes_finished = if intake.writes_in_flight == 0 {
                None
            } else {
                let (signal, finished) = oneshot::channel();
                intake.signal_writes_finished = Some(signal);
                Some(finished)
            };
            let teardown =
                create_shared_future(Box::pin(destroy_transport(transport, writes_finished)));
            intake.teardown = Some(teardown.clone());
            (teardown, false)
        }
    };
    let mut outcome = teardown.await;
    if repeated {
        outcome.reason = FileLogSinkDestroyReason::AlreadyDestroyed;
    }
    return outcome;
}

async fn destroy_transport(
    transport: Arc<dyn LogTransport>,
    writes_finished: Option<oneshot::Receiver<()>>,
) -> FileLogSinkDestroyOutcome {
    if let Some(finished) = writes_finished {
        let _ = finished.await;
    }
    let flush =
        transport
            .flush()
            .await
            .unwrap_or_else(|error| LogTransportFlushOutcome::OperationFailed {
                message: error.message,
            });
    let destroy = transport.destroy().await.unwrap_or_else(|error| {
        LogTransportDestroyOutcome::OperationFailed {
            message: error.message,
        }
    });
    let reason = if matches!(flush, LogTransportFlushOutcome::OperationFailed { .. })
        || matches!(destroy, LogTransportDestroyOutcome::OperationFailed { .. })
    {
        FileLogSinkDestroyReason::OperationFailed
    } else {
        FileLogSinkDestroyReason::Destroyed
    };
    return FileLogSinkDestroyOutcome {
        reason,
        flush,
        destroy,
    };
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{LogData, LogLevel, add_log_sink, create_log_state, log_info};
    use flight_entity::FlightErrorKind;
    use futures::executor::block_on;
    use futures::task::noop_waker_ref;
    use std::pin::pin;
    use std::sync::mpsc::{Receiver, Sender, channel};
    use std::task::Context;

    struct RecordingTransport {
        runtime: EntityRuntimeSlot,
        calls: Arc<Mutex<Vec<String>>>,
        fail_flush: bool,
        write_gate: Mutex<Option<(Sender<()>, Receiver<()>)>>,
    }

    flight_entity::impl_entity!(RecordingTransport);

    impl LogTransport for RecordingTransport {
        fn write(&self, line: String) -> LogTransportWriteOutcome {
            let gate = self.write_gate.lock().unwrap().take();
            if let Some((entered, release)) = gate {
                entered.send(()).unwrap();
                release.recv().unwrap();
            }
            self.calls.lock().unwrap().push(line);
            return LogTransportWriteOutcome::Accepted;
        }

        fn flush(&self) -> LogTransportFuture<'_, LogTransportFlushOutcome> {
            return Box::pin(async {
                self.calls.lock().unwrap().push("flush".to_string());
                if self.fail_flush {
                    return Err(FlightError {
                        kind: FlightErrorKind::Error,
                        message: "unavailable".to_string(),
                    });
                }
                return Ok(LogTransportFlushOutcome::Drained {
                    delivery: LogTransportDeliveryBoundary::OperatingSystem,
                });
            });
        }

        fn destroy(&self) -> LogTransportFuture<'_, LogTransportDestroyOutcome> {
            return Box::pin(async {
                self.calls.lock().unwrap().push("destroy".to_string());
                return Ok(LogTransportDestroyOutcome::Destroyed);
            });
        }
    }

    #[test]
    fn writes_json_lines_unregisters_and_preserves_both_outcomes_after_flush_failure() {
        let state = Arc::new(RwLock::new(create_log_state()));
        let calls = Arc::new(Mutex::new(Vec::new()));
        let sink = create_file_log_sink(
            &state,
            Box::new(RecordingTransport {
                runtime: EntityRuntimeSlot::default(),
                calls: calls.clone(),
                fail_flush: true,
                write_gate: Mutex::new(None),
            }),
            None,
        );
        add_log_sink(&state, sink.read().unwrap().sink.clone());
        log_info(&state, 0.0, "ready".into(), None);
        let outcome = block_on(destroy_file_log_sink(&state, &sink));
        assert_eq!(outcome.reason, FileLogSinkDestroyReason::OperationFailed);
        assert_eq!(
            outcome.flush,
            LogTransportFlushOutcome::OperationFailed {
                message: "unavailable".to_string(),
            }
        );
        assert_eq!(outcome.destroy, LogTransportDestroyOutcome::Destroyed);

        log_info(&state, 1.0, "discarded".into(), None);
        let repeated = block_on(destroy_file_log_sink(&state, &sink));
        assert_eq!(repeated.reason, FileLogSinkDestroyReason::AlreadyDestroyed);
        assert_eq!(repeated.flush, outcome.flush);
        assert_eq!(repeated.destroy, outcome.destroy);
        assert_eq!(
            *calls.lock().unwrap(),
            [
                concat!(
                    r#"{"__flight":true,"t":0,"level":"info","channel":null,"data":{"msg":"ready"}}"#,
                    "\n"
                ),
                "flush",
                "destroy",
            ]
        );
    }

    #[test]
    fn waits_for_a_write_in_flight_before_flushing() {
        let state = Arc::new(RwLock::new(create_log_state()));
        let calls = Arc::new(Mutex::new(Vec::new()));
        let (entered, write_entered) = channel();
        let (release, write_released) = channel();
        let handle = create_file_log_sink(
            &state,
            Box::new(RecordingTransport {
                runtime: EntityRuntimeSlot::default(),
                calls: calls.clone(),
                fail_flush: false,
                write_gate: Mutex::new(Some((entered, write_released))),
            }),
            Some(&FileLogSinkOptions {
                formatter: Some(Arc::new(|_| "pending line".to_string())),
            }),
        );
        let sink = handle.read().unwrap().sink.clone();
        let writer = std::thread::spawn(move || {
            sink(&LogEntry {
                level: LogLevel::Info,
                channel: None,
                data: LogData::Message(String::new()),
                timestamp_ms: 0.0,
            });
        });
        write_entered.recv().unwrap();
        let mut teardown = pin!(destroy_file_log_sink(&state, &handle));
        assert!(
            teardown
                .as_mut()
                .poll(&mut Context::from_waker(noop_waker_ref()))
                .is_pending()
        );
        assert!(calls.lock().unwrap().is_empty());
        release.send(()).unwrap();
        writer.join().unwrap();
        let outcome = block_on(teardown);
        assert_eq!(outcome.reason, FileLogSinkDestroyReason::Destroyed);
        assert_eq!(
            *calls.lock().unwrap(),
            ["pending line\n", "flush", "destroy"]
        );
    }
}
