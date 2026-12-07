use flight_scene2d_canvas::*;

use crate::support::*;

mod acquire_canvas_texture_resolver_surface {
    use super::*;

    #[test]
    fn lends_surfaces_from_the_canvas_host() {
        let canvas = create_test_canvas(1.0, 1.0);
        let surface = acquire_canvas_texture_resolver_surface(&canvas.resolvers, 5.0, 3.0).unwrap();
        let context = surface.read().unwrap().context.handle.clone();
        assert_eq!(
            (context.get_canvas_width(), context.get_canvas_height()),
            (5, 3)
        );
        assert!(acquire_canvas_texture_resolver_surface(&canvas.resolvers, 0.0, 3.0).is_none());
    }
}

mod create_canvas_texture_resolvers {
    use super::*;

    #[test]
    fn holds_the_canvas_host_it_is_given() {
        let canvas = create_test_canvas(1.0, 1.0);
        let host = flight_host_canvas::get_native_canvas_host_capability(&canvas.host);
        let resolvers = create_canvas_texture_resolvers(host.clone());
        assert!(std::sync::Arc::ptr_eq(
            &resolvers.canvas_host.provider,
            &host.provider
        ));
        assert!(acquire_canvas_texture_resolver_surface(&resolvers, 2.0, 2.0).is_some());
    }
}

mod destroy_canvas_texture_resolvers {
    use super::*;

    #[test]
    fn frees_every_lent_surface_and_keeps_lending() {
        let canvas = create_test_canvas(1.0, 1.0);
        let surface = acquire_canvas_texture_resolver_surface(&canvas.resolvers, 4.0, 4.0).unwrap();
        let context = surface.read().unwrap().context.handle.clone();
        destroy_canvas_texture_resolvers(&canvas.resolvers);
        assert_eq!(context.get_canvas_width(), 0);
        assert!(acquire_canvas_texture_resolver_surface(&canvas.resolvers, 2.0, 2.0).is_some());
    }
}
