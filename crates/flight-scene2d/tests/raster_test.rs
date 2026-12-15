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

mod compute_raster_rectangle {
    use super::*;

    #[test]
    fn grows_fractional_bounds_outward_to_whole_raster_pixels() {
        let mut out = create_rectangle(0.0, 0.0, 0.0, 0.0);
        compute_raster_rectangle(&mut out, &create_rectangle(0.5, 0.25, 10.0, 2.0), 1.5);
        assert_eq!((out.x, out.y), (0.0, 0.0));
        assert_eq!((out.width * 1.5, out.height * 1.5), (16.0, 4.0));
    }

    #[test]
    fn keeps_bounds_already_on_the_pixel_grid_unchanged() {
        let mut out = create_rectangle(0.0, 0.0, 0.0, 0.0);
        compute_raster_rectangle(&mut out, &create_rectangle(2.0, 3.0, 10.0, 4.0), 2.0);
        assert_eq!((out.x, out.y, out.width, out.height), (2.0, 3.0, 10.0, 4.0));
    }
}
