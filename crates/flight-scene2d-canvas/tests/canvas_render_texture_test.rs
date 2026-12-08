use flight_scene2d_canvas::*;
use flight_texture::TextureUvTransform;

use crate::support::*;

fn render_red(state: &mut CanvasRenderState, texture: &mut flight_render::RenderTexture) {
    render_into_canvas_render_texture(state, texture, |state, _pass| {
        fill_test_canvas(state, "#ff0000");
    });
}

mod bind_canvas_render_texture {
    use super::*;

    #[test]
    fn binds_only_a_ready_texture() {
        let canvas = create_test_canvas(1.0, 1.0);
        let mut state = create_test_canvas_render_state(&canvas);
        let mut texture = create_test_render_texture(3, 2);
        assert!(bind_canvas_render_texture(&state, &texture).is_none());
        render_red(&mut state, &mut texture);
        let image = bind_canvas_render_texture(&state, &texture).unwrap();
        let target = get_canvas_render_texture_target(&state, &texture).unwrap();
        let surface = target.read().unwrap().surface.clone();
        let handle = flight_surface::get_surface_handle(&*surface.read().unwrap()).unwrap();
        assert!(std::sync::Arc::ptr_eq(&image.handle, &handle.handle));
    }
}

mod destroy_canvas_render_texture {
    use super::*;

    #[test]
    fn returns_the_target_surface() {
        let canvas = create_test_canvas(1.0, 1.0);
        let mut state = create_test_canvas_render_state(&canvas);
        let mut texture = create_test_render_texture(3, 2);
        render_red(&mut state, &mut texture);
        let target = get_canvas_render_texture_target(&state, &texture).unwrap();
        let context = target.read().unwrap().context.handle.clone();
        destroy_canvas_render_texture(&state, &texture);
        assert_eq!(context.get_canvas_width(), 0);
        assert!(!is_canvas_render_texture_ready(&state, &texture));
    }
}

mod explain_canvas_render_texture {
    use super::*;

    #[test]
    fn reports_the_target_or_the_texture_extent() {
        let canvas = create_test_canvas(1.0, 1.0);
        let mut state = create_test_canvas_render_state(&canvas);
        let mut texture = create_test_render_texture(5, 4);
        let explanation = explain_canvas_render_texture(&state, &texture);
        assert_eq!(explanation.status, CanvasRenderTextureStatus::Unrendered);
        assert_eq!((explanation.width, explanation.height), (5, 4));
        render_red(&mut state, &mut texture);
        let explanation = explain_canvas_render_texture(&state, &texture);
        assert_eq!(explanation.status, CanvasRenderTextureStatus::Ready);
        assert_eq!((explanation.width, explanation.height), (5, 4));
    }
}

mod get_canvas_render_texture_target {
    use super::*;

    #[test]
    fn returns_the_target_only_when_ready() {
        let canvas = create_test_canvas(1.0, 1.0);
        let mut state = create_test_canvas_render_state(&canvas);
        let mut texture = create_test_render_texture(2, 2);
        assert!(get_canvas_render_texture_target(&state, &texture).is_none());
        render_red(&mut state, &mut texture);
        let target = get_canvas_render_texture_target(&state, &texture).unwrap();
        assert_eq!(target.read().unwrap().width, 2);
        invalidate_canvas_render_texture(&state, &texture, None);
        assert!(get_canvas_render_texture_target(&state, &texture).is_none());
    }
}

mod invalidate_canvas_render_texture {
    use super::*;

    #[test]
    fn sets_the_status() {
        let canvas = create_test_canvas(1.0, 1.0);
        let mut state = create_test_canvas_render_state(&canvas);
        let mut texture = create_test_render_texture(2, 2);
        invalidate_canvas_render_texture(&state, &texture, Some(CanvasRenderTextureStatus::Ready));
        assert!(!is_canvas_render_texture_ready(&state, &texture));
        render_red(&mut state, &mut texture);
        invalidate_canvas_render_texture(
            &state,
            &texture,
            Some(CanvasRenderTextureStatus::Released),
        );
        let status = explain_canvas_render_texture(&state, &texture).status;
        assert_eq!(status, CanvasRenderTextureStatus::Released);
    }
}

