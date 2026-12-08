use flight_effects::{BloomEffect, create_bloom_effect};
use flight_effects_canvas::*;

use crate::support::*;

// Column 0 is bright (luminance 0.86), column 1 is a yellow with a dim blue channel (0.93), and
// column 2 is dim (0.20).
fn bloom(effect: &BloomEffect, width: u32) -> Vec<[u8; 4]> {
    let canvas = create_test_canvas();
    let mut pixels = Vec::new();
    pixels.extend([220, 220, 220, 255]);
    pixels.extend([255, 255, 92, 255]);
    pixels.extend([50, 50, 50, 255]);
    pixels.resize((width * 4) as usize, 0);
    let source = create_test_target_with_pixels(&canvas, width, 1, &pixels);
    let dest = create_test_target(&canvas, width, 1);
    let mut pool = create_test_pool(&canvas);
    apply_bloom_effect_to_canvas(
        &source.read().unwrap(),
        &dest.read().unwrap(),
        &mut pool,
        effect,
    );
    assert!(pool.in_use.is_empty());
    assert_eq!(pool.free.len(), 2);
    return (0..width).map(|x| read_test_pixel(&dest, x, 0)).collect();
}

fn unblurred(intensity: f32) -> BloomEffect {
    let mut effect = read_test_effect(&create_bloom_effect());
    effect.radius = Some(0.0);
    effect.intensity = Some(intensity);
    return effect;
}

mod apply_bloom_effect_to_canvas {
    use super::*;

    #[test]
    fn adds_back_only_pixels_whose_luminance_clears_the_threshold() {
        let pixels = bloom(&unblurred(0.1), 3);
        assert_eq!(pixels[0], [242, 242, 242, 255]);
        // The gate is luminance, so the dim blue channel of a bright color blooms too.
        assert_eq!(pixels[1], [255, 255, 101, 255]);
        assert_eq!(pixels[2], [50, 50, 50, 255]);
    }

    #[test]
    fn expresses_an_intensity_above_one() {
        let one = bloom(&unblurred(1.0), 3)[1][2];
        let more = bloom(&unblurred(1.4), 3)[1][2];
        assert_eq!((one, more), (184, 221));
    }

    #[test]
    fn spreads_the_bright_branch_with_the_blur_radius() {
        let mut effect = unblurred(1.0);
        effect.radius = Some(2.0);
        let pixels = bloom(&effect, 6);
        assert!(pixels[2][0] > 50, "{:?}", pixels[2]);
        assert_eq!(pixels[3][3], 0);
    }
}

mod canvas_bloom_effect_runner {
    use super::*;

    #[test]
    fn blooms_the_context_source() {
        let canvas = create_test_canvas();
        let source = create_test_target_filled(&canvas, 1, 1, [220, 220, 220, 255]);
        let dest = create_test_target(&canvas, 1, 1);
        let effect = create_bloom_effect();
        {
            let mut guard = effect.write().unwrap();
            guard.radius = Some(0.0);
            guard.intensity = Some(0.1);
        }
        let mut pool = create_test_pool(&canvas);
        canvas_bloom_effect_runner(
            &mut CanvasEffectContext {
                state: &canvas.state,
                source: &source,
                dest: &dest,
                pool: &mut pool,
            },
            &*effect.read().unwrap(),
        );
        assert_eq!(read_test_pixel(&dest, 0, 0), [242, 242, 242, 255]);
    }
}

mod register_canvas_bloom_effect {
    use super::*;

    #[test]
    fn registers_the_default_runner() {
        let mut canvas = create_test_canvas();
        register_canvas_bloom_effect(&mut canvas.state);
        assert!(has_canvas_effect_runner(&canvas.state, "BloomEffect"));
    }
}
