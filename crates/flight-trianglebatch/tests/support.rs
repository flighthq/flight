use std::sync::{Mutex, MutexGuard, PoisonError};

/// Serializes the tests that install the process-wide guard slot, so parallel tests cannot see each
/// other's guard.
pub fn lock_guard_slot() -> MutexGuard<'static, ()> {
    return GUARD_SLOT.lock().unwrap_or_else(PoisonError::into_inner);
}

static GUARD_SLOT: Mutex<()> = Mutex::new(());
