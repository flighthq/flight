use flight_scene2d_canvas::*;

use crate::support::*;

mod register_canvas_image_texture_resolver {
    use super::*;

    #[test]
    fn resolves_image_textures_to_their_host_source() {
        let canvas = create_test_canvas(1.0, 1.0);
        register_canvas_image_texture_resolver(&canvas.resolvers);
        let texture = create_test_image_texture(&canvas, 1, 1, &[1, 2, 3, 255]);
        let source = resolve_canvas_texture(&canvas.resolvers, &*texture.read().unwrap()).unwrap();
        get_test_context(&canvas).draw_image(&source, 0.0, 0.0);
        assert_eq!(get_test_pixel(&canvas, 0, 0), [1, 2, 3, 255]);
    }
}
