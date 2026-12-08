use flight_effects::create_blur_effect;
use flight_effects_canvas::*;

use crate::support::*;

mod apply_blur_effect_to_canvas {
    use super::*;

    #[test]
    fn spreads_a_hard_edge_across_neighbours() {
        let canvas = create_test_canvas();
        let source =
            create_test_target_with_rect(&canvas, 16, 16, (0, 0, 8, 16), [255, 255, 255, 255]);
        let dest = create_test_target(&canvas, 16, 16);
        let effect = read_test_effect(&create_blur_effect());
        apply_blur_effect_to_canvas(&source.read().unwrap(), &dest.read().unwrap(), &effect);
        let inside = read_test_pixel(&dest, 6, 8)[3];
        let edge = read_test_pixel(&dest, 8, 8)[3];
        let outside = read_test_pixel(&dest, 10, 8)[3];
        assert!(
            inside > edge && edge > outside && outside > 0,
            "{inside} {edge} {outside}"
        );
        assert!(inside < 255);
    }

    #[test]
    fn passes_through_at_a_zero_radius() {
        let canvas = create_test_canvas();
        let source = create_test_target_with_rect(&canvas, 4, 1, (0, 0, 2, 1), [255, 0, 0, 255]);
        let dest = create_test_target(&canvas, 4, 1);
        let mut effect = read_test_effect(&create_blur_effect());
        effect.blur_x = Some(0.0);
        effect.blur_y = Some(0.0);
        apply_blur_effect_to_canvas(&source.read().unwrap(), &dest.read().unwrap(), &effect);
        assert_eq!(read_test_pixel(&dest, 1, 0), [255, 0, 0, 255]);
        assert_eq!(read_test_pixel(&dest, 2, 0), [0, 0, 0, 0]);
    }
}

mod canvas_blur_effect_runner {
    use super::*;

    #[test]
    fn blurs_the_context_source_into_its_destination() {
        let canvas = create_test_canvas();
        let source =
            create_test_target_with_rect(&canvas, 16, 16, (0, 0, 8, 16), [255, 255, 255, 255]);
        let dest = create_test_target(&canvas, 16, 16);
        let effect = create_blur_effect();
        let mut pool = create_test_pool(&canvas);
        canvas_blur_effect_runner(
            &mut CanvasEffectContext {
                state: &canvas.state,
                source: &source,
                dest: &dest,
                pool: &mut pool,
            },
            &*effect.read().unwrap(),
        );
        let edge = read_test_pixel(&dest, 8, 8)[3];
        assert!(edge > 0 && edge < 255);
    }
}

mod register_canvas_blur_effect {
    use super::*;

    #[test]
    fn registers_the_default_runner_under_the_blur_kind() {
        let mut canvas = create_test_canvas();
        register_canvas_blur_effect(&mut canvas.state);
        let runner = get_canvas_effect_runner(&canvas.state, "BlurEffect").unwrap();
        assert_eq!(
            runner as usize,
            canvas_blur_effect_runner as *const () as usize
        );
    }
}
