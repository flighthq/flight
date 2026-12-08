use std::cell::Cell;

use flight_effects_canvas::*;

use crate::support::*;

mod draw_canvas_accumulation_pass {
    use super::*;

    #[test]
    fn averages_each_transformed_sample() {
        let canvas = create_test_canvas();
        let source = create_test_target_with_rect(&canvas, 4, 1, (0, 0, 1, 1), [255, 0, 0, 255]);
        let dest = create_test_target_filled(&canvas, 4, 1, [0, 0, 255, 255]);
        let calls = Cell::new(0);
        draw_canvas_accumulation_pass(
            &dest.read().unwrap(),
            &source.read().unwrap(),
            2.0,
            &|ctx, index, total| {
                calls.set(calls.get() + 1);
                assert_eq!(total, 2);
                ctx.transform(1.0, 0.0, 0.0, 1.0, f64::from(index) * 2.0, 0.0);
            },
        );
        assert_eq!(calls.get(), 2);
        // Each shifted copy lands at half alpha on a cleared target; the gap between them is empty.
        assert_test_channel_near(read_test_pixel(&dest, 0, 0), [255, 0, 0, 128], 1);
        assert_test_channel_near(read_test_pixel(&dest, 2, 0), [255, 0, 0, 128], 1);
        assert_eq!(read_test_pixel(&dest, 1, 0)[3], 0);
    }
}

mod draw_canvas_effect_pass {
    use super::*;

    #[test]
    fn clears_and_draws_the_source_through_the_filter() {
        let canvas = create_test_canvas();
        let source = create_test_target_filled(&canvas, 2, 2, [200, 100, 50, 255]);
        let dest = create_test_target_filled(&canvas, 2, 2, [0, 255, 0, 255]);
        draw_canvas_effect_pass(
            &dest.read().unwrap(),
            &source.read().unwrap(),
            "invert(1)",
            None,
        );
        assert_test_channel_near(read_test_pixel(&dest, 1, 1), [55, 155, 205, 255], 1);
    }

    #[test]
    fn composites_with_the_given_operation() {
        let canvas = create_test_canvas();
        let source = create_test_target_filled(&canvas, 2, 2, [255, 0, 0, 255]);
        let dest = create_test_target_filled(&canvas, 2, 2, [0, 255, 0, 255]);
        // The destination clears first, so a destination-out draw of an opaque source leaves nothing.
        draw_canvas_effect_pass(
            &dest.read().unwrap(),
            &source.read().unwrap(),
            "none",
            Some("destination-out"),
        );
        assert_eq!(read_test_pixel(&dest, 0, 0)[3], 0);
    }
}

mod draw_canvas_image_data_pass {
    use super::*;

    #[test]
    fn rewrites_every_pixel_into_the_destination() {
        let canvas = create_test_canvas();
        let source = create_test_target_filled(&canvas, 3, 2, [10, 20, 30, 255]);
        let dest = create_test_target(&canvas, 3, 2);
        let mut seen = 0;
        draw_canvas_image_data_pass(
            &dest.read().unwrap(),
            &source.read().unwrap(),
            &mut |data, pixel_count| {
                seen = pixel_count;
                for pixel in 0..pixel_count {
                    data[pixel * 4] = 240;
                }
            },
        );
        assert_eq!(seen, 6);
        assert_eq!(read_test_pixel(&dest, 2, 1), [240, 20, 30, 255]);
    }

    #[test]
    fn may_write_back_into_its_source() {
        let canvas = create_test_canvas();
        let target = create_test_target_filled(&canvas, 1, 1, [10, 20, 30, 255]);
        let guard = target.read().unwrap();
        draw_canvas_image_data_pass(&guard, &guard, &mut |data, _| data[1] = 99);
        drop(guard);
        assert_eq!(read_test_pixel(&target, 0, 0), [10, 99, 30, 255]);
    }
}

mod passthrough_canvas_effect_pass {
    use super::*;

    #[test]
    fn copies_the_source_unchanged() {
        let canvas = create_test_canvas();
        let source = create_test_target_with_rect(&canvas, 3, 3, (1, 1, 1, 1), [9, 8, 7, 255]);
        let dest = create_test_target_filled(&canvas, 3, 3, [255, 255, 255, 255]);
        passthrough_canvas_effect_pass(&dest.read().unwrap(), &source.read().unwrap());
        assert_eq!(read_test_pixel(&dest, 1, 1), [9, 8, 7, 255]);
        assert_eq!(read_test_pixel(&dest, 0, 0), [0, 0, 0, 0]);
    }
}
