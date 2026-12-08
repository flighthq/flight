use flight_effects::create_pixelate_effect;
use flight_effects_canvas::*;

use crate::support::*;

mod apply_pixelate_effect_to_canvas {
    use super::*;

    #[test]
    fn makes_hard_edged_blocks_of_the_block_size() {
        let canvas = create_test_canvas();
        let source = create_test_target_with_rect(&canvas, 8, 2, (0, 0, 4, 2), [255, 0, 0, 255]);
        let dest = create_test_target(&canvas, 8, 2);
        let mut pool = create_test_pool(&canvas);
        let mut effect = read_test_effect(&create_pixelate_effect());
        effect.size = Some(4.0);
        apply_pixelate_effect_to_canvas(
            &source.read().unwrap(),
            &dest.read().unwrap(),
            &mut pool,
            &effect,
        );
        for x in 0..4 {
            assert_test_channel_near(read_test_pixel(&dest, x, 1), [255, 0, 0, 255], 2);
        }
        for x in 4..8 {
            assert!(read_test_pixel(&dest, x, 0)[3] <= 2);
        }
        assert!(pool.in_use.is_empty());
        assert_eq!(pool.free.len(), 1);
    }
}

mod canvas_pixelate_effect_runner {
    use super::*;

    #[test]
    fn averages_each_block_into_one_color() {
        let canvas = create_test_canvas();
        let mut pixels = Vec::new();
        for x in 0..2 {
            pixels.extend(if x == 0 {
                [255, 0, 0, 255]
            } else {
                [0, 0, 255, 255]
            });
        }
        let source = create_test_target_with_pixels(&canvas, 2, 1, &pixels);
        let dest = create_test_target(&canvas, 2, 1);
        let effect = create_pixelate_effect();
        effect.write().unwrap().size = Some(2.0);
        let mut pool = create_test_pool(&canvas);
        canvas_pixelate_effect_runner(
            &mut CanvasEffectContext {
                state: &canvas.state,
                source: &source,
                dest: &dest,
                pool: &mut pool,
            },
            &*effect.read().unwrap(),
        );
        let left = read_test_pixel(&dest, 0, 0);
        assert_eq!(left, read_test_pixel(&dest, 1, 0));
        assert!(left[0] > 64 && left[2] > 64, "{left:?}");
    }
}

mod register_canvas_pixelate_effect {
    use super::*;

    #[test]
    fn registers_the_default_runner() {
        let mut canvas = create_test_canvas();
        register_canvas_pixelate_effect(&mut canvas.state);
        assert!(has_canvas_effect_runner(&canvas.state, "PixelateEffect"));
    }
}
