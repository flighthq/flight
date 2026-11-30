//! flight-compiler: rust-only

use crate::{EasingFunction, EasingSegment};

/// Creates a caller-owned piecewise easing list with its first segment.
// flight-lint: allow(conform-extra) native callers can allocate storage for the piecewise easing slice
pub fn create_easing_segments(ease: EasingFunction, weight: Option<f32>) -> Vec<EasingSegment> {
    return vec![EasingSegment { ease, weight }];
}

/// Appends a segment to the end of a caller-owned piecewise easing list.
// flight-lint: allow(conform-extra) native callers can add segments to an owned list
pub fn append_easing_segment(
    segments: &mut Vec<EasingSegment>,
    ease: EasingFunction,
    weight: Option<f32>,
) {
    segments.push(EasingSegment { ease, weight });
}
