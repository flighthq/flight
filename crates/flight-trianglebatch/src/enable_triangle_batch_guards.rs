//! flight-compiler: target-native

//! Opt-in diagnostics for batches whose index data draws less than it holds (TS
//! `enableTriangleBatchGuards.ts`).

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use flight_entity::get_entity_id;
use flight_log::{LogLevel, LogStateRef, log_once};

use crate::triangle_batch::set_triangle_batch_guard;
use crate::types::*;

/// Whether `enable_triangle_batch_guards` is installed (TS `areTriangleBatchGuardsEnabled`).
pub fn are_triangle_batch_guards_enabled() -> bool {
    return ENABLED.load(Ordering::Relaxed);
}

/// Uninstalls the guards (TS `disableTriangleBatchGuards`).
pub fn disable_triangle_batch_guards() {
    set_triangle_batch_guard(None);
    ENABLED.store(false, Ordering::Relaxed);
}

/// Installs the opt-in guards (TS `enableTriangleBatchGuards`): bounds computation reports indices
/// naming no live vertex, or a partial trailing triangle, once per batch and status, to
/// `log_state`, stamped with `now_ms`.
// flight-lint: allow(f64) D0: the caller's clock reading is a millisecond timestamp
pub fn enable_triangle_batch_guards(log_state: &LogStateRef, now_ms: f64) {
    let log_state = log_state.clone();
    set_triangle_batch_guard(Some(Arc::new(move |source, explanation| {
        warn_on_triangle_batch(&log_state, now_ms, source, explanation);
    })));
    ENABLED.store(true, Ordering::Relaxed);
}

// flight-lint: allow(f64) D0: operation time is a millisecond timestamp
fn warn_on_triangle_batch(
    log_state: &LogStateRef,
    now_ms: f64,
    source: &TriangleBatch,
    explanation: &TriangleBatchExplanation,
) {
    let uid = get_entity_id(source);
    let (status, message) = match explanation.status {
        TriangleBatchStatus::OutOfRangeIndices => (
            "out-of-range-indices",
            format!(
                "TriangleBatch {uid} has {} indices naming no vertex below vertexCount; the triangles using them are not drawn.",
                explanation.out_of_range_index_count
            ),
        ),
        _ => (
            "partial-triangle",
            format!(
                "TriangleBatch {uid} has {} indices past its last whole triangle; they draw nothing.",
                explanation.partial_triangle_index_count
            ),
        ),
    };
    log_once(
        log_state,
        now_ms,
        &format!("trianglebatch:{status}:{uid}"),
        LogLevel::Warn,
        message.into(),
        Some("trianglebatch".to_string()),
    );
}

// flight-lint: allow(hidden-state) mirrors the TS module flag reporting whether the opt-in guard is installed
static ENABLED: AtomicBool = AtomicBool::new(false);
