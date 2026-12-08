use flight_effects::{InnerEffectSourceMode, InnerShadowEffect, create_inner_shadow_effect};
use flight_effects_canvas::*;

use crate::support::*;

const WHITE: [u8; 4] = [255, 255, 255, 255];

fn shadow(
    canvas: &TestCanvas,
    effect: &InnerShadowEffect,
) -> flight_entity::Ref<flight_scene2d_canvas::CanvasRenderTarget> {
    let source = create_test_target_with_rect(canvas, 32, 32, (4, 4, 24, 24), WHITE);
    let dest = create_test_target(canvas, 32, 32);
    let mut pool = create_test_pool(canvas);
    apply_inner_shadow_effect_to_canvas(
        &source.read().unwrap(),
        &dest.read().unwrap(),
        Some(&mut pool),
        effect,
    );
    assert!(pool.in_use.is_empty());
    assert_eq!(pool.free.len(), 3);
    return dest;
}

fn rightward() -> InnerShadowEffect {
    let mut effect = read_test_effect(&create_inner_shadow_effect());
    effect.angle = Some(0.0);
    effect.distance = Some(4.0);
    return effect;
}

mod apply_inner_shadow_effect_to_canvas {
    use super::*;

    #[test]
    fn darkens_the_inside_edge_the_light_comes_from() {
        let canvas = create_test_canvas();
        let dest = shadow(&canvas, &rightward());
        let left = read_test_pixel(&dest, 5, 16);
        let right = read_test_pixel(&dest, 26, 16);
        assert!(left[0] < right[0], "{left:?} {right:?}");
        assert_eq!(left[3], 255);
        assert_eq!(read_test_pixel(&dest, 2, 16)[3], 0);
    }

    #[test]
    fn converts_the_angle_from_degrees() {
        let canvas = create_test_canvas();
        let mut effect = rightward();
        effect.angle = Some(90.0);
        let dest = shadow(&canvas, &effect);
        assert!(read_test_pixel(&dest, 16, 5)[0] < read_test_pixel(&dest, 16, 26)[0]);
        // Straight down leaves the left and right edges alike, up to the host blur's pixel bias.
        let left = read_test_pixel(&dest, 5, 16)[0];
        let right = read_test_pixel(&dest, 26, 16)[0];
        assert!(left.abs_diff(right) <= 8, "{left} {right}");
    }

    #[test]
    fn keeps_only_the_shadow_when_hidden() {
        let canvas = create_test_canvas();
        let mut effect = rightward();
        effect.source_mode = Some(InnerEffectSourceMode::Hide);
        let dest = shadow(&canvas, &effect);
        let left = read_test_pixel(&dest, 5, 16);
        assert!(left[3] > 0 && left[0] == 0, "{left:?}");
        assert!(read_test_pixel(&dest, 26, 16)[3] < left[3]);
    }

    #[test]
    fn stacks_a_shadow_pass_per_whole_unit_of_strength() {
        let canvas = create_test_canvas();
        let mut effect = rightward();
        effect.source_mode = Some(InnerEffectSourceMode::Hide);
        let one = read_test_pixel(&shadow(&canvas, &effect), 6, 16)[3];
        effect.strength = Some(3.0);
        let three = read_test_pixel(&shadow(&canvas, &effect), 6, 16)[3];
        assert!(one > 0 && one < three, "{one} {three}");
    }

    #[test]
    fn borrows_from_the_source_host_without_a_pool() {
        let canvas = create_test_canvas();
        let source = create_test_target_with_rect(&canvas, 32, 32, (4, 4, 24, 24), WHITE);
        let dest = create_test_target(&canvas, 32, 32);
        apply_inner_shadow_effect_to_canvas(
            &source.read().unwrap(),
            &dest.read().unwrap(),
            None,
            &rightward(),
        );
        assert!(read_test_pixel(&dest, 5, 16)[0] < 255);
    }
}

mod canvas_inner_shadow_effect_runner {
    use super::*;

    #[test]
    fn shadows_the_context_source() {
        let canvas = create_test_canvas();
        let source = create_test_target_with_rect(&canvas, 32, 32, (4, 4, 24, 24), WHITE);
        let dest = create_test_target(&canvas, 32, 32);
        let effect = create_inner_shadow_effect();
        let mut pool = create_test_pool(&canvas);
        canvas_inner_shadow_effect_runner(
            &mut CanvasEffectContext {
                state: &canvas.state,
                source: &source,
                dest: &dest,
                pool: &mut pool,
            },
            &*effect.read().unwrap(),
        );
        assert!(read_test_pixel(&dest, 5, 5)[0] < read_test_pixel(&dest, 26, 26)[0]);
    }
}

mod register_canvas_inner_shadow_effect {
    use super::*;

    #[test]
    fn registers_the_default_runner() {
        let mut canvas = create_test_canvas();
        register_canvas_inner_shadow_effect(&mut canvas.state);
        assert!(has_canvas_effect_runner(&canvas.state, "InnerShadowEffect"));
    }
}
