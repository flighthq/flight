use flight_geometry::create_rectangle;
use flight_scene2d_canvas::*;

mod write_canvas_scale9_sprite_slices {
    use super::*;

    #[test]
    fn writes_nine_blits_with_fixed_corners() {
        let mut out = vec![99.0];
        let grid = create_rectangle(1.0, 1.0, 2.0, 2.0);
        assert_eq!(
            write_canvas_scale9_sprite_slices(&mut out, 4.0, 4.0, &grid, 8.0, 8.0),
            9
        );
        assert_eq!(out.len(), 9 * CANVAS_SCALE9_SPRITE_SLICE_STRIDE);
        assert_eq!(&out[0..8], &[0.0, 0.0, 1.0, 1.0, 0.0, 0.0, 1.0, 1.0]);
        assert_eq!(&out[32..40], &[1.0, 1.0, 2.0, 2.0, 1.0, 1.0, 6.0, 6.0]);
        assert_eq!(&out[64..72], &[3.0, 3.0, 1.0, 1.0, 7.0, 7.0, 1.0, 1.0]);
    }

    #[test]
    fn omits_bands_with_no_source_extent() {
        let mut out = Vec::new();
        let grid = create_rectangle(0.0, 0.0, 2.0, 2.0);
        assert_eq!(
            write_canvas_scale9_sprite_slices(&mut out, 4.0, 4.0, &grid, 8.0, 8.0),
            4
        );
        assert_eq!(&out[0..8], &[0.0, 0.0, 2.0, 2.0, 0.0, 0.0, 6.0, 6.0]);
    }

    #[test]
    fn shrinks_the_corners_and_collapses_the_centre() {
        let mut out = Vec::new();
        let grid = create_rectangle(1.0, 1.0, 2.0, 2.0);
        assert_eq!(
            write_canvas_scale9_sprite_slices(&mut out, 4.0, 4.0, &grid, 1.0, 1.0),
            9
        );
        assert_eq!(&out[64..72], &[3.0, 3.0, 1.0, 1.0, 0.5, 0.5, 0.5, 0.5]);
    }

    #[test]
    fn writes_nothing_when_the_grid_cannot_apply() {
        let mut out = vec![1.0];
        let outside = create_rectangle(3.0, 1.0, 2.0, 2.0);
        assert_eq!(
            write_canvas_scale9_sprite_slices(&mut out, 4.0, 4.0, &outside, 8.0, 8.0),
            0
        );
        assert!(out.is_empty());
        let grid = create_rectangle(1.0, 1.0, 2.0, 2.0);
        assert_eq!(
            write_canvas_scale9_sprite_slices(&mut out, 4.0, 4.0, &grid, 0.0, 8.0),
            0
        );
    }
}
