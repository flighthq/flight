//! Resource reference lifecycle shared by audio and image (D8: `resource` crate).

mod resource_resolution_state;
mod resource_resolution_state_value;

pub mod contract;

// Public lane: the state vocabulary and its native projection.
pub use contract::*;
