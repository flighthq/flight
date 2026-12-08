use std::sync::Arc;

use flight_render::RenderTargetDescriptor;
use flight_scene2d_canvas::*;
use flight_texture::TextureUvTransform;

use crate::support::*;

fn create_test_pool(canvas: &TestCanvas) -> CanvasRenderTexturePool {
    let host = flight_host_canvas::get_native_canvas_host_capability(&canvas.host);
    return create_canvas_render_texture_pool(host);
}

mod acquire_canvas_render_texture {
    use super::*;

    #[test]
    fn leases_a_texture_and_reuses_released_ones() {
        let canvas = create_test_canvas(1.0, 1.0);
        let state = create_test_canvas_render_state(&canvas);
        let mut pool = create_test_pool(&canvas);
        let descriptor = create_test_render_target_descriptor(4.0, 3.0);
        let first = acquire_canvas_render_texture(&state, &mut pool, &descriptor);
        assert_eq!(pool.leased.len(), 1);
        let explanation = explain_canvas_render_texture(&state, &*first.read().unwrap());
        assert_eq!((explanation.width, explanation.height), (4, 3));
        release_canvas_render_texture(&state, &mut pool, &first);
        let resized = create_test_render_target_descriptor(6.0, 2.0);
        let second = acquire_canvas_render_texture(&state, &mut pool, &resized);
        assert!(Arc::ptr_eq(&first, &second));
        let explanation = explain_canvas_render_texture(&state, &*second.read().unwrap());
        assert_eq!((explanation.width, explanation.height), (6, 2));
        assert_eq!(
            second.read().unwrap().texture_fields().color_space,
            flight_texture::TextureColorSpace::Srgb
        );
    }

    #[test]
    fn refuses_a_second_state() {
        let canvas = create_test_canvas(1.0, 1.0);
        let state = create_test_canvas_render_state(&canvas);
        let other = create_test_canvas_render_state(&canvas);
        let mut pool = create_test_pool(&canvas);
        let descriptor = create_test_render_target_descriptor(1.0, 1.0);
        acquire_canvas_render_texture(&state, &mut pool, &descriptor);
        let message = get_test_thrown_message(|| {
            acquire_canvas_render_texture(&other, &mut pool, &descriptor)
        });
        assert!(message.unwrap().contains("cannot cross"));
    }
}

mod create_canvas_render_texture_pool {
    use super::*;

    #[test]
    fn starts_empty_and_unowned() {
        let canvas = create_test_canvas(1.0, 1.0);
        let pool = create_test_pool(&canvas);
        assert!(pool.free.is_empty() && pool.leased.is_empty());
        assert!(pool.owner.is_none() && !pool.destroyed);
        assert!(pool.effect_targets.free.is_empty());
    }
}

mod destroy_canvas_render_texture_pool {
    use super::*;

    #[test]
    fn destroys_every_target_and_refuses_reuse() {
        let canvas = create_test_canvas(1.0, 1.0);
        let mut state = create_test_canvas_render_state(&canvas);
        let mut pool = create_test_pool(&canvas);
        let descriptor = create_test_render_target_descriptor(2.0, 2.0);
        let texture = acquire_canvas_render_texture(&state, &mut pool, &descriptor);
        render_into_canvas_render_texture(&mut state, &mut texture.write().unwrap(), |_, _| {});
        let target = get_canvas_render_texture_target(&state, &*texture.read().unwrap()).unwrap();
        let context = target.read().unwrap().context.handle.clone();
        destroy_canvas_render_texture_pool(&state, &mut pool);
        destroy_canvas_render_texture_pool(&state, &mut pool);
        assert!(pool.destroyed && pool.owner.is_none());
        assert_eq!(context.get_canvas_width(), 0);
        let message = get_test_thrown_message(|| {
            acquire_canvas_render_texture(&state, &mut pool, &descriptor)
        });
        assert!(message.unwrap().contains("destroyed"));
    }
}

mod release_canvas_render_texture {
    use super::*;

    #[test]
    fn marks_the_texture_released_and_refuses_strangers() {
        let canvas = create_test_canvas(1.0, 1.0);
        let mut state = create_test_canvas_render_state(&canvas);
        let mut pool = create_test_pool(&canvas);
        let descriptor = create_test_render_target_descriptor(2.0, 2.0);
        let texture = acquire_canvas_render_texture(&state, &mut pool, &descriptor);
        render_into_canvas_render_texture(&mut state, &mut texture.write().unwrap(), |_, _| {});
        release_canvas_render_texture(&state, &mut pool, &texture);
        let status = explain_canvas_render_texture(&state, &*texture.read().unwrap()).status;
        assert_eq!(status, CanvasRenderTextureStatus::Released);
        assert_eq!(pool.free.len(), 1);
        let message =
            get_test_thrown_message(|| release_canvas_render_texture(&state, &mut pool, &texture));
        assert!(message.unwrap().contains("not leased"));
    }
}

mod with_canvas_render_textures {
    use super::*;

    #[test]
    fn releases_every_lease_even_when_the_callback_throws() {
        let canvas = create_test_canvas(1.0, 1.0);
        let state = create_test_canvas_render_state(&canvas);
        let mut pool = create_test_pool(&canvas);
        let descriptors: Vec<RenderTargetDescriptor> = vec![
            create_test_render_target_descriptor(1.0, 1.0),
            create_test_render_target_descriptor(2.0, 2.0),
        ];
        let count =
            with_canvas_render_textures(&state, &mut pool, &descriptors, |textures| textures.len());
        assert_eq!(count, 2);
        assert!(pool.leased.is_empty());
        assert_eq!(pool.free.len(), 2);
        let thrown = get_test_thrown_message(|| {
            with_canvas_render_textures(&state, &mut pool, &descriptors, |_| {
                flight_entity::throw_error("callback failed");
            })
        });
        assert_eq!(thrown.as_deref(), Some("callback failed"));
        assert!(pool.leased.is_empty());
    }
}
