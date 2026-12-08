use std::sync::{Arc, RwLock};

use flight_geometry::create_rectangle;
use flight_log::{
    add_log_sink, create_log_state, create_memory_log_sink, get_memory_log_sink_entries,
};
use flight_trianglebatch::contract::*;

use crate::support::lock_guard_slot;

mod are_triangle_batch_guards_enabled {
    use super::*;

    #[test]
    fn tracks_enable_and_disable() {
        let _slot = lock_guard_slot();
        enable_triangle_batch_guards(&Arc::new(RwLock::new(create_log_state())), 0.0);
        assert!(are_triangle_batch_guards_enabled());
        disable_triangle_batch_guards();
        assert!(!are_triangle_batch_guards_enabled());
    }
}

mod disable_triangle_batch_guards {
    use super::*;

    #[test]
    fn stops_reporting() {
        let _slot = lock_guard_slot();
        enable_triangle_batch_guards(&Arc::new(RwLock::new(create_log_state())), 0.0);
        disable_triangle_batch_guards();
        assert!(!are_triangle_batch_guards_enabled());
    }
}

mod enable_triangle_batch_guards {
    use super::*;

    #[test]
    fn warns_once_about_a_partial_trailing_triangle() {
        let _slot = lock_guard_slot();
        let log_state = Arc::new(RwLock::new(create_log_state()));
        let memory = create_memory_log_sink(8);
        add_log_sink(&log_state, memory.sink.clone());
        enable_triangle_batch_guards(&log_state, 0.0);
        let batch = create_triangle_batch();
        resize_triangle_batch(&mut batch.write().unwrap(), 3, 4);
        let mut out = create_rectangle(0.0, 0.0, 0.0, 0.0);
        compute_triangle_batch_local_bounds_rectangle(&mut out, &batch.read().unwrap());
        compute_triangle_batch_local_bounds_rectangle(&mut out, &batch.read().unwrap());
        disable_triangle_batch_guards();
        let mut entries = Vec::new();
        get_memory_log_sink_entries(&mut entries, &memory);
        assert_eq!(entries.len(), 1);
        assert!(format!("{:?}", entries[0]).contains("past its last whole triangle"));
    }
}
