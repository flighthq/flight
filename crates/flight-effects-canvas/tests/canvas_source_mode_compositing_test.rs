use flight_effects::EffectSourceMode;
use flight_effects_canvas::*;

use crate::support::*;

mod clear_canvas_target {
    use super::*;

    #[test]
    fn erases_every_pixel() {
        let canvas = create_test_canvas();
        let target = create_test_target_filled(&canvas, 2, 2, [1, 2, 3, 255]);
        clear_canvas_target(&target.read().unwrap());
        assert_eq!(read_test_pixel(&target, 1, 1), [0, 0, 0, 0]);
    }
}

mod composite_canvas_image {
    use super::*;

    #[test]
    fn draws_over_the_destination_at_the_offset() {
        let canvas = create_test_canvas();
        let source = create_test_target_with_rect(&canvas, 3, 1, (0, 0, 1, 1), [255, 0, 0, 255]);
        let dest = create_test_target_filled(&canvas, 3, 1, [0, 0, 255, 255]);
        composite_canvas_image(
            &dest.read().unwrap(),
            &source.read().unwrap(),
            2.0,
            0.0,
            None,
        );
        assert_eq!(read_test_pixel(&dest, 0, 0), [0, 0, 255, 255]);
        assert_eq!(read_test_pixel(&dest, 2, 0), [255, 0, 0, 255]);
    }
}

mod composite_canvas_source_mode {
    use super::*;

    #[test]
    fn draws_hides_or_knocks_out_the_source() {
        let canvas = create_test_canvas();
        let source = create_test_target_with_rect(&canvas, 2, 1, (0, 0, 1, 1), [255, 0, 0, 255]);
        let modes = [
            (EffectSourceMode::Draw, [255, 0, 0, 255]),
            (EffectSourceMode::Hide, [0, 0, 255, 255]),
            (EffectSourceMode::Knockout, [0, 0, 0, 0]),
        ];
        for (mode, expected) in modes {
            let dest = create_test_target_filled(&canvas, 2, 1, [0, 0, 255, 255]);
            composite_canvas_source_mode(&dest.read().unwrap(), &source.read().unwrap(), mode);
            assert_eq!(read_test_pixel(&dest, 0, 0), expected, "{mode:?}");
            assert_eq!(read_test_pixel(&dest, 1, 0), [0, 0, 255, 255], "{mode:?}");
        }
    }
}

mod draw_canvas_inverted_tinted_alpha_mask {
    use super::*;

    #[test]
    fn tints_everywhere_the_source_is_not() {
        let canvas = create_test_canvas();
        let source = create_test_target_with_rect(&canvas, 3, 1, (1, 0, 1, 1), [9, 9, 9, 255]);
        let dest = create_test_target(&canvas, 3, 1);
        draw_canvas_inverted_tinted_alpha_mask(
            &dest.read().unwrap(),
            &source.read().unwrap(),
            0x00ff00ff,
            1.0,
            1.0,
            0.0,
            0.0,
        );
        assert_eq!(read_test_pixel(&dest, 0, 0), [0, 255, 0, 255]);
        assert_eq!(read_test_pixel(&dest, 1, 0)[3], 0);
        assert_eq!(read_test_pixel(&dest, 2, 0), [0, 255, 0, 255]);
    }

    #[test]
    fn shifts_the_knockout_by_the_offset() {
        let canvas = create_test_canvas();
        let source = create_test_target_with_rect(&canvas, 3, 1, (1, 0, 1, 1), [9, 9, 9, 255]);
        let dest = create_test_target(&canvas, 3, 1);
        draw_canvas_inverted_tinted_alpha_mask(
            &dest.read().unwrap(),
            &source.read().unwrap(),
            0x00ff00ff,
            1.0,
            1.0,
            1.0,
            0.0,
        );
        assert_eq!(read_test_pixel(&dest, 1, 0), [0, 255, 0, 255]);
        assert_eq!(read_test_pixel(&dest, 2, 0)[3], 0);
    }
}

mod draw_canvas_tinted_alpha_mask {
    use super::*;

    #[test]
    fn tints_the_source_silhouette_at_the_effect_alpha() {
        let canvas = create_test_canvas();
        let source = create_test_target_with_rect(&canvas, 2, 1, (0, 0, 1, 1), [9, 9, 9, 255]);
        let dest = create_test_target_filled(&canvas, 2, 1, [255, 255, 255, 255]);
        draw_canvas_tinted_alpha_mask(
            &dest.read().unwrap(),
            &source.read().unwrap(),
            0xff0000ff,
            0.5,
            1.0,
        );
        assert_test_channel_near(read_test_pixel(&dest, 0, 0), [255, 0, 0, 128], 1);
        assert_eq!(read_test_pixel(&dest, 1, 0)[3], 0);
    }
}
