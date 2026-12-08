use flight_effects::{
    BevelType, EffectSourceMode, GradientBevelEffect, create_gradient_bevel_effect,
};
use flight_effects_canvas::*;

use crate::support::*;

const GRAY: [u8; 4] = [128, 128, 128, 255];

// Black through a transparent midpoint to white: the shadow side reads the dark half, the highlight
// side the light half, and a pixel neither side reaches lands on the transparent midpoint.
fn black_to_white() -> GradientBevelEffect {
    let mut effect = read_test_effect(&create_gradient_bevel_effect());
    effect.colors = vec![0x000000, 0x808080, 0xffffff];
    effect.alphas = vec![1.0, 0.0, 1.0];
    effect.ratios = vec![0.0, 128.0, 255.0];
    return effect;
}

fn bevel(
    canvas: &TestCanvas,
    effect: &GradientBevelEffect,
) -> flight_entity::Ref<flight_scene2d_canvas::CanvasRenderTarget> {
    let source = create_test_target_with_rect(canvas, 32, 32, (8, 8, 16, 16), GRAY);
    let dest = create_test_target(canvas, 32, 32);
    let mut pool = create_test_pool(canvas);
    apply_gradient_bevel_effect_to_canvas(
        &source.read().unwrap(),
        &dest.read().unwrap(),
        Some(&mut pool),
        effect,
    );
    assert!(pool.in_use.is_empty());
    assert_eq!(pool.free.len(), 6);
    return dest;
}

mod apply_gradient_bevel_effect_to_canvas {
    use super::*;

    #[test]
    fn reads_opposite_halves_of_the_ramp_on_each_side() {
        let canvas = create_test_canvas();
        let dest = bevel(&canvas, &black_to_white());
        let lit = read_test_pixel(&dest, 9, 9);
        let shaded = read_test_pixel(&dest, 22, 22);
        assert!(lit[0] > 160 && shaded[0] < 96, "{lit:?} {shaded:?}");
        assert_test_channel_near(read_test_pixel(&dest, 16, 16), GRAY, 24);
        assert_eq!(read_test_pixel(&dest, 4, 4)[3], 0);
    }

    #[test]
    fn clips_by_bevel_type_and_hides_the_source() {
        let canvas = create_test_canvas();
        let mut effect = black_to_white();
        effect.bevel_type = Some(BevelType::Outer);
        let outer = bevel(&canvas, &effect);
        assert!(read_test_pixel(&outer, 4, 4)[3] > 0);
        assert_eq!(read_test_pixel(&outer, 16, 16), GRAY);
        effect.bevel_type = Some(BevelType::Inner);
        effect.source_mode = Some(EffectSourceMode::Hide);
        let hidden = bevel(&canvas, &effect);
        assert!(read_test_pixel(&hidden, 9, 9)[0] > 160);
        assert_eq!(read_test_pixel(&hidden, 4, 4)[3], 0);
    }

    #[test]
    fn borrows_from_the_source_host_without_a_pool() {
        let canvas = create_test_canvas();
        let source = create_test_target_with_rect(&canvas, 32, 32, (8, 8, 16, 16), GRAY);
        let dest = create_test_target(&canvas, 32, 32);
        apply_gradient_bevel_effect_to_canvas(
            &source.read().unwrap(),
            &dest.read().unwrap(),
            None,
            &black_to_white(),
        );
        assert!(read_test_pixel(&dest, 9, 9)[0] > 160);
    }
}

mod canvas_gradient_bevel_effect_runner {
    use super::*;

    #[test]
    fn bevels_the_context_source() {
        let canvas = create_test_canvas();
        let source = create_test_target_with_rect(&canvas, 32, 32, (8, 8, 16, 16), GRAY);
        let dest = create_test_target(&canvas, 32, 32);
        let effect = create_gradient_bevel_effect();
        {
            let mut guard = effect.write().unwrap();
            let template = black_to_white();
            (guard.colors, guard.alphas, guard.ratios) =
                (template.colors, template.alphas, template.ratios);
        }
        let mut pool = create_test_pool(&canvas);
        canvas_gradient_bevel_effect_runner(
            &mut CanvasEffectContext {
                state: &canvas.state,
                source: &source,
                dest: &dest,
                pool: &mut pool,
            },
            &*effect.read().unwrap(),
        );
        assert!(read_test_pixel(&dest, 9, 9)[0] > read_test_pixel(&dest, 22, 22)[0]);
    }
}

mod register_canvas_gradient_bevel_effect {
    use super::*;

    #[test]
    fn registers_the_default_runner() {
        let mut canvas = create_test_canvas();
        register_canvas_gradient_bevel_effect(&mut canvas.state);
        assert!(has_canvas_effect_runner(
            &canvas.state,
            "GradientBevelEffect"
        ));
    }
}
