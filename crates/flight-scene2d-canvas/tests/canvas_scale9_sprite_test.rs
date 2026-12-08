use flight_geometry::create_rectangle;
use flight_node::{NodeRef, add_node_child};
use flight_scene2d::{create_display_object, create_scale9_sprite};
use flight_scene2d_canvas::*;
use flight_texture::{Texture, TextureFilter, TextureUvTransform};

use crate::support::*;

mod draw_canvas_scale9_sprite {
    use super::*;

    fn render_scale9_sprite(grid_x: f64) -> TestCanvas {
        let canvas = create_test_canvas(8.0, 1.0);
        let mut state = create_test_scene_render_state(&canvas);
        let pixels = [0, 0, 255, 255, 255, 0, 0, 255, 0, 255, 0, 255];
        let texture = create_test_image_texture(&canvas, 3, 1, &pixels);
        if let Texture::Texture2D(texture) = &mut *texture.write().unwrap() {
            texture.texture_fields_mut().sampler.mag_filter = TextureFilter::Nearest;
        }
        let sprite = create_scale9_sprite(&create_rectangle(grid_x, 0.0, 1.0, 1.0));
        {
            let mut sprite = sprite.write().unwrap();
            sprite.data.texture = Some(texture);
            sprite.scale_x = 2.0;
        }
        let root: NodeRef = create_display_object();
        let sprite: NodeRef = sprite;
        add_node_child(&root, &sprite);
        render_test_scene(&canvas, &mut state, &root, None);
        assert!(state.canvas_runtime.image_smoothing_enabled);
        return canvas;
    }

    #[test]
    fn stretches_only_the_centre_slice() {
        let canvas = render_scale9_sprite(1.0);
        assert_eq!(get_test_pixel(&canvas, 0, 0), [0, 0, 255, 255]);
        assert_eq!(get_test_pixel(&canvas, 1, 0), [255, 0, 0, 255]);
        assert_eq!(get_test_pixel(&canvas, 4, 0), [255, 0, 0, 255]);
        assert_eq!(get_test_pixel(&canvas, 5, 0), [0, 255, 0, 255]);
        assert_eq!(get_test_pixel(&canvas, 6, 0), [0, 0, 0, 0]);
    }

    #[test]
    fn draws_the_texture_whole_when_the_grid_cannot_apply() {
        let canvas = render_scale9_sprite(5.0);
        assert_eq!(get_test_pixel(&canvas, 1, 0), [0, 0, 255, 255]);
        assert_eq!(get_test_pixel(&canvas, 2, 0), [255, 0, 0, 255]);
        assert_eq!(get_test_pixel(&canvas, 5, 0), [0, 255, 0, 255]);
        assert_eq!(get_test_pixel(&canvas, 6, 0), [0, 0, 0, 0]);
    }

    #[test]
    fn draws_nothing_without_a_texture() {
        let canvas = create_test_canvas(2.0, 2.0);
        let mut state = create_test_scene_render_state(&canvas);
        let root: NodeRef = create_scale9_sprite(&create_rectangle(0.0, 0.0, 1.0, 1.0));
        let (proxies, pass) = begin_test_proxy_pass(&canvas, &mut state, &root);
        draw_canvas_scale9_sprite(&mut state, proxies.entries.iter().flatten().next().unwrap());
        end_canvas_render_pass(&mut state, pass);
        assert_eq!(get_test_pixel(&canvas, 0, 0), [0, 0, 0, 0]);
    }
}
