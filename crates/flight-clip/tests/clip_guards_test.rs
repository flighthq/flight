//! flight-compiler: target-native
//! flight-compiler: string-union PathWinding
//! flight-compiler: nullable-options

//! The TypeScript twin (`clipGuards.test.ts`) is hand-owned, like `clipGuards.ts`: it reads log
//! entries and compares rectangles by value, which the generated test lane does not lower.

use std::sync::{Arc, RwLock};

use super::*;
use flight_geometry::create_rectangle;
use flight_log::{
    create_log_state, create_memory_log_sink, get_memory_log_sink_entries, set_log_sink,
};

fn triangle() -> Vec<Vec<f64>> {
    return vec![vec![0.0, 0.0, 10.0, 0.0, 0.0, 10.0]];
}

mod create_clip_guards {
    use super::*;

    #[test]
    fn retains_the_log_state_and_clock_without_sampling_it() {
        let logs = Arc::new(RwLock::new(create_log_state()));
        let clock: Arc<dyn Fn() -> f64 + Send + Sync> =
            Arc::new(|| panic!("the clock is sampled only when a misuse is reported"));
        let guards = create_clip_guards(&logs, clock.clone());
        assert!(Arc::ptr_eq(&guards.log_state, &logs));
        assert!(Arc::ptr_eq(&guards.clock, &clock));
    }
}

mod create_guarded_clip_region_from_contours {
    use super::*;

    #[test]
    fn warns_once_per_invalid_reason_and_creates_the_same_region() {
        let logs = Arc::new(RwLock::new(create_log_state()));
        let sink = create_memory_log_sink(16);
        set_log_sink(&logs, Some(sink.sink.clone()));
        let guards = create_clip_guards(&logs, Arc::new(|| 10.0));
        let invalid = vec![vec![0.0, 0.0, 1.0]];
        let region =
            create_guarded_clip_region_from_contours(&guards, &invalid, PathWinding::NonZero);
        let _ = create_guarded_clip_region_from_contours(&guards, &invalid, PathWinding::NonZero);
        let _ =
            create_guarded_clip_region_from_contours(&guards, &triangle(), PathWinding::NonZero);
        let mut entries = Vec::new();
        get_memory_log_sink_entries(&mut entries, &sink);
        assert_eq!(entries.len(), 1);
        let plain = create_clip_region_from_contours(&invalid, PathWinding::NonZero);
        assert!(equals_clip_region(&region, &plain));
    }
}

mod initialize_clip_guards {
    use super::*;

    #[test]
    fn rebinds_the_log_state_and_clock() {
        let first = Arc::new(RwLock::new(create_log_state()));
        let second = Arc::new(RwLock::new(create_log_state()));
        let mut guards = create_clip_guards(&first, Arc::new(|| 1.0));
        initialize_clip_guards(&mut guards, &second, Arc::new(|| 2.0));
        assert!(Arc::ptr_eq(&guards.log_state, &second));
        assert_eq!((guards.clock)(), 2.0);
    }
}

mod release_guarded_clip_region {
    use super::*;

    #[test]
    fn empties_the_region_on_the_first_release_and_reports_it_released() {
        let logs = Arc::new(RwLock::new(create_log_state()));
        let sink = create_memory_log_sink(16);
        set_log_sink(&logs, Some(sink.sink.clone()));
        let guards = create_clip_guards(&logs, Arc::new(|| 10.0));
        let region = acquire_clip_region();
        set_clip_region_to_contours(&region, &triangle(), PathWinding::EvenOdd);
        let version = region.read().unwrap().version;
        release_guarded_clip_region(&guards, &region);
        {
            let released = region.read().unwrap();
            assert_eq!(released.rect, create_rectangle(0.0, 0.0, 0.0, 0.0));
            assert_eq!(released.contours, None);
            assert_eq!(released.winding, PathWinding::NonZero);
            assert_eq!(released.version, version.wrapping_add(1));
        }
        assert!(!clip_region_contains_point(&region, 1.0, 1.0));
        assert_eq!(
            explain_clip_region(&region).status,
            ClipRegionStatus::Released
        );
        let mut entries = Vec::new();
        get_memory_log_sink_entries(&mut entries, &sink);
        assert!(entries.is_empty());
        assert!(Arc::ptr_eq(&acquire_clip_region(), &region));
    }

    #[test]
    fn warns_and_refuses_a_duplicate_release_without_touching_the_region() {
        let logs = Arc::new(RwLock::new(create_log_state()));
        let sink = create_memory_log_sink(16);
        set_log_sink(&logs, Some(sink.sink.clone()));
        let guards = create_clip_guards(&logs, Arc::new(|| 10.0));
        let region = acquire_clip_region();
        release_guarded_clip_region(&guards, &region);
        let version = region.read().unwrap().version;
        release_guarded_clip_region(&guards, &region);
        release_guarded_clip_region(&guards, &region);
        assert_eq!(region.read().unwrap().version, version);
        let mut entries = Vec::new();
        get_memory_log_sink_entries(&mut entries, &sink);
        assert_eq!(entries.len(), 1);
        // Enqueued once: the second acquire allocates rather than handing out an alias.
        let first = acquire_clip_region();
        let second = acquire_clip_region();
        assert!(Arc::ptr_eq(&first, &region));
        assert!(!Arc::ptr_eq(&second, &region));
    }

    #[test]
    fn resets_the_region_when_it_is_acquired_again() {
        let logs = Arc::new(RwLock::new(create_log_state()));
        let guards = create_clip_guards(&logs, Arc::new(|| 10.0));
        let region = acquire_clip_region();
        set_clip_region_to_contours(&region, &triangle(), PathWinding::EvenOdd);
        release_guarded_clip_region(&guards, &region);
        let reacquired = acquire_clip_region();
        assert!(Arc::ptr_eq(&reacquired, &region));
        let reacquired = reacquired.read().unwrap();
        assert_eq!(reacquired.rect, create_rectangle(0.0, 0.0, 0.0, 0.0));
        assert_eq!(reacquired.contours, None);
        assert_eq!(reacquired.version, 0);
        drop(reacquired);
        assert_eq!(
            explain_clip_region(&region).status,
            ClipRegionStatus::Active
        );
    }
}

mod set_guarded_clip_region_to_contours {
    use super::*;

    #[test]
    fn warns_on_invalid_contours_and_sets_the_region() {
        let logs = Arc::new(RwLock::new(create_log_state()));
        let sink = create_memory_log_sink(16);
        set_log_sink(&logs, Some(sink.sink.clone()));
        let guards = create_clip_guards(&logs, Arc::new(|| 10.0));
        let region = create_clip_region_from_rectangle(&create_rectangle(0.0, 0.0, 1.0, 1.0));
        set_guarded_clip_region_to_contours(&guards, &region, &triangle(), PathWinding::EvenOdd);
        set_guarded_clip_region_to_contours(
            &guards,
            &region,
            &[vec![0.0, 0.0, 1.0, 1.0]],
            PathWinding::NonZero,
        );
        let mut entries = Vec::new();
        get_memory_log_sink_entries(&mut entries, &sink);
        assert_eq!(entries.len(), 1);
        assert_eq!(region.read().unwrap().version, 2);
    }
}
