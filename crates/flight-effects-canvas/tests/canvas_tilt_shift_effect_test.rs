use flight_effects::{TiltShiftEffect, create_tilt_shift_effect};
use flight_effects_canvas::*;

use crate::support::*;

// A 1x16 column of alternating white and black rows, which any vertical blur averages toward gray.
fn stripes(canvas: &TestCanvas) -> flight_entity::Ref<flight_scene2d_canvas::CanvasRenderTarget> {
    let mut pixels = Vec::new();
    for y in 0..16 {
        let value = if y % 2 == 0 { 255 } else { 0 };
        pixels.extend([value, value, value, 255]);
    }
    return create_test_target_with_pixels(canvas, 1, 16, &pixels);
}

fn tilt(effect: &TiltShiftEffect) -> Vec<u8> {
    let canvas = create_test_canvas();
    let source = stripes(&canvas);
    let dest = create_test_target(&canvas, 1, 16);
    apply_tilt_shift_effect_to_canvas(&source.read().unwrap(), &dest.read().unwrap(), effect);
    return read_test_pixels(&dest)
        .chunks(4)
        .map(|pixel| pixel[0])
        .collect();
}

mod apply_tilt_shift_effect_to_canvas {
    use super::*;

    #[test]
    fn keeps_the_focus_band_sharp_and_blurs_outside_it() {
        let mut effect = read_test_effect(&create_tilt_shift_effect());
        effect.width = Some(0.1);
        effect.blur = Some(1.0);
        let rows = tilt(&effect);
        assert_eq!((rows[7], rows[8]), (0, 255));
        // At the edges the seven taps one row apart average four of one stripe and three of the other.
        assert!(rows[0] > 64 && rows[0] < 192, "{rows:?}");
        assert!(rows[15] > 64 && rows[15] < 192, "{rows:?}");
    }

    #[test]
    fn measures_the_center_down_from_the_top() {
        let mut effect = read_test_effect(&create_tilt_shift_effect());
        effect.center = Some(0.1);
        effect.width = Some(0.1);
        effect.blur = Some(1.0);
        let rows = tilt(&effect);
        assert_eq!(rows[1], 0);
        assert!(rows[14] > 64 && rows[14] < 192, "{rows:?}");
    }

    #[test]
    fn is_the_identity_without_blur() {
        let mut effect = read_test_effect(&create_tilt_shift_effect());
        effect.blur = Some(0.0);
        let rows = tilt(&effect);
        assert!(
            rows.iter()
                .enumerate()
                .all(|(y, value)| *value == if y % 2 == 0 { 255 } else { 0 })
        );
    }
}

mod canvas_tilt_shift_effect_runner {
    use super::*;

    #[test]
    fn shifts_the_context_source() {
        let canvas = create_test_canvas();
        let source = stripes(&canvas);
        let dest = create_test_target(&canvas, 1, 16);
        let effect = create_tilt_shift_effect();
        // One-row tap spacing; at the default 4 every tap lands on a row of the same stripe.
        effect.write().unwrap().blur = Some(1.0);
        let mut pool = create_test_pool(&canvas);
        canvas_tilt_shift_effect_runner(
            &mut CanvasEffectContext {
                state: &canvas.state,
                source: &source,
                dest: &dest,
                pool: &mut pool,
            },
            &*effect.read().unwrap(),
        );
        let top = read_test_pixel(&dest, 0, 0)[0];
        assert!(top > 0 && top < 255);
    }
}

mod register_canvas_tilt_shift_effect {
    use super::*;

    #[test]
    fn registers_the_default_runner() {
        let mut canvas = create_test_canvas();
        register_canvas_tilt_shift_effect(&mut canvas.state);
        assert!(has_canvas_effect_runner(&canvas.state, "TiltShiftEffect"));
    }
}
