//! flight-compiler: target-native

mod console_log_sink;
mod file_log_sink;
mod log;
mod log_signals;
mod warn_missing_host_capability;

pub mod contract;

// Public lane: the pinned TS `index.ts` exports (every function), plus the types.
pub use contract::*;
