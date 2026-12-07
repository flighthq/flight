use flight_render::{BaseRenderState, ShapeRasterizer};
use flight_scene2d_canvas::*;
use flight_shape::{append_shape_begin_fill, append_shape_rectangle};

use crate::support::*;

mod create_canvas_shape_rasterizer {
    use super::*;

    #[test]
    fn replays_commands_into_the_context_it_is_handed() {
        let canvas = create_test_canvas(6.0, 6.0);
        let mut state = create_test_render_state();
        let rasterizer: ShapeRasterizer<BaseRenderState> =
            create_canvas_shape_rasterizer(canvas.resolvers.clone());
        let shape = create_test_shape();
        append_shape_begin_fill(&shape, 0x00ff00ff, None);
        append_shape_rectangle(&shape, 0.0, 0.0, 3.0, 3.0);
        let commands = shape.read().unwrap().data.commands.clone();
        let context = canvas.surface.read().unwrap().context.clone();
        rasterizer(&context, &commands, &mut state);
        assert_eq!(get_test_pixel(&canvas, 1, 1), [0, 255, 0, 255]);
        assert_eq!(get_test_pixel(&canvas, 4, 4), [0, 0, 0, 0]);
    }
}
