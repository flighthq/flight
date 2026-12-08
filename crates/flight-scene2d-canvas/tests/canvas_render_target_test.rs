use flight_scene2d_canvas::*;

use crate::support::*;

mod create_canvas_screen_render_target {
    use super::*;

    #[test]
    fn presents_the_caller_surface_at_its_extent() {
        let canvas = create_test_canvas(5.0, 4.0);
        let target = create_canvas_screen_render_target(&canvas.surface);
        let target = target.read().unwrap();
        assert_eq!(
            (target.width, target.height, target.color_attachments),
            (5, 4, 1)
        );
        assert_eq!(
            target.surface_ownership,
            CanvasRenderTargetSurfaceOwnership::Caller
        );
        assert!(target.canvas_host.is_none());
        assert!(std::sync::Arc::ptr_eq(&target.surface, &canvas.surface));
    }
}

mod create_canvas_texture_render_target {
    use super::*;

    #[test]
    fn borrows_a_rounded_up_surface_from_the_host() {
        let canvas = create_test_canvas(1.0, 1.0);
        let host = flight_host_canvas::get_native_canvas_host_capability(&canvas.host).clone();
        let target = create_canvas_texture_render_target(&host, 2.5, 0.0);
        let target = target.read().unwrap();
        assert_eq!((target.width, target.height), (3, 1));
        assert_eq!(
            target.surface_ownership,
            CanvasRenderTargetSurfaceOwnership::Flight
        );
        assert_eq!(target.context.handle.get_canvas_width(), 3);
    }
}

mod destroy_canvas_texture_render_target {
    use super::*;

    #[test]
    fn returns_the_surface_to_its_host() {
        let canvas = create_test_canvas(1.0, 1.0);
        let host = flight_host_canvas::get_native_canvas_host_capability(&canvas.host).clone();
        let target = create_canvas_texture_render_target(&host, 4.0, 4.0);
        let mut target = target.write().unwrap();
        let context = target.context.handle.clone();
        destroy_canvas_texture_render_target(&mut target);
        assert_eq!((target.width, target.height), (0, 0));
        assert_eq!(context.get_canvas_width(), 0);
    }
}

mod dispose_canvas_screen_render_target {
    use super::*;

    #[test]
    fn zeroes_the_extent_and_keeps_the_surface() {
        let canvas = create_test_canvas(3.0, 3.0);
        let target = create_canvas_screen_render_target(&canvas.surface);
        dispose_canvas_screen_render_target(&mut target.write().unwrap());
        assert_eq!(target.read().unwrap().width, 0);
        assert_eq!(get_test_context(&canvas).get_canvas_width(), 3);
    }
}

mod is_canvas_screen_render_target {
    use super::*;

    #[test]
    fn reads_the_surface_ownership() {
        let canvas = create_test_canvas(1.0, 1.0);
        let host = flight_host_canvas::get_native_canvas_host_capability(&canvas.host).clone();
        let screen = create_canvas_screen_render_target(&canvas.surface);
        let texture = create_canvas_texture_render_target(&host, 1.0, 1.0);
        assert!(is_canvas_screen_render_target(&screen.read().unwrap()));
        assert!(!is_canvas_screen_render_target(&*texture.read().unwrap()));
    }
}

mod resize_canvas_texture_render_target {
    use super::*;

    #[test]
    fn swaps_in_a_surface_of_the_new_extent() {
        let canvas = create_test_canvas(1.0, 1.0);
        let host = flight_host_canvas::get_native_canvas_host_capability(&canvas.host).clone();
        let target = create_canvas_texture_render_target(&host, 2.0, 2.0);
        let mut target = target.write().unwrap();
        let old = target.context.handle.clone();
        resize_canvas_texture_render_target(&mut target, 6.2, 5.0);
        assert_eq!((target.width, target.height), (7, 5));
        assert_eq!(target.context.handle.get_canvas_width(), 7);
        assert_eq!(old.get_canvas_width(), 0);
    }

    #[test]
    fn throws_for_a_screen_target() {
        let canvas = create_test_canvas(1.0, 1.0);
        let target = create_canvas_screen_render_target(&canvas.surface);
        let message = get_test_thrown_message(|| {
            resize_canvas_texture_render_target(&mut target.write().unwrap(), 2.0, 2.0)
        })
        .unwrap();
        assert!(message.contains("not a texture target"));
    }
}
