//! flight-compiler: rust-only — TypeScript exposes the corresponding constants directly.

use super::stroke_path_geometry::*;

/// Returns the stroke tessellation issue code for an invalid path.
// flight-lint: allow(conform-extra) exposes the corresponding TypeScript constant as a native value
pub fn stroke_path_tessellation_issue_invalid_path() -> u8 {
    return STROKE_PATH_TESSELLATION_ISSUE_INVALID_PATH;
}

/// Returns the stroke tessellation issue code for an invalid stroke style.
// flight-lint: allow(conform-extra) exposes the corresponding TypeScript constant as a native value
pub fn stroke_path_tessellation_issue_invalid_style() -> u8 {
    return STROKE_PATH_TESSELLATION_ISSUE_INVALID_STYLE;
}

/// Returns the stroke tessellation issue code for successful stroke tessellation.
// flight-lint: allow(conform-extra) exposes the corresponding TypeScript constant as a native value
pub fn stroke_path_tessellation_issue_none() -> u8 {
    return STROKE_PATH_TESSELLATION_ISSUE_NONE;
}

/// Returns the stroke tessellation issue code for a reversing join.
// flight-lint: allow(conform-extra) exposes the corresponding TypeScript constant as a native value
pub fn stroke_path_tessellation_issue_reversing_join() -> u8 {
    return STROKE_PATH_TESSELLATION_ISSUE_REVERSING_JOIN;
}

/// Returns the stroke tessellation issue code for a self-intersecting centerline.
// flight-lint: allow(conform-extra) exposes the corresponding TypeScript constant as a native value
pub fn stroke_path_tessellation_issue_self_intersecting_centerline() -> u8 {
    return STROKE_PATH_TESSELLATION_ISSUE_SELF_INTERSECTING_CENTERLINE;
}

/// Returns the stroke tessellation issue code for a self-intersecting outline.
// flight-lint: allow(conform-extra) exposes the corresponding TypeScript constant as a native value
pub fn stroke_path_tessellation_issue_self_intersecting_outline() -> u8 {
    return STROKE_PATH_TESSELLATION_ISSUE_SELF_INTERSECTING_OUTLINE;
}
