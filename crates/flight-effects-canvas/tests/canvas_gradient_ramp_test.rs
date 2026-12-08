use flight_effects_canvas::*;

use crate::support::*;

fn entry(ramp: &[u8], index: usize) -> [u8; 4] {
    return [
        ramp[index * 4],
        ramp[index * 4 + 1],
        ramp[index * 4 + 2],
        ramp[index * 4 + 3],
    ];
}

mod apply_canvas_gradient_ramp_lookup {
    use super::*;

    #[test]
    fn replaces_each_pixel_with_the_entry_its_alpha_indexes() {
        let canvas = create_test_canvas();
        let ramp = build_canvas_gradient_ramp(&[0xff0000, 0x0000ff], &[0.0, 1.0], &[0.0, 255.0]);
        let mut pixels = Vec::new();
        pixels.extend([9, 9, 9, 0]);
        pixels.extend([9, 9, 9, 255]);
        let source = create_test_target_with_pixels(&canvas, 2, 1, &pixels);
        let dest = create_test_target(&canvas, 2, 1);
        apply_canvas_gradient_ramp_lookup(
            &dest.read().unwrap(),
            &source.read().unwrap(),
            &ramp,
            None,
            None,
        );
        assert_eq!(read_test_pixel(&dest, 0, 0)[3], 0);
        assert_eq!(read_test_pixel(&dest, 1, 0), [0, 0, 255, 255]);
    }

    #[test]
    fn maps_alpha_through_the_bias_and_scale() {
        let canvas = create_test_canvas();
        let ramp = build_canvas_gradient_ramp(&[0x000000, 0xffffff], &[1.0, 1.0], &[0.0, 255.0]);
        let source = create_test_target_filled(&canvas, 1, 1, [0, 0, 0, 255]);
        let dest = create_test_target(&canvas, 1, 1);
        let guard = (dest.read().unwrap(), source.read().unwrap());
        apply_canvas_gradient_ramp_lookup(&guard.0, &guard.1, &ramp, Some(0.5), Some(-0.5));
        drop(guard);
        assert_eq!(read_test_pixel(&dest, 0, 0), [0, 0, 0, 255]);
        let clear = create_test_target(&canvas, 1, 1);
        apply_canvas_gradient_ramp_lookup(
            &dest.read().unwrap(),
            &clear.read().unwrap(),
            &ramp,
            Some(0.5),
            Some(0.5),
        );
        // An alpha of 0 lands on the midpoint, round(127.5) = 128.
        assert_eq!(read_test_pixel(&dest, 0, 0), entry(&ramp, 128));
    }
}

mod build_canvas_gradient_ramp {
    use super::*;

    #[test]
    fn interpolates_colors_and_alphas_between_stops() {
        let ramp = build_canvas_gradient_ramp(&[0xff0000, 0x0000ff], &[0.0, 1.0], &[0.0, 255.0]);
        assert_eq!(entry(&ramp, 0), [255, 0, 0, 0]);
        assert_eq!(entry(&ramp, 255), [0, 0, 255, 255]);
        assert_eq!(entry(&ramp, 128), [127, 0, 128, 128]);
    }

    #[test]
    fn holds_the_end_stops_to_the_ends_of_the_ramp() {
        let ramp = build_canvas_gradient_ramp(&[0x00ff00, 0xff00ff], &[1.0, 0.5], &[64.0, 192.0]);
        assert_eq!(entry(&ramp, 0), [0, 255, 0, 255]);
        assert_eq!(entry(&ramp, 64), [0, 255, 0, 255]);
        assert_eq!(entry(&ramp, 200), [255, 0, 255, 128]);
    }

    #[test]
    fn takes_the_later_stop_when_two_share_a_ratio() {
        let ramp = build_canvas_gradient_ramp(
            &[0xff0000, 0x00ff00, 0x0000ff],
            &[1.0, 1.0, 1.0],
            &[0.0, 100.0, 100.0],
        );
        assert_eq!(entry(&ramp, 100), [0, 255, 0, 255]);
        assert_eq!(entry(&ramp, 101), [0, 0, 255, 255]);
    }

    #[test]
    fn defaults_missing_alphas_to_opaque_and_no_colors_to_transparent() {
        let ramp = build_canvas_gradient_ramp(&[0x123456], &[], &[0.0]);
        assert_eq!(entry(&ramp, 77), [0x12, 0x34, 0x56, 255]);
        assert!(
            build_canvas_gradient_ramp(&[], &[], &[])
                .iter()
                .all(|byte| *byte == 0)
        );
    }
}
