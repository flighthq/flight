use flight_node::{NodeRef, add_node_child};
use flight_scene2d::{create_display_object, create_sprite};
use flight_scene2d_canvas::*;
use flight_texture::{Texture, TextureFilter, TextureUvTransform};

use crate::support::*;

mod draw_canvas_sprite {
    use super::*;

    #[test]
    fn draws_the_texture_view_with_alpha_and_transform() {
        let canvas = create_test_canvas(6.0, 2.0);
        let mut state = create_test_scene_render_state(&canvas);
        let pixels = [255, 0, 0, 255, 0, 0, 255, 255];
        let texture = create_test_image_texture(&canvas, 2, 1, &pixels);
        if let Texture::Texture2D(texture) = &mut *texture.write().unwrap() {
            texture.texture_fields_mut().sampler.mag_filter = TextureFilter::Nearest;
        }
        let sprite = create_sprite();
        {
            let mut sprite = sprite.write().unwrap();
            sprite.data.texture = Some(texture);
            sprite.x = 2.0;
            sprite.scale_y = 2.0;
            sprite.alpha = 0.5;
        }
        let root: NodeRef = create_display_object();
        let sprite: NodeRef = sprite;
        add_node_child(&root, &sprite);
        render_test_scene(&canvas, &mut state, &root, None);
        assert_eq!(get_test_pixel(&canvas, 1, 0), [0, 0, 0, 0]);
        assert_eq!(get_test_pixel(&canvas, 2, 1)[3], 128);
        assert_eq!(get_test_pixel(&canvas, 3, 1)[2], 255);
        assert_eq!(get_test_pixel(&canvas, 4, 0), [0, 0, 0, 0]);
        assert!(state.canvas_runtime.image_smoothing_enabled);
    }

    #[test]
    fn draws_nothing_without_a_texture() {
        let canvas = create_test_canvas(2.0, 2.0);
        let mut state = create_test_scene_render_state(&canvas);
        let root: NodeRef = create_sprite();
        let (proxies, pass) = begin_test_proxy_pass(&canvas, &mut state, &root);
        draw_canvas_sprite(&mut state, proxies.entries.iter().flatten().next().unwrap());
        end_canvas_render_pass(&mut state, pass);
        assert_eq!(get_test_pixel(&canvas, 0, 0), [0, 0, 0, 0]);
        assert!(std::ptr::fn_addr_eq(
            CANVAS_SPRITE_RENDERER.submit,
            draw_canvas_sprite
                as fn(&mut CanvasRenderState, &flight_render::RenderProxy2D<CanvasRenderState>)
        ));
    }
}
