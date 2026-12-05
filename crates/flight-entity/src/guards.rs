//! flight-compiler: target-native

use std::cell::{Cell, RefCell};

use crate::types::{
    Entity, EntityRuntime, EntityRuntimeWriteCallback, EntityRuntimeWriteGuard,
    EntityRuntimeWriteSlot,
};

/// Creates a guarded entity that warns when the runtime slot is written directly rather
/// than through a public helper such as attach_entity_binding. In TypeScript this uses
/// Proxy; in Rust there is no equivalent interception mechanism, so the entity is returned
/// as-is. The guard state management functions still work for API surface completeness.
pub fn create_guarded_entity<T: Entity>(entity: T) -> T {
    // In TS, this wraps the entity in a Proxy when guards are enabled.
    // Rust has no Proxy mechanism for intercepting field writes, so the
    // entity is returned unchanged.
    return entity;
}

/// Returns a guarded proxy over an existing EntityRuntime that warns when the binding slot
/// is written outside of attach_entity_binding / detach_entity_binding. In TypeScript this
/// uses Proxy; in Rust the runtime is returned as-is.
pub fn create_guarded_entity_runtime(runtime: EntityRuntime) -> EntityRuntime {
    // In TS, this wraps the runtime in a Proxy when guards are enabled.
    // Rust has no Proxy mechanism for intercepting field writes, so the
    // runtime is returned unchanged.
    return runtime;
}

/// Returns true if entity runtime guards have been enabled via enable_entity_runtime_guards.
pub fn are_entity_runtime_guards_enabled() -> bool {
    return GUARDS_ENABLED.with(|g| g.get());
}

/// Fires the installed write guard callback for the given slot, if guards are enabled
/// and a callback is installed. Called by entity infrastructure functions that detect
/// direct writes.
pub fn report_entity_runtime_write(slot: EntityRuntimeWriteSlot) {
    if !are_entity_runtime_guards_enabled() {
        return;
    }
    // Take the reporter out of the slot before calling it, so a reporter that reinstalls or
    // removes the guard does not run inside a borrow of the slot.
    let reporter = WRITE_GUARD.with(|g| g.borrow().clone());
    match reporter {
        Some(EntityRuntimeWriteReporter::Function(guard)) => guard(slot),
        Some(EntityRuntimeWriteReporter::Callback(callback)) => callback(slot),
        None => {}
    }
}

/// Turns the guarding mode on or off. This is the machinery seam, not the caller-facing
/// entry point -- use enable_entity_runtime_guards, which switches this on and installs
/// the reporter together.
pub fn set_entity_runtime_guard_mode(enabled: bool) {
    GUARDS_ENABLED.with(|g| g.set(enabled));
}

/// The diagnostics seam for a direct slot write, as a reporter that carries its own context. It
/// shares the slot `set_entity_runtime_write_guard` fills; None uninstalls whichever is installed,
/// dropping a callback's context.
// flight-lint: allow(conform-extra) native callers report through a closure that carries a context, which a TypeScript function value already does
pub fn set_entity_runtime_write_callback(callback: Option<EntityRuntimeWriteCallback>) {
    let previous =
        WRITE_GUARD.with(|g| g.replace(callback.map(EntityRuntimeWriteReporter::Callback)));
    drop(previous);
}

/// The diagnostics seam for a direct slot write. None uninstalls it.
pub fn set_entity_runtime_write_guard(guard: Option<EntityRuntimeWriteGuard>) {
    let previous = WRITE_GUARD.with(|g| g.replace(guard.map(EntityRuntimeWriteReporter::Function)));
    drop(previous);
}

// The one reporter a thread's guarded writes go to: a plain function or a context-carrying closure.
#[derive(Clone)]
enum EntityRuntimeWriteReporter {
    Callback(EntityRuntimeWriteCallback),
    Function(EntityRuntimeWriteGuard),
}

thread_local! {
    static GUARDS_ENABLED: Cell<bool> = const { Cell::new(false) };
    static WRITE_GUARD: RefCell<Option<EntityRuntimeWriteReporter>> = const { RefCell::new(None) };
}
