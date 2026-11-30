//! flight-compiler: rust-only

use std::sync::Arc;

use flight_easing::{append_easing_segment, create_easing_segments, ease_in_cubic, ease_linear};

mod append_easing_segment {
    use super::*;

    #[test]
    fn appends_the_curve_and_weight_after_the_existing_segment() {
        let mut segments = create_easing_segments(Arc::new(ease_linear), None);
        append_easing_segment(&mut segments, Arc::new(ease_in_cubic), Some(3.0));

        assert_eq!(segments.len(), 2);
        assert_eq!(segments[0].weight, None);
        assert_eq!((segments[0].ease)(0.5), 0.5);
        assert_eq!(segments[1].weight, Some(3.0));
        assert_eq!((segments[1].ease)(0.5), 0.125);
    }
}

mod create_easing_segments {
    use super::*;

    #[test]
    fn creates_one_segment_with_the_supplied_curve_and_weight() {
        let segments = create_easing_segments(Arc::new(ease_in_cubic), Some(2.0));

        assert_eq!(segments.len(), 1);
        assert_eq!(segments[0].weight, Some(2.0));
        assert_eq!((segments[0].ease)(0.5), 0.125);
    }
}
