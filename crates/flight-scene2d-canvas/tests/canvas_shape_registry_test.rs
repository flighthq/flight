use flight_host::Canvas2DContext;
use flight_render::create_render_state;
use flight_scene2d_canvas::*;
use flight_shape::ShapeCommandToken;

use crate::support::*;

fn draw_nothing(
    _context: &dyn Canvas2DContext,
    _state: &mut CanvasShapeDrawState,
    _buf: &[ShapeCommandToken],
    _index: usize,
    _resolvers: &CanvasTextureResolvers,
) {
}

fn command(key: &str) -> CanvasShapeCommand {
    return CanvasShapeCommand {
        draw: draw_nothing,
        key: key.to_string(),
    };
}

mod get_canvas_shape_command {
    use super::*;

    #[test]
    fn has_nothing_for_an_unregistered_key() {
        let state = create_test_render_state();
        assert!(get_canvas_shape_command(&state, "vendor:sparkle").is_none());
        assert!(get_canvas_shape_command(&create_render_state(), "moveTo").is_none());
    }
}

mod register_canvas_shape_command {
    use super::*;

    #[test]
    fn replaces_the_command_for_its_key() {
        let mut state = create_test_render_state();
        register_canvas_shape_command(&mut state, command("moveTo"));
        let replaced = get_canvas_shape_command(&state, "moveTo").unwrap();
        assert!(std::ptr::fn_addr_eq(
            replaced.draw,
            draw_nothing as CanvasShapeHandler
        ));
    }
}

mod register_canvas_shape_commands {
    use super::*;

    #[test]
    fn registers_each_command() {
        let mut state = create_render_state();
        register_canvas_shape_commands(&mut state, &[command("a"), command("b")]);
        assert!(get_canvas_shape_command(&state, "a").is_some());
        assert!(get_canvas_shape_command(&state, "b").is_some());
    }
}
