use flight_effects::{EffectSourceMode, GradientGlowEffect, create_gradient_glow_effect};
use flight_effects_canvas::*;

use crate::support::*;

const BLUE: [u8; 4] = [0, 0, 255, 255];

// A ramp from transparent red at the faint end to opaque green at the rim.
fn red_to_green() -> GradientGlowEffect {
    let mut effect = read_test_effect(&create_gradient_glow_effect());
    effect.colors = vec![0xff0000, 0x00ff00];
    effect.alphas = vec![0.0, 1.0];
    effect.ratios = vec![0.0, 255.0];
    return effect;
}

fn glow(
    canvas: &TestCanvas,
    effect: &GradientGlowEffect,
) -> flight_entity::Ref<flight_scene2d_canvas::CanvasRenderTarget> {
    let source = create_test_target_with_rect(canvas, 32, 32, (8, 8, 16, 16), BLUE);
    let dest = create_test_target(canvas, 32, 32);
    let mut pool = create_test_pool(canvas);
    apply_gradient_glow_effect_to_canvas(
        &source.read().unwrap(),
        &dest.read().unwrap(),
        Some(&mut pool),
        effect,
    );
    assert!(pool.in_use.is_empty());
    return dest;
}

mod apply_gradient_glow_effect_to_canvas {
    use super::*;

    #[test]
    fn colors_the_falloff_from_the_ramp_under_the_source() {
        let canvas = create_test_canvas();
        let dest = glow(&canvas, &red_to_green());
        assert_eq!(read_test_pixel(&dest, 16, 16), BLUE);
        let rim = read_test_pixel(&dest, 7, 16);
        let fringe = read_test_pixel(&dest, 3, 16);
        // Nearer the rim the blurred alpha is higher, so the color sits further toward green.
        let greener =
            u32::from(rim[1]) * u32::from(fringe[0]) > u32::from(fringe[1]) * u32::from(rim[0]);
        assert!(greener && rim[3] > fringe[3], "{rim:?} {fringe:?}");
        assert!(fringe[0] > fringe[1], "{fringe:?}");
        assert_eq!(rim[2], 0);
    }

    #[test]
    fn keeps_only_the_glow_when_hidden() {
        let canvas = create_test_canvas();
        let mut effect = red_to_green();
        effect.source_mode = Some(EffectSourceMode::Hide);
        let dest = glow(&canvas, &effect);
        let center = read_test_pixel(&dest, 16, 16);
        assert!(center[1] > center[0] && center[2] == 0, "{center:?}");
    }

    #[test]
    fn borrows_from_the_source_host_without_a_pool() {
        let canvas = create_test_canvas();
        let source = create_test_target_with_rect(&canvas, 32, 32, (8, 8, 16, 16), BLUE);
        let dest = create_test_target(&canvas, 32, 32);
        apply_gradient_glow_effect_to_canvas(
            &source.read().unwrap(),
            &dest.read().unwrap(),
            None,
            &red_to_green(),
        );
        assert!(read_test_pixel(&dest, 7, 16)[1] > 0);
    }
}

mod canvas_gradient_glow_effect_runner {
    use super::*;

    #[test]
    fn glows_the_context_source() {
        let canvas = create_test_canvas();
        let source = create_test_target_with_rect(&canvas, 32, 32, (8, 8, 16, 16), BLUE);
        let dest = create_test_target(&canvas, 32, 32);
        let effect = create_gradient_glow_effect();
        {
            let mut guard = effect.write().unwrap();
            let template = red_to_green();
            (guard.colors, guard.alphas, guard.ratios) =
                (template.colors, template.alphas, template.ratios);
        }
        let mut pool = create_test_pool(&canvas);
        canvas_gradient_glow_effect_runner(
            &mut CanvasEffectContext {
                state: &canvas.state,
                source: &source,
                dest: &dest,
                pool: &mut pool,
            },
            &*effect.read().unwrap(),
        );
        assert!(read_test_pixel(&dest, 7, 16)[1] > 0);
    }
}

mod register_canvas_gradient_glow_effect {
    use super::*;

    #[test]
    fn registers_the_default_runner() {
        let mut canvas = create_test_canvas();
        register_canvas_gradient_glow_effect(&mut canvas.state);
        assert!(has_canvas_effect_runner(
            &canvas.state,
            "GradientGlowEffect"
        ));
    }
}
