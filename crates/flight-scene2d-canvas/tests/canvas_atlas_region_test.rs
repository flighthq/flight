use flight_textureatlas::{TextureAtlasRotation, create_texture_atlas_region};

use crate::support::*;
use flight_scene2d_canvas::*;

mod draw_canvas_atlas_region {
    use super::*;

    fn draw_rotated(rotation: TextureAtlasRotation) -> TestCanvas {
        let canvas = create_test_canvas(1.0, 2.0);
        let pixels = [255, 0, 0, 255, 0, 0, 255, 255];
        let image =
            flight_host_canvas::create_native_canvas_image_source(&canvas.host, 2, 1, &pixels)
                .unwrap();
        let region = create_texture_atlas_region();
        {
            let mut region = region.write().unwrap();
            region.width = 2.0;
            region.height = 1.0;
            region.rotation = rotation;
        }
        let context = get_test_context(&canvas);
        context.set_image_smoothing_enabled(false);
        draw_canvas_atlas_region(
            &*context,
            &image,
            &region.read().unwrap(),
            0.0,
            0.0,
            1.0,
            2.0,
        );
        return canvas;
    }

    #[test]
    fn draws_an_unrotated_region_scaled_into_the_destination() {
        let canvas = create_test_canvas(4.0, 1.0);
        let pixels = [255, 0, 0, 255, 0, 0, 255, 255];
        let image =
            flight_host_canvas::create_native_canvas_image_source(&canvas.host, 2, 1, &pixels)
                .unwrap();
        let region = create_texture_atlas_region();
        {
            let mut region = region.write().unwrap();
            region.x = 1.0;
            region.width = 1.0;
            region.height = 1.0;
        }
        let context = get_test_context(&canvas);
        context.set_image_smoothing_enabled(false);
        draw_canvas_atlas_region(
            &*context,
            &image,
            &region.read().unwrap(),
            1.0,
            0.0,
            2.0,
            1.0,
        );
        assert_eq!(get_test_pixel(&canvas, 0, 0), [0, 0, 0, 0]);
        assert_eq!(get_test_pixel(&canvas, 1, 0), [0, 0, 255, 255]);
        assert_eq!(get_test_pixel(&canvas, 2, 0), [0, 0, 255, 255]);
        assert_eq!(get_test_pixel(&canvas, 3, 0), [0, 0, 0, 0]);
    }

    #[test]
    fn turns_a_clockwise_frame_upright() {
        let canvas = draw_rotated(TextureAtlasRotation::Clockwise90);
        assert_eq!(get_test_pixel(&canvas, 0, 0), [0, 0, 255, 255]);
        assert_eq!(get_test_pixel(&canvas, 0, 1), [255, 0, 0, 255]);
    }

    #[test]
    fn turns_a_counterclockwise_frame_upright() {
        let canvas = draw_rotated(TextureAtlasRotation::Counterclockwise90);
        assert_eq!(get_test_pixel(&canvas, 0, 0), [255, 0, 0, 255]);
        assert_eq!(get_test_pixel(&canvas, 0, 1), [0, 0, 255, 255]);
    }
}
