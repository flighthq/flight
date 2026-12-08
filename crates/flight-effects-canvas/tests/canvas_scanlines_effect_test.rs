use flight_effects::create_scanlines_effect;
use flight_effects_canvas::*;

use crate::support::*;

const WHITE: [u8; 4] = [255, 255, 255, 255];

mod apply_scanlines_effect_to_canvas {
    use super::*;

    #[test]
    fn darkens_evenly_spaced_rows_by_the_intensity() {
        let canvas = create_test_canvas();
        let source = create_test_target_filled(&canvas, 2, 4, WHITE);
        let dest = create_test_target(&canvas, 2, 4);
        let mut effect = read_test_effect(&create_scanlines_effect());
        effect.count = Some(2.0);
        effect.intensity = Some(0.5);
        apply_scanlines_effect_to_canvas(&source.read().unwrap(), &dest.read().unwrap(), &effect);
        assert_eq!(read_test_pixel(&dest, 0, 0), [128, 128, 128, 255]);
        assert_eq!(read_test_pixel(&dest, 1, 1), WHITE);
        assert_eq!(read_test_pixel(&dest, 0, 2), [128, 128, 128, 255]);
        assert_eq!(read_test_pixel(&dest, 1, 3), WHITE);
    }

    #[test]
    fn leaves_the_scene_alone_at_zero_intensity() {
        let canvas = create_test_canvas();
        let source = create_test_target_filled(&canvas, 2, 4, WHITE);
        let dest = create_test_target(&canvas, 2, 4);
        let mut effect = read_test_effect(&create_scanlines_effect());
        effect.intensity = Some(0.0);
        apply_scanlines_effect_to_canvas(&source.read().unwrap(), &dest.read().unwrap(), &effect);
        assert!(
            read_test_pixels(&dest)
                .chunks(4)
                .all(|pixel| pixel == WHITE)
        );
    }
}

mod canvas_scanlines_effect_runner {
    use super::*;

    #[test]
    fn lines_the_context_source() {
        let canvas = create_test_canvas();
        let source = create_test_target_filled(&canvas, 2, 4, WHITE);
        let dest = create_test_target(&canvas, 2, 4);
        let effect = create_scanlines_effect();
        effect.write().unwrap().count = Some(2.0);
        let mut pool = create_test_pool(&canvas);
        canvas_scanlines_effect_runner(
            &mut CanvasEffectContext {
                state: &canvas.state,
                source: &source,
                dest: &dest,
                pool: &mut pool,
            },
            &*effect.read().unwrap(),
        );
        assert!(read_test_pixel(&dest, 0, 0)[0] < 255);
        assert_eq!(read_test_pixel(&dest, 0, 1), WHITE);
    }
}

mod register_canvas_scanlines_effect {
    use super::*;

    #[test]
    fn registers_the_default_runner() {
        let mut canvas = create_test_canvas();
        register_canvas_scanlines_effect(&mut canvas.state);
        assert!(has_canvas_effect_runner(&canvas.state, "ScanlinesEffect"));
    }
}
