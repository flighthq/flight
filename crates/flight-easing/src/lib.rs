//! flight-compiler: target-native

//! Easing functions and caller-owned sample buffers.
//!
//! D24 replaces the allocating sample producer with `write_easing_samples(out, ease)`.
//! The allocating name is absent from both public lanes:
//! ```compile_fail
//! use flight_easing::create_easing_samples;
//! ```
//! ```compile_fail
//! use flight_easing::contract::create_easing_samples;
//! ```

mod ease_back;
mod ease_bounce;
mod ease_circular;
mod ease_combinators;
mod ease_cubic;
mod ease_cubic_bezier;
mod ease_damped_sine;
mod ease_elastic;
mod ease_exponential;
mod ease_linear;
mod ease_piecewise;
mod ease_power;
mod ease_quadratic;
mod ease_quartic;
mod ease_quintic;
mod ease_sine;
mod ease_smoothstep;
mod ease_steps;
mod easing_segments;
mod easing_types;
mod enable_easing_guards;
mod get_easing_derivative;
mod write_easing_samples;

pub mod contract;

// Public lane: the names exported by the pinned TS `index.ts`, plus the Rust types and their
// constructors that the public signatures require. Contract-only seams (initialize_*, the guard
// setter, the D9e string conversions, the derivative epsilon constant) stay in `contract`.
pub use contract::EasingFunction;
pub use contract::EasingSegment;
pub use contract::ScalarRemap;
pub use contract::StepPosition;
pub use contract::append_easing_segment;
pub use contract::create_easing_segments;
pub use contract::disable_easing_guards;
pub use contract::ease_clamp;
pub use contract::ease_clamp_output;
pub use contract::ease_cubic_bezier;
pub use contract::ease_in_back;
pub use contract::ease_in_bounce;
pub use contract::ease_in_circular;
pub use contract::ease_in_cubic;
pub use contract::ease_in_damped_sine;
pub use contract::ease_in_elastic;
pub use contract::ease_in_exponential;
pub use contract::ease_in_out_back;
pub use contract::ease_in_out_bounce;
pub use contract::ease_in_out_circular;
pub use contract::ease_in_out_cubic;
pub use contract::ease_in_out_damped_sine;
pub use contract::ease_in_out_elastic;
pub use contract::ease_in_out_exponential;
pub use contract::ease_in_out_power;
pub use contract::ease_in_out_quadratic;
pub use contract::ease_in_out_quartic;
pub use contract::ease_in_out_quintic;
pub use contract::ease_in_out_sine;
pub use contract::ease_in_power;
pub use contract::ease_in_quadratic;
pub use contract::ease_in_quartic;
pub use contract::ease_in_quintic;
pub use contract::ease_in_sine;
pub use contract::ease_invert;
pub use contract::ease_linear;
pub use contract::ease_mirror;
pub use contract::ease_out_back;
pub use contract::ease_out_bounce;
pub use contract::ease_out_circular;
pub use contract::ease_out_cubic;
pub use contract::ease_out_damped_sine;
pub use contract::ease_out_elastic;
pub use contract::ease_out_exponential;
pub use contract::ease_out_power;
pub use contract::ease_out_quadratic;
pub use contract::ease_out_quartic;
pub use contract::ease_out_quintic;
pub use contract::ease_out_sine;
pub use contract::ease_piecewise;
pub use contract::ease_reverse;
pub use contract::ease_scale_output;
pub use contract::ease_smootherstep;
pub use contract::ease_smoothstep;
pub use contract::ease_smoothstep_range;
pub use contract::ease_steps;
pub use contract::enable_easing_guards;
pub use contract::get_easing_derivative;
pub use contract::write_easing_samples;
