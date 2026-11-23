//! flight-compiler: rust-only

//! flight-compiler: rust-only
//!
//! Rust keeps its string conversion and ergonomic method helpers. They are not part of Clip's
//! established TypeScript contract or root export lanes.

use super::types::{ClipRegionContoursReason, ClipRegionStatus};

pub use super::clip_region_strings::*;
pub use super::sugar::*;

/// Projects an exact serialized label to its contour validation reason.
// flight-lint: allow(conform-extra) exposes the TypeScript reason vocabulary as native values
pub fn clip_region_contours_reason(label: &str) -> Option<ClipRegionContoursReason> {
    return parse_clip_region_contours_reason(label);
}

/// Projects an exact serialized label to its region lifecycle status.
// flight-lint: allow(conform-extra) exposes the TypeScript status vocabulary as native values
pub fn clip_region_status(label: &str) -> Option<ClipRegionStatus> {
    return parse_clip_region_status(label);
}
