//! flight-compiler: target-native

//! flight-compiler: target-native
//!
//! The console write is a host API: natively stdout/stderr, in TS `console[method]`. Everything the
//! sink formats stays in the generated log module; only the write itself is target-native.

use std::io::{self, Write};
use std::sync::Arc;

use crate::log::{
    LogEntry, LogFormatter, LogLevel, LogSink, LogStateRef, TextLogFormatterOptions,
    create_text_log_formatter, format_console_capture_envelope, format_log_data_text,
    get_log_console_level,
};

#[cfg(test)]
mod console_tests {
    use super::*;
    use std::collections::HashMap;
    use std::sync::Mutex;

    use crate::log::{LogData, LogValue, create_log_state, set_log_console_level, set_log_sink};

    fn entry(level: LogLevel, channel: Option<&str>, data: &str) -> LogEntry {
        return LogEntry {
            level,
            channel: channel.map(|channel| channel.to_string()),
            data: LogData::Message(data.to_string()),
            timestamp_ms: 0.0,
        };
    }

    // The test hook (Principal 2d987bb9): the sink's console write is captured here instead of on
    // the real stdout and stderr, as the console method it routes to.
    fn written(entry: &LogEntry, formatter: &LogFormatter) -> Vec<(ConsoleMethod, String)> {
        let lines = Mutex::new(Vec::new());
        write_console_log_entry(entry, formatter, &|level, text| {
            lines
                .lock()
                .unwrap()
                .push((console_method(level), text.to_string()));
        });
        return lines.into_inner().unwrap();
    }

    // log.test.ts: "writes the formatted entry to the console method matching its level".
    #[test]
    fn writes_the_formatted_entry_to_the_console_method_matching_its_level() {
        let formatter: LogFormatter = Arc::new(|_entry: &LogEntry| "formatted warning".to_string());
        assert_eq!(
            written(
                &entry(LogLevel::Warn, Some("render"), "ignored"),
                &formatter
            ),
            vec![(ConsoleMethod::Warn, "formatted warning".to_string())]
        );
    }

    // log.test.ts: "uses a level-prefixed text formatter by default".
    #[test]
    fn uses_a_level_prefixed_text_formatter_by_default() {
        let state: LogStateRef = Arc::new(std::sync::RwLock::new(create_log_state()));
        let formatter = default_console_log_formatter(&state);
        assert_eq!(
            written(&entry(LogLevel::Error, None, "failed"), &formatter),
            vec![(ConsoleMethod::Error, "error [flight] failed".to_string())]
        );
    }

    // The source `_consoleMethods` table: None and Verbose use `log`.
    #[test]
    fn routes_every_level_to_its_source_console_method() {
        assert_eq!(console_method(LogLevel::None), ConsoleMethod::Log);
        assert_eq!(console_method(LogLevel::Error), ConsoleMethod::Error);
        assert_eq!(console_method(LogLevel::Warn), ConsoleMethod::Warn);
        assert_eq!(console_method(LogLevel::Info), ConsoleMethod::Info);
        assert_eq!(console_method(LogLevel::Debug), ConsoleMethod::Debug);
        assert_eq!(console_method(LogLevel::Verbose), ConsoleMethod::Log);
    }

    #[test]
    fn captures_structured_data_at_every_threshold_and_reads_the_live_state() {
        let state: LogStateRef = Arc::new(std::sync::RwLock::new(create_log_state()));
        let entry = LogEntry {
            level: LogLevel::Verbose,
            channel: Some("render".to_string()),
            data: LogData::Record(HashMap::from([(
                "frame".to_string(),
                LogValue::Number(7.0),
            )])),
            timestamp_ms: 8.0,
        };
        let lines = Mutex::new(Vec::new());
        let write = |level, text: &str| lines.lock().unwrap().push((level, text.to_string()));
        let formatter: LogFormatter = Arc::new(format_console_capture_envelope);
        let json =
            r#"{"__flight":true,"t":8,"level":"verbose","channel":"render","data":{"frame":7}}"#;

        set_log_console_level(&state, LogLevel::None);
        write_console_capture_entry(Some(&state), &entry, &formatter, &write);
        assert_eq!(
            *lines.lock().unwrap(),
            [(LogLevel::Debug, json.to_string())]
        );

        set_log_console_level(&state, LogLevel::Verbose);
        write_console_capture_entry(Some(&state), &entry, &formatter, &write);
        assert_eq!(
            *lines.lock().unwrap(),
            [
                (LogLevel::Debug, json.to_string()),
                (LogLevel::Debug, json.to_string()),
                (LogLevel::Verbose, "[render] {\"frame\":7}".to_string()),
            ]
        );
    }

    #[test]
    fn wraps_message_text_in_the_default_envelope() {
        let entry = entry(LogLevel::Error, None, "a \"quoted\" message");
        assert_eq!(
            format_console_capture_envelope(&entry),
            r#"{"__flight":true,"t":0,"level":"error","channel":null,"data":{"msg":"a \"quoted\" message"}}"#
        );
    }

