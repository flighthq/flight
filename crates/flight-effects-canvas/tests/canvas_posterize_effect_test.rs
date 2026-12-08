use flight_effects::create_posterize_effect;
use flight_effects_canvas::*;

use crate::support::*;

fn posterize_bytes(levels: Option<f32>, rgba: [u8; 4]) -> [u8; 4] {
    let canvas = create_test_canvas();
    let source = create_test_target_filled(&canvas, 1, 1, rgba);
    let dest = create_test_target(&canvas, 1, 1);
    let mut effect = read_test_effect(&create_posterize_effect());
    effect.levels = levels;
    apply_posterize_effect_to_canvas(&source.read().unwrap(), &dest.read().unwrap(), &effect);
    return read_test_pixel(&dest, 0, 0);
}

// The shader's expression in the float domain, rounded once.
fn shader_level(byte: u8, levels: f64) -> u8 {
    let value = f64::from(byte) / 255.0;
    return (((value * levels).floor() / (levels - 1.0)).clamp(0.0, 1.0) * 255.0).round() as u8;
}

mod apply_posterize_effect_to_canvas {
    use super::*;

    #[test]
    fn quantises_each_channel_to_the_shader_levels() {
        for rgb in [[0_u8, 37, 64], [127, 128, 191], [200, 254, 255]] {
            let actual = posterize_bytes(Some(4.0), [rgb[0], rgb[1], rgb[2], 255]);
            let expected = rgb.map(|byte| shader_level(byte, 4.0));
            assert_eq!(&actual[..3], &expected[..], "{rgb:?}");
        }
    }

    #[test]
    fn leaves_alpha_untouched() {
        assert_eq!(posterize_bytes(Some(4.0), [255, 255, 255, 255])[3], 255);
    }

    #[test]
    fn clamps_levels_to_at_least_two() {
        assert_eq!(
            posterize_bytes(Some(0.0), [200, 50, 0, 255]),
            [255, 0, 0, 255]
        );
    }

    #[test]
    fn defaults_to_eight_levels() {
        let actual = posterize_bytes(None, [100, 150, 30, 255]);
        let expected = [100_u8, 150, 30].map(|byte| shader_level(byte, 8.0));
        assert_eq!(&actual[..3], &expected[..]);
    }
}

mod canvas_posterize_effect_runner {
    use super::*;

    #[test]
    fn routes_the_context_through_to_the_pass() {
        let canvas = create_test_canvas();
        let source = create_test_target_filled(&canvas, 1, 1, [200, 100, 40, 255]);
        let dest = create_test_target(&canvas, 1, 1);
        let effect = create_posterize_effect();
        effect.write().unwrap().levels = Some(2.0);
        let mut pool = create_test_pool(&canvas);
        canvas_posterize_effect_runner(
            &mut CanvasEffectContext {
                state: &canvas.state,
                source: &source,
                dest: &dest,
                pool: &mut pool,
            },
            &*effect.read().unwrap(),
        );
        assert_eq!(read_test_pixel(&dest, 0, 0), [255, 0, 0, 255]);
    }
}

mod register_canvas_posterize_effect {
    use super::*;

    #[test]
    fn makes_the_runner_resolvable_for_the_posterize_kind() {
        let mut canvas = create_test_canvas();
        register_canvas_posterize_effect(&mut canvas.state);
        assert!(has_canvas_effect_runner(&canvas.state, "PosterizeEffect"));
    }
}
