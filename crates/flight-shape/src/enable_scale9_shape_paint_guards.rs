//! flight-compiler: target-native

//! Opt-in unmapped-paint diagnostics for nine-slice mapping (TS `enableScale9ShapePaintGuards.ts`)
//! over caller-owned state.

use std::collections::HashMap;
use std::sync::Arc;

use flight_log::{LogData, LogDataOrProvider, LogLevel, LogStateRef, LogValue, log_once};

use crate::scale9_shape_commands::set_scale9_shape_paint_guard;
use crate::scale9_shape_paint::explain_scale9_shape_paint;
use crate::types::*;

/// Whether the unmapped-paint guard is installed (TS `areScale9ShapePaintGuardsEnabled`).
// flight-lint: allow(conform-params) D5: the caller-owned state replaces the source module flag
pub fn are_scale9_shape_paint_guards_enabled(state: &ShapeBoundsStateRef) -> bool {
    return state.read().unwrap().scale9_paint_guard.is_some();
}

/// Clears the unmapped-paint guard (TS `disableScale9ShapePaintGuards`).
// flight-lint: allow(conform-params) D5: the caller-owned state replaces the source module flag
pub fn disable_scale9_shape_paint_guards(state: &ShapeBoundsStateRef) {
    set_scale9_shape_paint_guard(state, None);
}

/// Installs the unmapped-paint guard with injected log state and time (TS
/// `enableScale9ShapePaintGuards`): each paint left unmapped or refused, and each geometry the split
/// cannot cut under mapped paint, warns once, naming its key.
// flight-lint: allow(conform-params) D5: caller-owned LogState and injected now_ms replace the hidden singleton and clock
pub fn enable_scale9_shape_paint_guards(
    state: &ShapeBoundsStateRef,
    log_state: &LogStateRef,
    now_ms: f64,
) {
    let log = log_state.clone();
    set_scale9_shape_paint_guard(
        state,
        Some(Arc::new(
            move |commands: &[ShapeCommandToken],
                  mapper: &ShapeScale9Mapper,
                  state: &ShapeBoundsStateRef| {
                let explanation = explain_scale9_shape_paint(commands, mapper, state);
                if explanation.missing_grid {
                    warn_on_unmapped_scale9_shape_paint(
                        &log,
                        now_ms,
                        "grid",
                        "the mapper names no grid; build it from one",
                    );
                }
                if explanation.missing_split {
                    warn_on_unmapped_scale9_shape_paint(
                        &log,
                        now_ms,
                        "split",
                        "no paint handler is registered; call registerScale9ShapePaintCommands",
                    );
                }
                for key in &explanation.unmapped_paint_keys {
                    warn_on_unmapped_scale9_shape_paint(
                        &log,
                        now_ms,
                        key,
                        "it has no registered nine-slice paint handler",
                    );
                }
                for key in &explanation.refused_paint_keys {
                    warn_on_refused_scale9_shape_paint(&log, now_ms, key);
                }
                for key in &explanation.unsplit_geometry_keys {
                    warn_on_unsplit_scale9_shape_geometry(&log, now_ms, key);
                }
            },
        )),
    );
}

// flight-lint: allow(f64) D1: the injected operation time is a millisecond timestamp
fn warn_on_refused_scale9_shape_paint(log_state: &LogStateRef, now_ms: f64, paint_key: &str) {
    let key = format!("shape:scale9-paint-refused:{paint_key}");
    let mut record = HashMap::new();
    record.insert(
        String::from("message"),
        LogValue::Str(format!(
            "Nine-slice paint is refused ('{paint_key}'): a radial gradient stroke stretched unevenly by the grid can only be drawn at line scale mode 'normal', so it is left out. Call explainScale9ShapePaint to inspect the stream."
        )),
    );
    record.insert(
        String::from("refusedPaint"),
        LogValue::Str(String::from(paint_key)),
    );
    log_once(
        log_state,
        now_ms,
        &key,
        LogLevel::Warn,
        LogDataOrProvider::Data(LogData::Record(record)),
        Some(String::from("shape")),
    );
}

// flight-lint: allow(f64) D1: the injected operation time is a millisecond timestamp
fn warn_on_unmapped_scale9_shape_paint(
    log_state: &LogStateRef,
    now_ms: f64,
    reason_key: &str,
    reason: &str,
) {
    let key = format!("shape:scale9-paint-unmapped:{reason_key}");
    let mut record = HashMap::new();
    record.insert(
        String::from("message"),
        LogValue::Str(format!(
            "Nine-slice paint is drawn unmapped ('{reason_key}'): {reason}. Call explainScale9ShapePaint to inspect the stream."
        )),
    );
    record.insert(
        String::from("unmappedPaint"),
        LogValue::Str(String::from(reason_key)),
    );
    log_once(
        log_state,
        now_ms,
        &key,
        LogLevel::Warn,
        LogDataOrProvider::Data(LogData::Record(record)),
        Some(String::from("shape")),
    );
}

// flight-lint: allow(f64) D1: the injected operation time is a millisecond timestamp
fn warn_on_unsplit_scale9_shape_geometry(log_state: &LogStateRef, now_ms: f64, geometry_key: &str) {
    let key = format!("shape:scale9-geometry-unsplit:{geometry_key}");
    let mut record = HashMap::new();
    record.insert(
        String::from("message"),
        LogValue::Str(format!(
            "Nine-slice paint is drawn unmapped over '{geometry_key}': the split cannot cut this geometry, so it is drawn whole under the authored paint. Call explainScale9ShapePaint to inspect the stream."
        )),
    );
    record.insert(
        String::from("unsplitGeometry"),
        LogValue::Str(String::from(geometry_key)),
    );
    log_once(
        log_state,
        now_ms,
        &key,
        LogLevel::Warn,
        LogDataOrProvider::Data(LogData::Record(record)),
        Some(String::from("shape")),
    );
}
