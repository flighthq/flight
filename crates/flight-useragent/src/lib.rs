//! flight-compiler: target-native

mod device_form_factor;
mod device_form_factor_native;
mod js_pattern;
mod user_agent;
mod user_agent_native;
mod user_agent_parse;
mod user_agent_truthy;

pub mod contract;

// Public lane: TS `index.ts` exports plus native form-factor getters.
pub use contract::*;
