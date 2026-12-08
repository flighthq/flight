//! flight-compiler: target-native

//! Indexed, textured and vertex-colored 2D triangle batches drawn in one pass (TS
//! `@flighthq/trianglebatch`).

mod enable_triangle_batch_guards;
mod triangle_batch;
mod types;

pub mod contract;

pub use contract::*;
