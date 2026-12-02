//! flight-compiler: rust-only

use flight_entity::EntityRuntimeSlot;

use crate::Signal;
use crate::slot::count_live_slots;

/// Returns the number of live slot registrations on a native signal handle.
///
/// A once slot is no longer counted while its callback is running, and a slot disconnected during
/// dispatch is not counted even though its tombstone remains until the outermost emission ends.
pub fn get_signal_slot_count<T>(signal: &Signal<T>) -> usize {
    let state = signal.data.read().unwrap();
    return state.as_ref().map_or(0, count_live_slots);
}

/// Retains a native alias of a signal for an owner-backed handle.
///
/// Unlike [`Signal::clone`], the alias shares the owner's emission cell as well as its slot data.
/// This is the ownership operation for native adapters that must keep observing emitter installs
/// and teardown performed through the owning entity. The alias still receives a fresh entity
/// runtime, as every newly constructed entity value must.
pub fn retain_signal<T>(signal: &Signal<T>) -> Signal<T> {
    return Signal {
        emit: signal.emit.clone(),
        data: signal.data.clone(),
        runtime: EntityRuntimeSlot::default(),
    };
}
