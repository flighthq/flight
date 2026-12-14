//! flight-compiler: target-native
//!
//! Safe emission snapshots slots under the data lock and lets exactly one concurrent emitter claim
//! a once listener. JavaScript has no lock or ownership to respect, so `safe.ts` is hand-maintained
//! with the same observable behavior.

use flight_entity::Ref;

use crate::emitter::signal_data_cancelled;
use crate::slot::{compact_signal_data, detach_empty_signal_data};
use crate::types::{Signal, SignalData, SignalSlot, SlotId};

// Claims a once registration for this emission: the registration is taken out under the data lock,
// so of several emitters holding it in their snapshots (concurrent or nested, safe or native),
// exactly one wins and invokes it. The removed handle is dropped after the lock is released; the
// winner's snapshot keeps its own handle until the emission ends, so release never overlaps the
// call.
fn claim_once_slot<T>(data: &Ref<Option<SignalData<T>>>, id: SlotId) -> bool {
    let mut state = data.write().unwrap();
    let Some(signal_data) = state.as_mut() else {
        return false;
    };
    for index in 0..signal_data.slots.len() {
        if signal_data.slots[index].is_some()
            && signal_data.ids[index].value == id.value
            && !signal_data.repeat[index]
        {
            let removed = signal_data.slots[index].take();
            drop(state);
            drop(removed);
            return true;
        }
    }
    return false;
}

/// Emits to the priority-ordered set captured at emission start (TS `emitSignalSafe`).
///
/// Connections added while the snapshot runs wait for a later emission; a connection removed
/// after the snapshot was captured still receives this emission. Nested safe emissions take
/// their own snapshot. A once registration is claimed under the data lock before it is invoked, so
/// of several emissions holding it (nested or concurrent, safe or native) exactly one calls it.
pub fn emit_signal_safe<T>(signal: &Signal<T>, args: &T) {
    let Some(snapshot) = take_safe_signal_snapshot(&signal.data) else {
        return;
    };
    let (slots, ids, repeat, paused) = snapshot;

    for index in 0..slots.len() {
        if let Some(slot) = &slots[index] {
            if !paused[index] {
                if !repeat[index] && !claim_once_slot(&signal.data, ids[index]) {
                    continue;
                }
                slot(args);
                if signal_data_cancelled(&signal.data) {
                    break;
                }
            }
        }
    }

    if end_safe_signal_dispatch(&signal.data) && compact_signal_data(&signal.data) {
        let detached = detach_empty_signal_data(&signal.data, Some(&signal.emit));
        drop(detached);
    }
}

fn end_safe_signal_dispatch<T>(data: &Ref<Option<SignalData<T>>>) -> bool {
    let mut state = data.write().unwrap();
    let Some(signal_data) = state.as_mut() else {
        return false;
    };
    signal_data.depth -= 1;
    return signal_data.depth == 0;
}

fn take_safe_signal_snapshot<T>(
    data: &Ref<Option<SignalData<T>>>,
) -> Option<(
    Vec<Option<SignalSlot<T>>>,
    Vec<SlotId>,
    Vec<bool>,
    Vec<bool>,
)> {
    let mut state = data.write().unwrap();
    let Some(signal_data) = state.as_mut() else {
        return None;
    };
    let slots = signal_data.slots.clone();
    let ids = signal_data.ids.clone();
    let repeat = signal_data.repeat.clone();
    let paused = signal_data.paused.clone();
    signal_data.cancelled = false;
    signal_data.depth += 1;
    return Some((slots, ids, repeat, paused));
}
