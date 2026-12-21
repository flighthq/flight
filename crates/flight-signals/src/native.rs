//! flight-compiler: rust-only

use std::any::Any;

use flight_entity::EntityRuntimeSlot;

use crate::{Signal, emit_signal, emit_signal_safe};

/// A borrow-scoped, type-erased signal payload.
///
/// Native adapters may pass this token through an erased callback and relay it to another signal
/// during that callback. The token does not own or copy the payload and must not outlive the
/// payload borrow that created it.
pub struct SignalPayloadRef<'a> {
    value: &'a dyn Any,
}

/// Borrows a typed signal payload as a type-erased token without allocating or copying it.
// flight-lint: allow(conform-extra) native adapters relay one type-erased payload token; TS slots already receive untyped values
pub fn erase_signal_payload<T: 'static>(payload: &T) -> SignalPayloadRef<'_> {
    return SignalPayloadRef { value: payload };
}

/// Emits a borrow-scoped payload token when its concrete type matches the signal payload.
///
/// Returns `false` without invoking the signal emitter when the token was created from a different
/// payload type. This check lets native adapters share one erased callback carrier while retaining
/// the type safety of every `Signal<T>` instantiation.
// flight-lint: allow(conform-extra) native relay of a type-erased payload token; TS emitSignal already takes any payload
pub fn emit_erased_signal<T: 'static>(signal: &Signal<T>, payload: &SignalPayloadRef<'_>) -> bool {
    let Some(payload) = payload.value.downcast_ref::<T>() else {
        return false;
    };
    emit_signal(signal, payload);
    return true;
}

/// Safely emits a borrow-scoped payload token when its concrete type matches the signal payload.
///
/// This is the type-erased counterpart of [`emit_signal_safe`]: it preserves the snapshot dispatch
/// semantics while keeping the native relay token checked against `T` before any slot is invoked.
// flight-lint: allow(conform-extra) native relay of a type-erased payload token; TS emitSignalSafe already takes any payload
pub fn emit_erased_signal_safe<T: 'static>(
    signal: &Signal<T>,
    payload: &SignalPayloadRef<'_>,
) -> bool {
    let Some(payload) = payload.value.downcast_ref::<T>() else {
        return false;
    };
    emit_signal_safe(signal, payload);
    return true;
}

/// Retains a native alias of a signal for an owner-backed handle.
///
/// Unlike [`Signal::clone`], the alias shares the owner's emission cell as well as its slot data.
/// This is the ownership operation for native adapters that must keep observing emitter installs
/// and teardown performed through the owning entity. The alias still receives a fresh entity
/// runtime, as every newly constructed entity value must.
// flight-lint: allow(conform-extra) D5: native owner-backed handles share one emission cell; a TS signal is shared by reference
pub fn retain_signal<T>(signal: &Signal<T>) -> Signal<T> {
    return Signal {
        emit: signal.emit.clone(),
        data: signal.data.clone(),
        runtime: EntityRuntimeSlot::default(),
    };
}
