//! flight-compiler: target-native

//! flight-compiler: target-native
//! flight-compiler: string-union ClipRegionStatus=exact
//! flight-compiler: string-union-value ClipRegionStatus Active "active"
//! flight-compiler: string-union-value ClipRegionStatus Released "released"
//! flight-compiler: string-union ClipRegionContoursReason=exact
//! flight-compiler: string-union-value ClipRegionContoursReason OddCoordinateCount "odd-coordinate-count"
//! flight-compiler: string-union-value ClipRegionContoursReason TooFewPoints "too-few-points"
//!
//! Public TypeScript Clip types are owned by `@flighthq/clip/contract`; `@flighthq/types` keeps
//! compatibility re-exports.

use std::sync::Arc;

use flight_entity::EntityRuntimeSlot;
use flight_geometry::{Rectangle, create_rectangle};
pub use flight_path::PathWinding;

pub(crate) type LogState = flight_log::LogStateRef;

// flight-lint: allow(f64) clip contours preserve the source Path.data coordinates and flattened path precision
#[derive(Debug)]
#[repr(C)]
pub struct ClipRegion {
    runtime: EntityRuntimeSlot,
    pub rect: Rectangle,
    pub contours: Option<Vec<Vec<f64>>>,
    pub winding: PathWinding,
    pub version: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u32)]
pub enum ClipRegionStatus {
    Active,
    Released,
}

#[derive(Clone, Debug, PartialEq, Eq)]
#[repr(C)]
pub struct ClipRegionExplanation {
    pub conservative: bool,
    pub status: ClipRegionStatus,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u32)]
pub enum ClipRegionContoursReason {
    OddCoordinateCount,
    TooFewPoints,
}

#[derive(Clone, Debug, PartialEq, Eq)]
#[repr(C)]
pub struct ClipRegionContoursExplanation {
    pub contour_index: usize,
    pub coordinate_count: usize,
    pub reason: ClipRegionContoursReason,
}

/// The opt-in clip diagnostics: where the guarded entry points report and the clock they sample
/// when they do. Core clip operations never read it; only the guarded entry points take it.
// flight-lint: allow(f64) the injected clock returns a millisecond operation timestamp
pub struct ClipGuards {
    runtime: EntityRuntimeSlot,
    pub log_state: flight_log::LogStateRef,
    pub clock: Arc<dyn Fn() -> f64 + Send + Sync>,
}

impl Default for ClipRegion {
    fn default() -> Self {
        return ClipRegion {
            runtime: EntityRuntimeSlot::default(),
            rect: create_rectangle(0.0, 0.0, 0.0, 0.0),
            contours: None,
            winding: PathWinding::NonZero,
            version: 0,
        };
    }
}

flight_entity::impl_entity!(ClipRegion);

impl Default for ClipGuards {
    fn default() -> Self {
        return ClipGuards {
            runtime: EntityRuntimeSlot::default(),
            log_state: Arc::new(std::sync::RwLock::new(flight_log::create_log_state())),
            clock: Arc::new(|| 0.0),
        };
    }
}

flight_entity::impl_entity!(ClipGuards);
