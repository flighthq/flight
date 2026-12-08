use flight_scene2d_canvas::*;
use flight_texture::{TextureFilter, TextureUvTransform};

use crate::support::*;

const RED_BLUE: [u8; 8] = [255, 0, 0, 255, 0, 0, 255, 255];

mod draw_canvas_texture_view {
    use super::*;

    #[test]
    fn crops_positive_windows_and_flips_flipped_ones() {
        let canvas = create_test_canvas(4.0, 2.0);
        let texture = create_test_image_texture(&canvas, 2, 1, &RED_BLUE);
        let source = resolve_canvas_texture(&canvas.resolvers, &*texture.read().unwrap());
        assert!(source.is_none());
        register_canvas_image_texture_resolver(&canvas.resolvers);
        let source = resolve_canvas_texture(&canvas.resolvers, &*texture.read().unwrap()).unwrap();
        let context = get_test_context(&canvas);
        context.set_image_smoothing_enabled(false);
        texture.write().unwrap().texture_fields_mut().uv_offset.x = 0.5;
        texture.write().unwrap().texture_fields_mut().uv_scale.x = 0.5;
        draw_canvas_texture_view(&*context, &source, &*texture.read().unwrap(), 2.0, 1.0);
        assert_eq!(get_test_pixel(&canvas, 0, 0), [0, 0, 255, 255]);
        assert_eq!(get_test_pixel(&canvas, 1, 0), [0, 0, 255, 255]);
        {
            let mut guard = texture.write().unwrap();
            let fields = guard.texture_fields_mut();
            fields.uv_offset.x = 0.0;
            fields.uv_scale.x = 1.0;
            fields.flip_x = true;
        }
        context.set_transform(1.0, 0.0, 0.0, 1.0, 0.0, 1.0);
        draw_canvas_texture_view(&*context, &source, &*texture.read().unwrap(), 2.0, 1.0);
        assert_eq!(get_test_pixel(&canvas, 0, 1), [0, 0, 255, 255]);
        assert_eq!(get_test_pixel(&canvas, 1, 1), [255, 0, 0, 255]);
    }

    #[test]
    fn draws_nothing_for_an_empty_view() {
        let canvas = create_test_canvas(2.0, 1.0);
        register_canvas_image_texture_resolver(&canvas.resolvers);
        let texture = create_test_image_texture(&canvas, 2, 1, &RED_BLUE);
        let source = resolve_canvas_texture(&canvas.resolvers, &*texture.read().unwrap()).unwrap();
        let context = get_test_context(&canvas);
        draw_canvas_texture_view(&*context, &source, &*texture.read().unwrap(), 0.0, 1.0);
        assert_eq!(get_test_pixel(&canvas, 0, 0), [0, 0, 0, 0]);
    }
}

mod is_canvas_texture_filter_nearest {
    use super::*;

    #[test]
    fn counts_every_nearest_filter() {
        assert!(is_canvas_texture_filter_nearest(TextureFilter::Nearest));
        assert!(is_canvas_texture_filter_nearest(
            TextureFilter::NearestMipmapLinear
        ));
        assert!(is_canvas_texture_filter_nearest(
            TextureFilter::NearestMipmapNearest
        ));
        assert!(!is_canvas_texture_filter_nearest(TextureFilter::Linear));
        assert!(!is_canvas_texture_filter_nearest(
            TextureFilter::LinearMipmapNearest
        ));
    }
}
