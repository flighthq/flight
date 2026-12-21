//! flight-compiler: rust-only — provider callbacks are plain functions in TypeScript.

use std::sync::Arc;

/// The exact release returned by one provider subscription.
pub type SensorUnsubscribe = Arc<dyn Fn() + Send + Sync>;
