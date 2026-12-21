//! flight-compiler: rust-only — TypeScript exposes the corresponding constants directly.

use super::path_morph_geometry::*;

/// Returns the issue code for a contour closedness mismatch.
// flight-lint: allow(conform-extra) exposes the corresponding TypeScript constant as a native value
pub fn path_morph_issue_contour_closedness_mismatch() -> u8 {
    return PATH_MORPH_ISSUE_CONTOUR_CLOSEDNESS_MISMATCH;
}

/// Returns the issue code for a contour count mismatch.
// flight-lint: allow(conform-extra) exposes the corresponding TypeScript constant as a native value
pub fn path_morph_issue_contour_count_mismatch() -> u8 {
    return PATH_MORPH_ISSUE_CONTOUR_COUNT_MISMATCH;
}

/// Returns the issue code for a contour orientation mismatch.
// flight-lint: allow(conform-extra) exposes the corresponding TypeScript constant as a native value
pub fn path_morph_issue_contour_orientation_mismatch() -> u8 {
    return PATH_MORPH_ISSUE_CONTOUR_ORIENTATION_MISMATCH;
}

/// Returns the issue code for a successful path morph.
// flight-lint: allow(conform-extra) exposes the corresponding TypeScript constant as a native value
pub fn path_morph_issue_none() -> u8 {
    return PATH_MORPH_ISSUE_NONE;
}

/// Returns the issue code for a winding mismatch.
// flight-lint: allow(conform-extra) exposes the corresponding TypeScript constant as a native value
pub fn path_morph_issue_winding_mismatch() -> u8 {
    return PATH_MORPH_ISSUE_WINDING_MISMATCH;
}
