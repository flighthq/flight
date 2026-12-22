//! flight-compiler: target-native

//! flight-compiler: target-native

use std::sync::Arc;

use flight_geometry::contract::*;

mod get_geometry_pool_release_guard {
    use super::*;

    #[test]
    fn returns_the_installed_release_callback_until_it_is_removed() {
        assert!(get_geometry_pool_release_guard().is_none());
        let guard: GeometryPoolReleaseGuard = Arc::new(|_| {});
        set_geometry_pool_release_guard(Some(guard.clone()));
        assert!(Arc::ptr_eq(
            &get_geometry_pool_release_guard().unwrap(),
            &guard
        ));
        set_geometry_pool_release_guard(None);
        assert!(get_geometry_pool_release_guard().is_none());
    }
}

mod set_geometry_pool_release_guard {
    use super::*;

    #[test]
    fn installs_replaces_and_removes_the_release_callback() {
        let first: GeometryPoolReleaseGuard = Arc::new(|_| {});
        let second: GeometryPoolReleaseGuard = Arc::new(|_| {});
        assert_eq!(Arc::strong_count(&first), 1);
        assert_eq!(Arc::strong_count(&second), 1);

        set_geometry_pool_release_guard(Some(first.clone()));
        assert!(are_geometry_pool_guards_enabled());
        assert_eq!(Arc::strong_count(&first), 2);

        set_geometry_pool_release_guard(Some(second.clone()));
        assert!(are_geometry_pool_guards_enabled());
        assert_eq!(Arc::strong_count(&first), 1);
        assert_eq!(Arc::strong_count(&second), 2);

        set_geometry_pool_release_guard(None);
        assert!(!are_geometry_pool_guards_enabled());
        assert_eq!(Arc::strong_count(&second), 1);
    }
}
