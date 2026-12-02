//! flight-compiler: rust-only

use flight_entity::EntityRuntimeSlot;

use crate::Signal;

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