    #[test]
    fn installing_the_capture_sink_does_not_retain_the_log_state() {
        let state: LogStateRef = Arc::new(std::sync::RwLock::new(create_log_state()));
        let weak = Arc::downgrade(&state);
        let sink = create_console_capture_sink(&state, None);
        set_log_sink(&state, Some(sink));
        drop(state);
        assert!(weak.upgrade().is_none());
    }
}

/// Formatter options for both console sinks.
#[derive(Clone, Default)]
pub struct ConsoleLogSinkOptions {
    pub formatter: Option<LogFormatter>,
}

// The console method an entry is written with (TS `_consoleMethods`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum ConsoleMethod {
    Debug,
    Error,
    Info,
    Log,
    Warn,
}

/// Emits a tagged JSON line for capture and a readable line at the current console threshold.
pub fn create_console_capture_sink(
    state: &LogStateRef,
    options: Option<&ConsoleLogSinkOptions>,
) -> LogSink {
    let format = options
        .and_then(|options| options.formatter.clone())
        .unwrap_or_else(|| Arc::new(format_console_capture_envelope));
    let state = Arc::downgrade(state);
    return Arc::new(move |entry: &LogEntry| {
        write_console_capture_entry(state.upgrade().as_ref(), entry, &format, &write_console);
    });
}

/// Creates a sink that writes each entry, formatted, to the console method matching its level (TS
/// `createConsoleLogSink`): Error to `error`, Warn to `warn`, Info to `info`, Debug to `debug`, and
/// None and Verbose to `log`. The default formatter is the level-prefixed text formatter. The console
/// is a language-runtime built-in (Principal 2d987bb9), written through `write_console`. There is no
/// console-level threshold here; that belongs to the capture sink.
// flight-lint: allow(conform-params) D5: caller-owned LogState for the default text formatter replaces the hidden singleton
pub fn create_console_log_sink(
    state: &LogStateRef,
    options: Option<&ConsoleLogSinkOptions>,
) -> LogSink {
    let formatter = options
        .and_then(|options| options.formatter.clone())
        .unwrap_or_else(|| default_console_log_formatter(state));
    return Arc::new(move |entry: &LogEntry| {
        write_console_log_entry(entry, &formatter, &write_console);
    });
}

// The source `_consoleMethods` table: the console method an entry of `level` is written with.
fn console_method(level: LogLevel) -> ConsoleMethod {
    return match level {
        LogLevel::None => ConsoleMethod::Log,
        LogLevel::Error => ConsoleMethod::Error,
        LogLevel::Warn => ConsoleMethod::Warn,
        LogLevel::Info => ConsoleMethod::Info,
        LogLevel::Debug => ConsoleMethod::Debug,
        LogLevel::Verbose => ConsoleMethod::Log,
    };
}

// The console sink's default formatter (TS `createTextLogFormatter({ levelPrefix: true })`).
fn default_console_log_formatter(state: &LogStateRef) -> LogFormatter {
    return create_text_log_formatter(
        state,
        Some(&TextLogFormatterOptions {
            indent_groups: None,
            level_prefix: Some(true),
            timestamp: None,
        }),
    );
}

// The console vocabulary operation `write_console(level, text)` (ir-vocabulary; Principal 2d987bb9):
// the console is a language-runtime built-in, and this is the SDK's single sanctioned print site.
// Natively the `log`, `info` and `debug` methods write stdout and `warn` and `error` write stderr; TS
// lowers it to `console[method](text)`. An I/O error on the stream is ignored, as any native console
// write's would be.
fn write_console(level: LogLevel, text: &str) {
    let _ = match console_method(level) {
        ConsoleMethod::Error | ConsoleMethod::Warn => writeln!(io::stderr().lock(), "{}", text),
        ConsoleMethod::Debug | ConsoleMethod::Info | ConsoleMethod::Log => {
            writeln!(io::stdout().lock(), "{}", text)
        }
    };
}

fn write_console_capture_entry(
    state: Option<&LogStateRef>,
    entry: &LogEntry,
    format: &LogFormatter,
    write: &dyn Fn(LogLevel, &str),
) {
    write(LogLevel::Debug, &format(entry));
    if entry.level != LogLevel::None
        && state.is_some_and(|state| get_log_console_level(state) >= entry.level)
    {
        let channel = entry.channel.as_deref().unwrap_or("flight");
        write(
            entry.level,
            &format!("[{channel}] {}", format_log_data_text(&entry.data)),
        );
    }
}

// The source `_writeConsoleLogEntry`: formats the entry, then writes it at its level. `write` is
// `write_console`, or the test hook. No lock is held while the formatter or the write runs.
fn write_console_log_entry(
    entry: &LogEntry,
    formatter: &LogFormatter,
    write: &dyn Fn(LogLevel, &str),
) {
    let line = formatter(entry);
    write(entry.level, &line);
}
