use flight_effects::{BevelEffect, BevelType, EffectSourceMode, create_bevel_effect};
use flight_effects_canvas::*;

use crate::support::*;

const GRAY: [u8; 4] = [128, 128, 128, 255];

fn bevel(
    canvas: &TestCanvas,
    effect: &BevelEffect,
) -> flight_entity::Ref<flight_scene2d_canvas::CanvasRenderTarget> {
    let source = create_test_target_with_rect(canvas, 32, 32, (8, 8, 16, 16), GRAY);
    let dest = create_test_target(canvas, 32, 32);
    let mut pool = create_test_pool(canvas);
    apply_bevel_effect_to_canvas(
        &source.read().unwrap(),
        &dest.read().unwrap(),
        Some(&mut pool),
        effect,
    );
    assert!(pool.in_use.is_empty());
    assert_eq!(pool.free.len(), 6);
    return dest;
}

mod apply_bevel_effect_to_canvas {
    use super::*;

    #[test]
    fn lights_the_edge_facing_the_light_and_shades_the_other() {
        let canvas = create_test_canvas();
        let dest = bevel(&canvas, &read_test_effect(&create_bevel_effect()));
        let lit = read_test_pixel(&dest, 9, 9);
        let shaded = read_test_pixel(&dest, 22, 22);
        assert!(lit[0] > 160 && lit[0] == lit[2], "{lit:?}");
        assert!(shaded[0] < 96, "{shaded:?}");
        // Both tints reach the center only faintly, where the two offset copies all but cancel.
        assert_test_channel_near(read_test_pixel(&dest, 16, 16), GRAY, 24);
        assert_eq!(read_test_pixel(&dest, 4, 4)[3], 0);
    }

    #[test]
    fn tints_with_the_packed_highlight_and_shadow_colors() {
        let canvas = create_test_canvas();
        let mut effect = read_test_effect(&create_bevel_effect());
        effect.highlight_color = Some(0xff0000ff);
        effect.shadow_color = Some(0x0000ffff);
        let dest = bevel(&canvas, &effect);
        let lit = read_test_pixel(&dest, 9, 9);
        let shaded = read_test_pixel(&dest, 22, 22);
        assert!(lit[0] > lit[1] + 64 && lit[0] > lit[2] + 64, "{lit:?}");
        assert!(
            shaded[2] > shaded[0] + 64 && shaded[2] > shaded[1] + 64,
            "{shaded:?}"
        );
    }

    #[test]
    fn clips_the_band_by_bevel_type() {
        let canvas = create_test_canvas();
        let mut effect = read_test_effect(&create_bevel_effect());
        effect.bevel_type = Some(BevelType::Outer);
        let outer = bevel(&canvas, &effect);
        assert!(read_test_pixel(&outer, 6, 6)[3] > 0);
        assert_eq!(read_test_pixel(&outer, 9, 9), GRAY);
        effect.bevel_type = Some(BevelType::Full);
        let full = bevel(&canvas, &effect);
        assert!(read_test_pixel(&full, 6, 6)[3] > 0);
        assert!(read_test_pixel(&full, 9, 9)[0] > 160);
    }

    #[test]
    fn drops_the_source_when_hidden() {
        let canvas = create_test_canvas();
        let mut effect = read_test_effect(&create_bevel_effect());
        effect.source_mode = Some(EffectSourceMode::Hide);
        let dest = bevel(&canvas, &effect);
        let (center, edge) = (
            read_test_pixel(&dest, 16, 16)[3],
            read_test_pixel(&dest, 9, 9)[3],
        );
        assert!(center < edge, "{center} {edge}");
    }

    #[test]
    fn borrows_from_the_source_host_without_a_pool() {
        let canvas = create_test_canvas();
        let source = create_test_target_with_rect(&canvas, 32, 32, (8, 8, 16, 16), GRAY);
        let dest = create_test_target(&canvas, 32, 32);
        let effect = read_test_effect(&create_bevel_effect());
        apply_bevel_effect_to_canvas(
            &source.read().unwrap(),
            &dest.read().unwrap(),
            None,
            &effect,
        );
        assert!(read_test_pixel(&dest, 9, 9)[0] > 160);
    }
}

mod canvas_bevel_effect_runner {
    use super::*;

    #[test]
    fn bevels_the_context_source() {
        let canvas = create_test_canvas();
        let source = create_test_target_with_rect(&canvas, 32, 32, (8, 8, 16, 16), GRAY);
        let dest = create_test_target(&canvas, 32, 32);
        let effect = create_bevel_effect();
        let mut pool = create_test_pool(&canvas);
        canvas_bevel_effect_runner(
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

mod clip_canvas_bevel_band {
    use super::*;

    fn clipped(bevel_type: Option<BevelType>) -> (u8, u8) {
        let canvas = create_test_canvas();
        let source = create_test_target_with_rect(&canvas, 2, 1, (0, 0, 1, 1), GRAY);
        let band = create_test_target_filled(&canvas, 2, 1, [255, 0, 0, 255]);
        clip_canvas_bevel_band(&band.read().unwrap(), &source.read().unwrap(), bevel_type);
        return (
            read_test_pixel(&band, 0, 0)[3],
            read_test_pixel(&band, 1, 0)[3],
        );
    }

    #[test]
    fn keeps_the_inside_for_inner_and_by_default() {
        assert_eq!(clipped(Some(BevelType::Inner)), (255, 0));
        assert_eq!(clipped(None), (255, 0));
    }

    #[test]
    fn keeps_the_outside_for_outer_and_everything_for_full() {
        assert_eq!(clipped(Some(BevelType::Outer)), (0, 255));
        assert_eq!(clipped(Some(BevelType::Full)), (255, 255));
    }
}

mod register_canvas_bevel_effect {
    use super::*;

    #[test]
    fn registers_the_default_runner() {
        let mut canvas = create_test_canvas();
        register_canvas_bevel_effect(&mut canvas.state);
        assert!(has_canvas_effect_runner(&canvas.state, "BevelEffect"));
    }
}
