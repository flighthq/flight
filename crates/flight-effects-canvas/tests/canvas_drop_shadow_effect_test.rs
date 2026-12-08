use flight_effects::{DropShadowEffect, EffectSourceMode, create_drop_shadow_effect};
use flight_effects_canvas::*;

use crate::support::*;

const RED: [u8; 4] = [255, 0, 0, 255];

// A red 4x4 square at (4, 4) on a transparent 16x16 target, shadowed by `effect` with a pool.
fn shadow(
    canvas: &TestCanvas,
    effect: &DropShadowEffect,
) -> (
    flight_entity::Ref<flight_scene2d_canvas::CanvasRenderTarget>,
    flight_scene2d_canvas::CanvasRenderTargetPool,
) {
    let source = create_test_target_with_rect(canvas, 16, 16, (4, 4, 4, 4), RED);
    let dest = create_test_target_filled(canvas, 16, 16, [0, 0, 255, 255]);
    let mut pool = create_test_pool(canvas);
    apply_drop_shadow_effect_to_canvas(
        &source.read().unwrap(),
        &dest.read().unwrap(),
        Some(&mut pool),
        effect,
    );
    return (dest, pool);
}

fn hard_shadow() -> DropShadowEffect {
    let mut effect = read_test_effect(&create_drop_shadow_effect());
    effect.angle = Some(0.0);
    effect.distance = Some(4.0);
    effect.blur_x = Some(0.0);
    effect.blur_y = Some(0.0);
    return effect;
}

mod apply_drop_shadow_effect_to_canvas {
    use super::*;

    #[test]
    fn draws_an_offset_shadow_under_the_source_through_css() {
        let canvas = create_test_canvas();
        let effect = hard_shadow();
        assert!(compute_drop_shadow_effect_css(&effect).is_some());
        let (dest, _) = shadow(&canvas, &effect);
        assert_eq!(read_test_pixel(&dest, 5, 5), RED);
        assert_eq!(read_test_pixel(&dest, 10, 5), [0, 0, 0, 255]);
        assert_eq!(read_test_pixel(&dest, 1, 1)[3], 0);
    }

    #[test]
    fn hides_the_source_and_keeps_the_shadow() {
        let canvas = create_test_canvas();
        let mut effect = hard_shadow();
        effect.source_mode = Some(EffectSourceMode::Hide);
        let (dest, pool) = shadow(&canvas, &effect);
        assert_eq!(read_test_pixel(&dest, 5, 5)[3], 0);
        assert_eq!(read_test_pixel(&dest, 10, 5), [0, 0, 0, 255]);
        assert!(pool.in_use.is_empty());
        assert_eq!(pool.free.len(), 2);
    }

    #[test]
    fn knocks_the_source_out_of_the_shadow() {
        let canvas = create_test_canvas();
        let mut effect = hard_shadow();
        effect.source_mode = Some(EffectSourceMode::Knockout);
        effect.distance = Some(2.0);
        let (dest, _) = shadow(&canvas, &effect);
        // The shadow overlaps the source at x 6..8; knockout clears the overlap.
        assert_eq!(read_test_pixel(&dest, 6, 5)[3], 0);
        assert_eq!(read_test_pixel(&dest, 9, 5), [0, 0, 0, 255]);
    }

    #[test]
    fn stacks_a_shadow_pass_per_whole_unit_of_strength() {
        let canvas = create_test_canvas();
        let mut effect = hard_shadow();
        effect.source_mode = Some(EffectSourceMode::Hide);
        effect.alpha = Some(0.5);
        let (single, _) = shadow(&canvas, &effect);
        effect.strength = Some(2.0);
        let (double, _) = shadow(&canvas, &effect);
        assert_test_channel_near(read_test_pixel(&single, 10, 5), [0, 0, 0, 128], 1);
        assert_test_channel_near(read_test_pixel(&double, 10, 5), [0, 0, 0, 191], 2);
    }

    #[test]
    fn borrows_from_the_source_host_without_a_pool() {
        let canvas = create_test_canvas();
        let mut effect = hard_shadow();
        effect.source_mode = Some(EffectSourceMode::Hide);
        let source = create_test_target_with_rect(&canvas, 16, 16, (4, 4, 4, 4), RED);
        let dest = create_test_target(&canvas, 16, 16);
        apply_drop_shadow_effect_to_canvas(
            &source.read().unwrap(),
            &dest.read().unwrap(),
            None,
            &effect,
        );
        assert_eq!(read_test_pixel(&dest, 10, 5), [0, 0, 0, 255]);
    }
}

mod canvas_drop_shadow_effect_runner {
    use super::*;

    #[test]
    fn shadows_the_context_source() {
        let canvas = create_test_canvas();
        let source = create_test_target_with_rect(&canvas, 16, 16, (4, 4, 4, 4), RED);
        let dest = create_test_target(&canvas, 16, 16);
        let effect = create_drop_shadow_effect();
        let mut pool = create_test_pool(&canvas);
        canvas_drop_shadow_effect_runner(
            &mut CanvasEffectContext {
                state: &canvas.state,
                source: &source,
                dest: &dest,
                pool: &mut pool,
            },
            &*effect.read().unwrap(),
        );
        assert_eq!(read_test_pixel(&dest, 5, 5), RED);
        let shadow = read_test_pixel(&dest, 9, 9);
        assert!(shadow[3] > 0 && shadow[0] == 0, "{shadow:?}");
    }
}

mod register_canvas_drop_shadow_effect {
    use super::*;

    #[test]
    fn registers_the_default_runner() {
        let mut canvas = create_test_canvas();
        register_canvas_drop_shadow_effect(&mut canvas.state);
        assert!(has_canvas_effect_runner(&canvas.state, "DropShadowEffect"));
    }
}
