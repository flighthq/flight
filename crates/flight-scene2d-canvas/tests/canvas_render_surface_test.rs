use flight_scene2d_canvas::*;

use crate::support::*;

mod acquire_canvas_surface {
    use super::*;

    #[test]
    fn borrows_a_surface_or_none() {
        let canvas = create_test_canvas(1.0, 1.0);
        let host = flight_host_canvas::get_native_canvas_host_capability(&canvas.host).clone();
        let surface = acquire_canvas_surface(&host, 4.0, 2.0).unwrap();
        assert_eq!(
            surface.read().unwrap().context.handle.get_canvas_height(),
            2
        );
        assert!(acquire_canvas_surface(&host, -1.0, 2.0).is_none());
    }
}

mod destroy_canvas_surface_owned {
    use super::*;

    #[test]
    fn returns_the_surface_to_the_host() {
        let canvas = create_test_canvas(1.0, 1.0);
        let host = flight_host_canvas::get_native_canvas_host_capability(&canvas.host).clone();
        let surface = acquire_canvas_surface(&host, 4.0, 2.0).unwrap();
        destroy_canvas_surface_owned(&host, &surface);
        assert_eq!(surface.read().unwrap().context.handle.get_canvas_width(), 0);
    }
}

mod get_canvas_host {
    use super::*;

    #[test]
    fn returns_the_registered_host() {
        let canvas = create_test_canvas(1.0, 1.0);
        let state = create_test_canvas_render_state(&canvas);
        let host = flight_host_canvas::get_native_canvas_host_capability(&canvas.host);
        assert!(std::sync::Arc::ptr_eq(
            &get_canvas_host(&state).provider,
            &host.provider
        ));
    }

    #[test]
    fn throws_without_one() {
        let canvas = create_test_canvas(1.0, 1.0);
        let options = CanvasRenderStateOptions {
            canvas_texture_resolvers: Some(canvas.resolvers.clone()),
            ..test_default()
        };
        let state = create_canvas_render_state(Some(&options));
        let message = get_test_thrown_message(|| get_canvas_host(&state)).unwrap();
        assert!(message.contains("registerCanvasHost"));
    }
}

mod register_canvas_host {
    use super::*;

    #[test]
    fn installs_the_host() {
        let canvas = create_test_canvas(1.0, 1.0);
        let options = CanvasRenderStateOptions {
            canvas_texture_resolvers: Some(canvas.resolvers.clone()),
            ..test_default()
        };
        let mut state = create_canvas_render_state(Some(&options));
        let host = flight_host_canvas::get_native_canvas_host_capability(&canvas.host).clone();
        register_canvas_host(&mut state, host.clone());
        assert!(std::sync::Arc::ptr_eq(
            &get_canvas_host(&state).provider,
            &host.provider
        ));
    }
}
