//! flight-compiler: target-native

use super::*;

mod compute_text_raster_pixel_ratio {
    use super::*;

    #[test]
    fn follows_the_display_unless_a_fixed_scale_is_valid() {
        assert_eq!(
            compute_text_raster_pixel_ratio(TextRasterScaleMode::Display, 3.0, 2.0),
            2.0
        );
        assert_eq!(
            compute_text_raster_pixel_ratio(TextRasterScaleMode::Fixed, 3.0, 2.0),
            3.0
        );
        assert_eq!(
            compute_text_raster_pixel_ratio(TextRasterScaleMode::Fixed, 0.0, 2.0),
            2.0
        );
        assert_eq!(
            compute_text_raster_pixel_ratio(TextRasterScaleMode::Fixed, f64::NAN, 2.0),
            2.0
        );
    }
}
