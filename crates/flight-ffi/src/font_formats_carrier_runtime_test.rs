use super::*;

#[test]
fn synthetic_directory_reaches_metrics_and_advance_consumers() {
    unsafe {
        let font = flight_create_synthetic_font(std::ptr::null());
        let font_len = flight_create_synthetic_font_result_len(font);
        let font_bytes = flight_create_synthetic_font_result_get(font, 0);
        let directory = flight_create_synthetic_sfnt_table_directory();
        assert!(!font.is_null());
        assert!(font_len > 0);
        assert!(!font_bytes.is_null());
        assert!(!directory.is_null());

        assert_eq!(flight_read_open_type_glyph_count(font_bytes, font_len, directory), 1);
        assert_eq!(flight_read_open_type_loca_format(font_bytes, font_len, directory), 1);

        let metrics = flight_read_open_type_metrics(font_bytes, font_len, directory);
        assert!(!metrics.is_null());
        assert_eq!(flight_get_glyph_outline_metrics_units_per_em(metrics), 1000.0);

        let advances = flight_read_open_type_advances(font_bytes, font_len, directory, 1);
        assert!(!advances.is_null());
        assert_eq!(flight_read_open_type_advances_result_len(advances), 1);
        assert_eq!(*flight_read_open_type_advances_result_get(advances, 0), 500);

        flight_read_open_type_advances_result_free(advances.cast());
        flight_free_glyph_outline_metrics(metrics);
        flight_free_sfnt_table_directory(directory);
        flight_create_synthetic_font_result_free(font.cast());
    }
}

#[test]
fn glyph_bounds_reach_composite_encoder() {
    unsafe {
        let bounds = flight_create_sfnt_glyph_bounds(1.0, 2.0, 3.0, 4.0);
        assert!(!bounds.is_null());

        let encoded = flight_encode_sfnt_composite_glyph(
            std::ptr::null(),
            0,
            std::ptr::null(),
            0,
            bounds,
            false,
        );
        assert!(!encoded.is_null());
        assert_eq!(flight_encode_sfnt_composite_glyph_result_len(encoded), 10);
        let bytes = (0..10)
            .map(|index| *flight_encode_sfnt_composite_glyph_result_get(encoded, index))
            .collect::<Vec<_>>();
        assert_eq!(bytes, [0xff, 0xff, 0, 1, 0, 2, 0, 3, 0, 4]);

        flight_encode_sfnt_composite_glyph_result_free(encoded.cast());
        flight_free_sfnt_glyph_bounds(bounds);
    }
}
