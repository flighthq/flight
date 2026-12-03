//! flight-compiler: rust-only

use flight_interaction::contract::*;

mod create_focus_manager_options {
    use super::*;

    #[test]
    fn returns_all_none() {
        let opts = create_focus_manager_options();
        assert!(opts.wrap.is_none());
    }
}

mod create_focus_navigation_input {
    use super::*;

    #[test]
    fn starts_with_an_unconnected_key_down_signal() {
        let input = create_focus_navigation_input();
        assert!(!flight_signals::has_signal_slots(&input.on_key_down));
    }
}

mod create_interaction_manager_options {
    use super::*;

    #[test]
    fn returns_all_none() {
        let opts = create_interaction_manager_options();
        assert!(opts.cursor_backend.is_none());
        assert!(opts.double_click_delay.is_none());
        assert!(opts.double_click_distance.is_none());
        assert!(opts.enabled.is_none());
        assert!(opts.precise.is_none());
        assert!(opts.spatial_index.is_none());
        assert!(opts.suppress_touch_hover.is_none());
        assert!(opts.tracked_subscribers_only.is_none());
    }
}

mod create_pointer_event_data {
    use super::*;

    #[test]
    fn returns_the_empty_mouse_event() {
        let data = create_pointer_event_data();
        assert!(!data.alt_key);
        assert_eq!(data.button, 0);
        assert_eq!(data.buttons, 0);
        assert!(!data.ctrl_key);
        assert!(data.current_target.is_none());
        assert_eq!(data.delta_x, 0.0);
        assert_eq!(data.delta_y, 0.0);
        assert_eq!(data.local_x, 0.0);
        assert_eq!(data.local_y, 0.0);
        assert!(!data.meta_key);
        assert_eq!(data.pointer_id, 0);
        assert_eq!(data.pointer_type, flight_input::PointerType::Mouse);
        assert!(!data.shift_key);
        assert!(data.target.is_none());
        assert_eq!(data.world_x, 0.0);
        assert_eq!(data.world_y, 0.0);
        assert_eq!(data.x, 0.0);
        assert_eq!(data.y, 0.0);
    }
}
