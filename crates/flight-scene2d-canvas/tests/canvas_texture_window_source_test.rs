use std::sync::Arc;

use flight_scene2d_canvas::*;
use flight_texture::TextureUvTransform;

use crate::support::*;

mod resolve_canvas_texture_window_source {
    use super::*;

    #[test]
    fn returns_whole_windows_as_their_source_and_caches_sub_windows() {
        let canvas = create_test_canvas(1.0, 1.0);
        register_canvas_image_texture_resolver(&canvas.resolvers);
        let texture = create_test_image_texture(&canvas, 2, 1, &[255, 0, 0, 255, 0, 0, 255, 255]);
        let whole = resolve_canvas_texture_window_source(&canvas.resolvers, &texture).unwrap();
        let source = resolve_canvas_texture(&canvas.resolvers, &*texture.read().unwrap()).unwrap();
        assert!(Arc::ptr_eq(&whole, &source));
        texture.write().unwrap().texture_fields_mut().uv_scale.x = 0.5;
        let half = resolve_canvas_texture_window_source(&canvas.resolvers, &texture).unwrap();
        assert!(!Arc::ptr_eq(&half, &source));
        let again = resolve_canvas_texture_window_source(&canvas.resolvers, &texture).unwrap();
        assert!(Arc::ptr_eq(&half, &again));
        texture.write().unwrap().texture_fields_mut().uv_offset.x = 0.5;
        let moved = resolve_canvas_texture_window_source(&canvas.resolvers, &texture).unwrap();
        assert!(!Arc::ptr_eq(&half, &moved));
        let target = create_test_canvas(1.0, 1.0);
        get_test_context(&target).draw_image(&moved, 0.0, 0.0);
        assert_eq!(get_test_pixel(&target, 0, 0), [0, 0, 255, 255]);
    }

    #[test]
    fn resolves_nothing_without_a_resolver_for_the_source() {
        let canvas = create_test_canvas(1.0, 1.0);
        let texture = create_test_image_texture(&canvas, 1, 1, &[0, 0, 0, 255]);
        assert!(resolve_canvas_texture_window_source(&canvas.resolvers, &texture).is_none());
    }
}
