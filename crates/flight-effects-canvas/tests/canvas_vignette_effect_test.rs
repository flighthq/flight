use flight_effects::{VignetteEffect, create_vignette_effect};
use flight_effects_canvas::*;

use crate::support::*;

const WHITE: [u8; 4] = [255, 255, 255, 255];

fn vignette(
    effect: &VignetteEffect,
    width: u32,
    height: u32,
) -> flight_entity::Ref<flight_scene2d_canvas::CanvasRenderTarget> {
    let canvas = create_test_canvas();
    let source = create_test_target_filled(&canvas, width, height, WHITE);
    let dest = create_test_target(&canvas, width, height);
    apply_vignette_effect_to_canvas(&source.read().unwrap(), &dest.read().unwrap(), effect);
    return dest;
}

mod apply_vignette_effect_to_canvas {
    use super::*;

    #[test]
    fn darkens_the_corners_and_spares_the_center() {
        let dest = vignette(&read_test_effect(&create_vignette_effect()), 32, 32);
        assert_eq!(read_test_pixel(&dest, 16, 16), WHITE);
        let corner = read_test_pixel(&dest, 0, 0);
        assert!(corner[0] < 32 && corner[3] == 255, "{corner:?}");
    }

    #[test]
    fn reaches_full_darkness_at_the_radius_rather_than_the_corner() {
        let mut effect = read_test_effect(&create_vignette_effect());
        effect.radius = Some(0.5);
        effect.softness = Some(0.1);
        let dest = vignette(&effect, 64, 64);
        // Normalized distance 0.6 is past the radius: as dark as the corner.
        assert!(read_test_pixel(&dest, 59, 32)[0] < 8);
        assert_eq!(read_test_pixel(&dest, 44, 32), WHITE);
    }

    #[test]
    fn stretches_into_an_ellipse_on_a_wide_frame() {
        // On a 3:1 frame, pixel 43 across and pixel 14 down sit at the same normalized offset.
        let dest = vignette(&read_test_effect(&create_vignette_effect()), 48, 16);
        let across = read_test_pixel(&dest, 43, 8)[0];
        let down = read_test_pixel(&dest, 24, 14)[0];
        assert!(
            across < 255 && across.abs_diff(down) <= 8,
            "{across} {down}"
        );
    }

    #[test]
    fn tints_with_the_vignette_color_and_scales_by_intensity() {
        let mut effect = read_test_effect(&create_vignette_effect());
        effect.color = Some(0xff0000ff);
        let red = vignette(&effect, 32, 32);
        let corner = read_test_pixel(&red, 0, 0);
        assert!(corner[0] == 255 && corner[1] < 32, "{corner:?}");
        effect.intensity = Some(0.0);
        let none = vignette(&effect, 32, 32);
        assert_eq!(read_test_pixel(&none, 0, 0), WHITE);
    }
}

mod canvas_vignette_effect_runner {
    use super::*;

    #[test]
    fn vignettes_the_context_source() {
        let canvas = create_test_canvas();
        let source = create_test_target_filled(&canvas, 32, 32, WHITE);
        let dest = create_test_target(&canvas, 32, 32);
        let effect = create_vignette_effect();
        let mut pool = create_test_pool(&canvas);
        canvas_vignette_effect_runner(
            &mut CanvasEffectContext {
                state: &canvas.state,
                source: &source,
                dest: &dest,
                pool: &mut pool,
            },
            &*effect.read().unwrap(),
        );
        assert!(read_test_pixel(&dest, 0, 0)[0] < 32);
    }
}

mod register_canvas_vignette_effect {
    use super::*;

    #[test]
    fn registers_the_default_runner() {
        let mut canvas = create_test_canvas();
        register_canvas_vignette_effect(&mut canvas.state);
        assert!(has_canvas_effect_runner(&canvas.state, "VignetteEffect"));
    }
}
