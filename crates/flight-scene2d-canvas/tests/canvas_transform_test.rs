use flight_geometry::create_matrix;
use flight_scene2d_canvas::*;

use crate::support::*;

mod set_canvas_transform {
    use super::*;

    #[test]
    fn writes_the_matrix_and_narrows_translation_when_rounding() {
        let canvas = create_test_canvas(1.0, 1.0);
        let mut state = create_test_canvas_render_state(&canvas);
        let context = get_test_context(&canvas);
        let matrix = create_matrix(2.0, 0.5, -0.5, 3.0, 0.1, 7.25);
        set_canvas_transform(&state, &*context, &matrix);
        let written = context.get_transform();
        assert_eq!(
            (written.a, written.b, written.c, written.d),
            (2.0, 0.5, -0.5, 3.0)
        );
        // The native host keeps its transform in single precision.
        assert_eq!((written.e, written.f), (f64::from(0.1_f32), 7.25));
        state.render.round_pixels = true;
        set_canvas_transform(&state, &*context, &matrix);
        assert_eq!(context.get_transform().e, f64::from(0.1_f32));
    }
}
