//! flight-compiler: rust-only

use flight_node::create_viewport;
use flight_render::{
    RenderState, RenderTargetSize, create_render_state, create_render_view, resize_render_view,
};

mod create_render_view {
    use super::*;

    #[test]
    fn borrows_existing_resources_without_changing_them() {
        let mut state = create_render_state();
        state.render_state_mut().pixel_ratio = 1.5;
        let mut target = RenderTargetSize {
            width: 20.0,
            height: 40.0,
        };
        let mut viewport = create_viewport();
        viewport.x = 5.0;

        let _view = create_render_view(&mut state, &mut target, &mut viewport);
        assert_eq!(state.render_state().pixel_ratio, 1.5);
        assert_eq!(
            target,
            RenderTargetSize {
                width: 20.0,
                height: 40.0
            }
        );
        assert_eq!(viewport.x, 5.0);
    }
}

mod resize_render_view {
    use super::*;

    #[test]
    fn rounds_dimensions_and_resizes_only_on_extent_changes() {
        let mut state = create_render_state();
        let mut target = RenderTargetSize {
            width: 0.0,
            height: 0.0,
        };
        let mut viewport = create_viewport();
        viewport.x = 4.0;
        viewport.y = 9.0;

        let mut view = create_render_view(&mut state, &mut target, &mut viewport);
        let mut resizes = 0;
        resize_render_view(
            &mut view,
            5.25,
            -2.0,
            2.0,
            |state, target, width, height| {
                assert_eq!(state.render_state().pixel_ratio, 1.0);
                assert_eq!((width, height), (11.0, 0.0));
                *target = RenderTargetSize { width, height };
                resizes += 1;
                Ok::<(), ()>(())
            },
        )
        .unwrap();
        resize_render_view(&mut view, 11.0, 0.0, 1.0, |_, _, _, _| -> Result<(), ()> {
            panic!("target storage already matches the device-pixel extent");
        })
        .unwrap();

        assert_eq!(resizes, 1);
        assert_eq!(
            target,
            RenderTargetSize {
                width: 11.0,
                height: 0.0
            }
        );
        assert_eq!((viewport.x, viewport.y), (0.0, 0.0));
        assert_eq!((viewport.width, viewport.height), (11.0, 0.0));
        assert_eq!(viewport.device_pixel_ratio, 1.0);
        assert_eq!(state.render_state().pixel_ratio, 1.0);
    }

    #[test]
    fn preserves_viewport_and_pixel_ratio_when_backend_refuses_resize() {
        let mut state = create_render_state();
        let mut target = RenderTargetSize {
            width: 3.0,
            height: 4.0,
        };
        let mut viewport = create_viewport();
        viewport.x = 7.0;
        viewport.width = 3.0;

        let mut view = create_render_view(&mut state, &mut target, &mut viewport);
        let result = resize_render_view(&mut view, 10.0, 10.0, 2.0, |_, _, _, _| Err("refused"));
        assert_eq!(result, Err("refused"));
        assert_eq!(
            target,
            RenderTargetSize {
                width: 3.0,
                height: 4.0
            }
        );
        assert_eq!(
            (viewport.x, viewport.width, viewport.device_pixel_ratio),
            (7.0, 3.0, 1.0)
        );
        assert_eq!(state.render_state().pixel_ratio, 1.0);
    }
}
