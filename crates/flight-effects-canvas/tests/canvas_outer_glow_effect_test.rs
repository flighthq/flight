use flight_effects::{EffectSourceMode, OuterGlowEffect, create_outer_glow_effect};
use flight_effects_canvas::*;

use crate::support::*;

const BLUE: [u8; 4] = [0, 0, 255, 255];

fn glow(
    canvas: &TestCanvas,
    effect: &OuterGlowEffect,
) -> flight_entity::Ref<flight_scene2d_canvas::CanvasRenderTarget> {
    let source = create_test_target_with_rect(canvas, 16, 16, (6, 6, 4, 4), BLUE);
    let dest = create_test_target(canvas, 16, 16);
    let mut pool = create_test_pool(canvas);
    apply_outer_glow_effect_to_canvas(
        &source.read().unwrap(),
        &dest.read().unwrap(),
        Some(&mut pool),
        effect,
    );
    assert!(pool.in_use.is_empty());
    return dest;
}

mod apply_outer_glow_effect_to_canvas {
    use super::*;

    #[test]
    fn glows_around_the_source_through_css() {
        let canvas = create_test_canvas();
        let dest = glow(&canvas, &read_test_effect(&create_outer_glow_effect()));
        assert_eq!(read_test_pixel(&dest, 7, 7), BLUE);
        let around = read_test_pixel(&dest, 4, 7);
        assert!(
            around[0] > 0 && around[3] > 0 && around[2] == 0,
            "{around:?}"
        );
    }

    #[test]
    fn hides_or_knocks_out_the_source_explicitly() {
        let canvas = create_test_canvas();
        let mut effect = read_test_effect(&create_outer_glow_effect());
        effect.source_mode = Some(EffectSourceMode::Hide);
        let hidden = glow(&canvas, &effect);
        let center = read_test_pixel(&hidden, 7, 7);
        assert!(center[0] > 0 && center[2] == 0, "{center:?}");
        assert!(read_test_pixel(&hidden, 4, 7)[3] > 0);
        effect.source_mode = Some(EffectSourceMode::Knockout);
        let knocked = glow(&canvas, &effect);
        assert_eq!(read_test_pixel(&knocked, 7, 7)[3], 0);
        assert!(read_test_pixel(&knocked, 4, 7)[3] > 0);
    }
}

mod canvas_outer_glow_effect_runner {
    use super::*;

    #[test]
    fn glows_the_context_source() {
        let canvas = create_test_canvas();
        let source = create_test_target_with_rect(&canvas, 16, 16, (6, 6, 4, 4), BLUE);
        let dest = create_test_target(&canvas, 16, 16);
        let effect = create_outer_glow_effect();
        let mut pool = create_test_pool(&canvas);
        canvas_outer_glow_effect_runner(
            &mut CanvasEffectContext {
                state: &canvas.state,
                source: &source,
                dest: &dest,
                pool: &mut pool,
            },
            &*effect.read().unwrap(),
        );
        assert!(read_test_pixel(&dest, 4, 7)[0] > 0);
    }
}

mod register_canvas_outer_glow_effect {
    use super::*;

    #[test]
    fn registers_the_default_runner() {
        let mut canvas = create_test_canvas();
        register_canvas_outer_glow_effect(&mut canvas.state);
        assert!(has_canvas_effect_runner(&canvas.state, "OuterGlowEffect"));
    }
}