mod is_canvas_render_texture_ready {
    use super::*;

    #[test]
    fn is_ready_after_a_completed_render() {
        let canvas = create_test_canvas(1.0, 1.0);
        let mut state = create_test_canvas_render_state(&canvas);
        let mut texture = create_test_render_texture(2, 2);
        assert!(!is_canvas_render_texture_ready(&state, &texture));
        render_red(&mut state, &mut texture);
        assert!(is_canvas_render_texture_ready(&state, &texture));
    }
}

mod render_into_canvas_render_texture {
    use super::*;

    #[test]
    fn draws_into_the_target_and_restores_the_enclosing_pass() {
        let canvas = create_test_canvas(2.0, 2.0);
        let mut state = create_test_canvas_render_state(&canvas);
        let screen = create_canvas_screen_render_target(&canvas.surface);
        let outer = begin_canvas_render_pass(&mut state, &screen, None);
        let mut texture = create_test_render_texture(2, 2);
        let version = texture.texture_fields().version;
        let viewport =
            render_into_canvas_render_texture(&mut state, &mut texture, |state, pass| {
                fill_test_canvas(state, "#00ff00");
                return pass.viewport;
            });
        assert_eq!((viewport.width, viewport.height), (2, 2));
        assert_eq!(texture.texture_fields().version, version.wrapping_add(1));
        assert!(std::sync::Arc::ptr_eq(
            get_canvas_active_render_target(&state).unwrap(),
            &screen
        ));
        let target = get_canvas_render_texture_target(&state, &texture).unwrap();
        let mut pixels = Vec::new();
        let ok = target
            .read()
            .unwrap()
            .context
            .handle
            .get_image_data(&mut pixels, 0, 0, 1, 1);
        assert!(ok);
        assert_eq!(pixels, vec![0, 255, 0, 255]);
        end_canvas_render_pass(&mut state, outer);
    }

    #[test]
    fn restores_the_pass_when_the_callback_throws() {
        let canvas = create_test_canvas(2.0, 2.0);
        let mut state = create_test_canvas_render_state(&canvas);
        let mut texture = create_test_render_texture(2, 2);
        let message = get_test_thrown_message(|| {
            render_into_canvas_render_texture(&mut state, &mut texture, |_state, _pass| {
                flight_entity::throw_error("draw failed");
            })
        });
        assert_eq!(message.as_deref(), Some("draw failed"));
        assert!(state.context.is_none());
        assert!(!is_canvas_render_texture_ready(&state, &texture));
    }
}

mod write_canvas_render_texture_target {
    use super::*;

    #[test]
    fn hands_out_the_target_and_resizes_it_to_the_texture() {
        let canvas = create_test_canvas(1.0, 1.0);
        let mut state = create_test_canvas_render_state(&canvas);
        let mut texture = create_test_render_texture(2, 2);
        let width =
            write_canvas_render_texture_target(&mut state, &mut texture, |state, target| {
                assert_eq!(
                    explain_canvas_render_texture(state, &create_test_render_texture(1, 1)).status,
                    CanvasRenderTextureStatus::Unrendered
                );
                return target.read().unwrap().width;
            });
        assert_eq!(width, 2);
        assert!(is_canvas_render_texture_ready(&state, &texture));
    }

    #[test]
    fn leaves_a_failed_write_unrendered() {
        let canvas = create_test_canvas(1.0, 1.0);
        let mut state = create_test_canvas_render_state(&canvas);
        let mut texture = create_test_render_texture(2, 2);
        let version = texture.texture_fields().version;
        let thrown = get_test_thrown_message(|| {
            write_canvas_render_texture_target(&mut state, &mut texture, |_state, _target| {
                flight_entity::throw_error("write failed");
            })
        });
        assert!(thrown.is_some());
        let status = explain_canvas_render_texture(&state, &texture).status;
        assert_eq!(status, CanvasRenderTextureStatus::Unrendered);
        assert_eq!(texture.texture_fields().version, version);
    }
}
