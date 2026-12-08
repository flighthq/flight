use flight_effects::{InnerEffectSourceMode, InnerGlowEffect, create_inner_glow_effect};
use flight_effects_canvas::*;

use crate::support::*;

const RED: [u8; 4] = [255, 0, 0, 255];

fn glow(
    canvas: &TestCanvas,
    effect: &InnerGlowEffect,
) -> flight_entity::Ref<flight_scene2d_canvas::CanvasRenderTarget> {
    let source = create_test_target_with_rect(canvas, 32, 32, (4, 4, 24, 24), RED);
    let dest = create_test_target(canvas, 32, 32);
    let mut pool = create_test_pool(canvas);
    apply_inner_glow_effect_to_canvas(
        &source.read().unwrap(),
        &dest.read().unwrap(),
        Some(&mut pool),
        effect,
    );
    assert!(pool.in_use.is_empty());
    assert_eq!(pool.free.len(), 2);
    return dest;
}

mod apply_inner_glow_effect_to_canvas {
    use super::*;

    #[test]
    fn lights_the_inside_edge_and_nothing_outside() {
        let canvas = create_test_canvas();
        let dest = glow(&canvas, &read_test_effect(&create_inner_glow_effect()));
        let edge = read_test_pixel(&dest, 4, 16);
        let center = read_test_pixel(&dest, 16, 16);
        assert_eq!(edge[0], 255);
        assert!(edge[1] > center[1] + 32, "{center:?} {edge:?}");
        assert_eq!(read_test_pixel(&dest, 2, 16)[3], 0);
    }

    #[test]
    fn keeps_only_the_glow_when_hidden() {
        let canvas = create_test_canvas();
        let mut effect = read_test_effect(&create_inner_glow_effect());
        effect.source_mode = Some(InnerEffectSourceMode::Hide);
        let dest = glow(&canvas, &effect);
        let edge = read_test_pixel(&dest, 4, 16);
        assert!(edge[0] == edge[1] && edge[3] > 0, "{edge:?}");
        assert!(read_test_pixel(&dest, 16, 16)[3] < edge[3]);
    }

    #[test]
    fn stacks_a_glow_pass_per_whole_unit_of_strength() {
        let canvas = create_test_canvas();
        let mut effect = read_test_effect(&create_inner_glow_effect());
        effect.source_mode = Some(InnerEffectSourceMode::Hide);
        effect.strength = Some(0.5);
        let half = read_test_pixel(&glow(&canvas, &effect), 5, 16)[3];
        effect.strength = Some(1.0);
        let one = read_test_pixel(&glow(&canvas, &effect), 5, 16)[3];
        effect.strength = Some(2.0);
        let two = read_test_pixel(&glow(&canvas, &effect), 5, 16)[3];
        assert!(half > 0 && half < one && one < two, "{half} {one} {two}");
    }

    #[test]
    fn borrows_from_the_source_host_without_a_pool() {
        let canvas = create_test_canvas();
        let source = create_test_target_with_rect(&canvas, 32, 32, (4, 4, 24, 24), RED);
        let dest = create_test_target(&canvas, 32, 32);
        let effect = read_test_effect(&create_inner_glow_effect());
        apply_inner_glow_effect_to_canvas(
            &source.read().unwrap(),
            &dest.read().unwrap(),
            None,
            &effect,
        );
        assert!(read_test_pixel(&dest, 4, 16)[1] > read_test_pixel(&dest, 16, 16)[1] + 32);
    }
}

mod canvas_inner_glow_effect_runner {
    use super::*;

    #[test]
    fn glows_the_context_source() {
        let canvas = create_test_canvas();
        let source = create_test_target_with_rect(&canvas, 32, 32, (4, 4, 24, 24), RED);
        let dest = create_test_target(&canvas, 32, 32);
        let effect = create_inner_glow_effect();
        let mut pool = create_test_pool(&canvas);
        canvas_inner_glow_effect_runner(
            &mut CanvasEffectContext {
                state: &canvas.state,
                source: &source,
                dest: &dest,
                pool: &mut pool,
            },
            &*effect.read().unwrap(),
        );
        assert!(read_test_pixel(&dest, 4, 16)[1] > read_test_pixel(&dest, 16, 16)[1] + 32);
    }
}

mod register_canvas_inner_glow_effect {
    use super::*;

    #[test]
    fn registers_the_default_runner() {
        let mut canvas = create_test_canvas();
        register_canvas_inner_glow_effect(&mut canvas.state);
        assert!(has_canvas_effect_runner(&canvas.state, "InnerGlowEffect"));
    }
}
