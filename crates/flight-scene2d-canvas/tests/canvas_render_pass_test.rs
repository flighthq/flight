use flight_render::RenderTargetClear;
use flight_scene2d_canvas::*;

use crate::support::*;

fn clear_color(color: [f32; 4]) -> RenderTargetClear {
    return RenderTargetClear {
        color: Some(color),
        colors: None,
        depth: None,
        stencil: None,
    };
}

mod begin_canvas_render_pass {
    use super::*;

    #[test]
    fn binds_the_target_context_and_resets_compositing() {
        let canvas = create_test_canvas(4.0, 3.0);
        let mut state = create_test_canvas_render_state(&canvas);
        let target = create_canvas_screen_render_target(&canvas.surface);
        let context = get_test_context(&canvas);
        context.set_global_alpha(0.25);
        context.set_global_composite_operation("multiply");
        context.set_transform(2.0, 0.0, 0.0, 2.0, 1.0, 1.0);
        let pass = begin_canvas_render_pass(&mut state, &target, None);
        assert_eq!((pass.viewport.width, pass.viewport.height), (4, 3));
        assert!(std::sync::Arc::ptr_eq(&pass.context.handle, &context));
        assert!(std::sync::Arc::ptr_eq(&pass.target, &target));
        assert_eq!(state.canvas_runtime.current_alpha, 1.0);
        assert!(state.canvas_runtime.current_blend_mode.is_none());
        let transform = context.get_transform();
        assert_eq!((transform.a, transform.e), (1.0, 0.0));
        fill_test_canvas(&state, "#ff0000");
        assert_eq!(get_test_pixel(&canvas, 3, 2), [255, 0, 0, 255]);
        end_canvas_render_pass(&mut state, pass);
    }

    #[test]
    fn clears_by_filling_or_erasing() {
        let canvas = create_test_canvas(2.0, 2.0);
        let mut state = create_test_canvas_render_state(&canvas);
        let target = create_canvas_screen_render_target(&canvas.surface);
        let pass = begin_canvas_render_pass(
            &mut state,
            &target,
            Some(&clear_color([0.0, 0.0, 1.0, 1.0])),
        );
        assert_eq!(get_test_pixel(&canvas, 1, 1), [0, 0, 255, 255]);
        end_canvas_render_pass(&mut state, pass);
        let pass = begin_canvas_render_pass(&mut state, &target, None);
        assert_eq!(get_test_pixel(&canvas, 1, 1), [0, 0, 255, 255]);
        end_canvas_render_pass(&mut state, pass);
        let pass = begin_canvas_render_pass(
            &mut state,
            &target,
            Some(&clear_color([1.0, 1.0, 1.0, 0.0])),
        );
        assert_eq!(get_test_pixel(&canvas, 1, 1), [0, 0, 0, 0]);
        end_canvas_render_pass(&mut state, pass);
    }
}

mod end_canvas_render_pass {
    use super::*;

    #[test]
    fn restores_the_enclosing_pass() {
        let canvas = create_test_canvas(2.0, 2.0);
        let mut state = create_test_canvas_render_state(&canvas);
        let screen = create_canvas_screen_render_target(&canvas.surface);
        let host = flight_host_canvas::get_native_canvas_host_capability(&canvas.host).clone();
        let offscreen = create_canvas_texture_render_target(&host, 3.0, 3.0);
        let outer = begin_canvas_render_pass(&mut state, &screen, None);
        set_canvas_global_alpha(&mut state, 0.5);
        let inner = begin_canvas_render_pass(&mut state, &offscreen, None);
        assert!(std::sync::Arc::ptr_eq(
            get_canvas_active_render_target(&state).unwrap(),
            &offscreen
        ));
        end_canvas_render_pass(&mut state, inner);
        assert!(std::sync::Arc::ptr_eq(
            get_canvas_active_render_target(&state).unwrap(),
            &screen
        ));
        assert_eq!(state.canvas_runtime.current_alpha, 0.5);
        assert!(std::sync::Arc::ptr_eq(
            &state.context.as_ref().unwrap().handle,
            &outer.context.handle
        ));
        end_canvas_render_pass(&mut state, outer);
        assert!(state.context.is_none());
        assert!(get_canvas_active_render_target(&state).is_none());
    }

    #[test]
    fn throws_when_the_pass_is_not_innermost() {
        let canvas = create_test_canvas(2.0, 2.0);
        let mut state = create_test_canvas_render_state(&canvas);
        let target = create_canvas_screen_render_target(&canvas.surface);
        let outer = begin_canvas_render_pass(&mut state, &target, None);
        let _inner = begin_canvas_render_pass(&mut state, &target, None);
        let message =
            get_test_thrown_message(|| end_canvas_render_pass(&mut state, outer)).unwrap();
        assert!(message.contains("innermost"));
    }
}

mod get_canvas_active_render_pass {
    use super::*;

    #[test]
    fn follows_nested_passes_and_restores_the_outer_viewport() {
        let canvas = create_test_canvas(4.0, 3.0);
        let mut state = create_test_canvas_render_state(&canvas);
        let outer = create_canvas_screen_render_target(&canvas.surface);
        let other = create_test_canvas(2.0, 1.0);
        let inner = create_canvas_screen_render_target(&other.surface);
        assert!(get_canvas_active_render_pass(&state).is_none());
        let first = begin_canvas_render_pass(&mut state, &outer, None);
        let second = begin_canvas_render_pass(&mut state, &inner, None);
        let active = get_canvas_active_render_pass(&state).unwrap();
        assert!(std::sync::Arc::ptr_eq(active.target, &inner));
        assert_eq!(active.viewport, second.viewport);
        end_canvas_render_pass(&mut state, second);
        let active = get_canvas_active_render_pass(&state).unwrap();
        assert!(std::sync::Arc::ptr_eq(active.target, &outer));
        assert_eq!(active.viewport, first.viewport);
        end_canvas_render_pass(&mut state, first);
        assert!(get_canvas_active_render_pass(&state).is_none());
    }
}

mod get_canvas_active_render_target {
    use super::*;

    #[test]
    fn is_none_outside_a_pass() {
        let canvas = create_test_canvas(2.0, 2.0);
        let mut state = create_test_canvas_render_state(&canvas);
        assert!(get_canvas_active_render_target(&state).is_none());
        let target = create_canvas_screen_render_target(&canvas.surface);
        let pass = begin_canvas_render_pass(&mut state, &target, None);
        assert!(get_canvas_active_render_target(&state).is_some());
        end_canvas_render_pass(&mut state, pass);
    }
}
