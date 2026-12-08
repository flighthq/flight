use flight_effects::create_lens_distortion_effect;
use flight_effects_canvas::*;

use crate::support::*;

// An 8x8 gradient whose red channel is the column and green the row, so a sample's source is legible.
fn gradient(canvas: &TestCanvas) -> flight_entity::Ref<flight_scene2d_canvas::CanvasRenderTarget> {
    let mut pixels = Vec::new();
    for y in 0..8_u8 {
        for x in 0..8_u8 {
            pixels.extend([x * 32, y * 32, 0, 255]);
        }
    }
    return create_test_target_with_pixels(canvas, 8, 8, &pixels);
}

mod apply_lens_distortion_effect_to_canvas {
    use super::*;

    #[test]
    fn is_the_identity_with_no_distortion() {
        let canvas = create_test_canvas();
        let source = gradient(&canvas);
        let dest = create_test_target(&canvas, 8, 8);
        let mut effect = read_test_effect(&create_lens_distortion_effect());
        effect.amount = Some(0.0);
        apply_lens_distortion_effect_to_canvas(
            &source.read().unwrap(),
            &dest.read().unwrap(),
            &effect,
        );
        assert_eq!(read_test_pixels(&dest), read_test_pixels(&source));
    }

    #[test]
    fn pulls_samples_outward_and_blackens_what_leaves_the_frame() {
        let canvas = create_test_canvas();
        let source = gradient(&canvas);
        let dest = create_test_target(&canvas, 8, 8);
        let mut effect = read_test_effect(&create_lens_distortion_effect());
        effect.amount = Some(1.0);
        apply_lens_distortion_effect_to_canvas(
            &source.read().unwrap(),
            &dest.read().unwrap(),
            &effect,
        );
        assert_eq!(read_test_pixel(&dest, 0, 0), [0, 0, 0, 255]);
        // Pixel 5 sits right of center, so barrel distortion samples further right than column 5.
        assert!(
            read_test_pixel(&dest, 5, 4)[0] > 160,
            "{:?}",
            read_test_pixel(&dest, 5, 4)
        );
    }

    #[test]
    fn samples_bilinearly_between_pixels() {
        let canvas = create_test_canvas();
        let source = gradient(&canvas);
        let dest = create_test_target(&canvas, 8, 8);
        let mut effect = read_test_effect(&create_lens_distortion_effect());
        effect.amount = Some(0.0);
        effect.scale = Some(2.0);
        apply_lens_distortion_effect_to_canvas(
            &source.read().unwrap(),
            &dest.read().unwrap(),
            &effect,
        );
        // Scale 2 halves the uv around the center: column 5 samples source x 4.25, between 4 and 5.
        assert_eq!(read_test_pixel(&dest, 5, 4)[0], 136);
    }
}

mod canvas_lens_distortion_effect_runner {
    use super::*;

    #[test]
    fn distorts_the_context_source() {
        let canvas = create_test_canvas();
        let source = gradient(&canvas);
        let dest = create_test_target(&canvas, 8, 8);
        let effect = create_lens_distortion_effect();
        effect.write().unwrap().amount = Some(1.0);
        let mut pool = create_test_pool(&canvas);
        canvas_lens_distortion_effect_runner(
            &mut CanvasEffectContext {
                state: &canvas.state,
                source: &source,
                dest: &dest,
                pool: &mut pool,
            },
            &*effect.read().unwrap(),
        );
        assert_eq!(read_test_pixel(&dest, 0, 0), [0, 0, 0, 255]);
    }
}

mod register_canvas_lens_distortion_effect {
    use super::*;

    #[test]
    fn registers_the_default_runner() {
        let mut canvas = create_test_canvas();
        register_canvas_lens_distortion_effect(&mut canvas.state);
        assert!(has_canvas_effect_runner(
            &canvas.state,
            "LensDistortionEffect"
        ));
    }
}
