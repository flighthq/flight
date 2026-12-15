//! flight-compiler: target-native

use flight_geometry::{create_matrix, create_rectangle, create_vector2};
use flight_scene2d::contract::*;

mod compute_raster_origin {
    use super::*;

    #[test]
    fn snaps_a_translated_raster_to_whole_display_pixels() {
        let mut out = create_vector2(0.0, 0.0);
        let raster = create_rectangle(10.0, 0.0, 21.0, 2.0);
        compute_raster_origin(
            &mut out,
            &create_matrix(1.0, 0.0, 0.0, 1.0, 0.3, 4.7),
            &raster,
            2.0,
        );
        // 10.3 and 4.7 at ratio 2 are device 20.6 and 9.4, which round to 21 and 9.
        assert_eq!((out.x, out.y), (10.5, 4.5));
    }

    #[test]
    fn maps_a_scaled_raster_without_snapping() {
        let mut out = create_vector2(0.0, 0.0);
        let raster = create_rectangle(1.0, 1.0, 4.0, 4.0);
        compute_raster_origin(
            &mut out,
            &create_matrix(2.0, 0.0, 0.0, 2.0, 0.3, 0.3),
            &raster,
            1.0,
        );
        assert_eq!((out.x, out.y), (2.3, 2.3));
    }
}

mod compute_raster_pixel_ratio {
    use super::*;

    #[test]
    fn follows_the_display_unless_a_fixed_scale_is_valid() {
        assert_eq!(
            compute_raster_pixel_ratio(RasterScaleMode::Display, 3.0, 2.0),
            2.0
        );
        assert_eq!(
            compute_raster_pixel_ratio(RasterScaleMode::Fixed, 3.0, 2.0),
            3.0
        );
        assert_eq!(
            compute_raster_pixel_ratio(RasterScaleMode::Fixed, 0.0, 2.0),
            2.0
        );
        assert_eq!(
            compute_raster_pixel_ratio(RasterScaleMode::Fixed, f64::NAN, 2.0),
            2.0
        );
    }
}

mod compute_raster_pixel_scale {
    use super::*;

    fn scale(
        mode: RasterScaleMode,
        raster_scale: f64,
        transform: (f64, f64, f64, f64),
        max_dimension: f64,
    ) -> (f64, f64) {
        let mut out = create_vector2(0.0, 0.0);
        let (a, b, c, d) = transform;
        compute_raster_pixel_scale(
            &mut out,
            mode,
            raster_scale,
            &create_matrix(a, b, c, d, 40.0, 30.0),
            2.0,
            &create_rectangle(0.0, 0.0, 100.0, 50.0),
            max_dimension,
        );
        return (out.x, out.y);
    }

    #[test]
    fn follows_the_on_screen_scale_on_each_axis_under_screen() {
        // A 3x by 0.5x transform at a 2x display rasterizes at 6 and 1 pixels per unit.
        assert_eq!(
            scale(RasterScaleMode::Screen, 1.0, (3.0, 0.0, 0.0, 0.5), 0.0),
            (6.0, 1.0)
        );
        // A rotation keeps each axis length: a quarter turn of a 4x scale is still 4x on both.
        assert_eq!(
            scale(RasterScaleMode::Screen, 1.0, (0.0, 4.0, -4.0, 0.0), 0.0),
            (8.0, 8.0)
        );
    }

    #[test]
    fn uses_the_mode_ratio_on_both_axes_outside_screen() {
        assert_eq!(
            scale(RasterScaleMode::Display, 5.0, (3.0, 0.0, 0.0, 0.5), 0.0),
            (2.0, 2.0)
        );
        assert_eq!(
            scale(RasterScaleMode::Fixed, 5.0, (3.0, 0.0, 0.0, 0.5), 0.0),
            (5.0, 5.0)
        );
    }

    #[test]
    fn falls_back_to_the_display_ratio_for_a_degenerate_axis() {
        assert_eq!(
            scale(RasterScaleMode::Screen, 1.0, (0.0, 0.0, 0.0, 3.0), 0.0),
            (2.0, 6.0)
        );
        assert_eq!(
            scale(RasterScaleMode::Screen, 1.0, (f64::NAN, 0.0, 0.0, 1.0), 0.0),
            (2.0, 2.0)
        );
    }

    #[test]
    fn caps_each_axis_so_the_raster_fits_the_device_texture() {
        // 100 x 50 units at 64 per unit would be 6400 by 3200 pixels; a 1026-pixel limit caps x at 10.24
        // and y at 20.48, leaving room for the whole-pixel growth at each edge.
        assert_eq!(
            scale(RasterScaleMode::Screen, 1.0, (32.0, 0.0, 0.0, 32.0), 1026.0),
            (10.24, 20.48)
        );
        assert_eq!(
            scale(RasterScaleMode::Screen, 1.0, (2.0, 0.0, 0.0, 2.0), 1026.0),
            (4.0, 4.0)
        );
    }
}

mod compute_raster_rectangle {
    use super::*;

    #[test]
    fn grows_fractional_bounds_outward_to_whole_raster_pixels() {
        let mut out = create_rectangle(0.0, 0.0, 0.0, 0.0);
        compute_raster_rectangle(&mut out, &create_rectangle(0.5, 0.25, 10.0, 2.0), 1.5, 1.5);
        assert_eq!((out.x, out.y), (0.0, 0.0));
        assert_eq!((out.width * 1.5, out.height * 1.5), (16.0, 4.0));
    }

    #[test]
    fn grows_each_axis_to_whole_pixels_at_its_own_ratio() {
        let mut out = create_rectangle(0.0, 0.0, 0.0, 0.0);
        compute_raster_rectangle(&mut out, &create_rectangle(0.5, 0.5, 10.0, 2.0), 3.0, 0.5);
        // x: 1.5..31.5 grows to 1..32 (31 pixels); y: 0.25..1.25 grows to 0..2 (2 pixels).
        assert_eq!((out.width * 3.0, out.height * 0.5), (31.0, 2.0));
        assert_eq!((out.x * 3.0, out.y * 0.5), (1.0, 0.0));
    }

    #[test]
    fn keeps_bounds_already_on_the_pixel_grid_unchanged() {
        let mut out = create_rectangle(0.0, 0.0, 0.0, 0.0);
        compute_raster_rectangle(&mut out, &create_rectangle(2.0, 3.0, 10.0, 4.0), 2.0, 2.0);
        assert_eq!((out.x, out.y, out.width, out.height), (2.0, 3.0, 10.0, 4.0));
    }
}
