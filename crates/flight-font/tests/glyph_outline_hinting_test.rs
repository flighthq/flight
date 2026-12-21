//! flight-compiler: rust-only
//! TypeScript exercises hinting in glyphOutlineSource.test.ts.

use std::sync::Arc;

use flight_font::contract::*;
use flight_path::{append_path_close, append_path_line_to, append_path_move_to};

// One rectangle glyph in pixel units (one unit per em, rasterized at size 1).
// flight-lint: allow(f64) the rectangle is a canonical f64 Path in design units
fn create_rectangle_glyph_outline_source(
    left: f64,
    top: f64,
    right: f64,
    bottom: f64,
    advance: f32,
) -> Arc<GlyphOutlineSource> {
    return Arc::new(create_glyph_outline_source(
        Arc::new(move |out, _glyph_index| {
            append_path_move_to(out, left, top);
            append_path_line_to(out, right, top);
            append_path_line_to(out, right, bottom);
            append_path_line_to(out, left, bottom);
            append_path_close(out);
            return true;
        }),
        Arc::new(move |_glyph_index| advance),
        Arc::new(|_code_point| 0),
        {
            let metrics = Arc::new(GlyphOutlineMetrics {
                ascent: 1.0,
                descent: 0.0,
                line_gap: 0.0,
                units_per_em: 1.0,
            });
            Arc::new(move || Arc::clone(&metrics))
        },
    ));
}

// The alpha of each pixel, row by row, with the column of the raster's left edge.
fn read_raster_alpha_rows(raster: &GlyphRasterizedBitmap) -> Vec<Vec<u8>> {
    return raster
        .pixels
        .chunks_exact(raster.width as usize * 4)
        .map(|row| row.chunks_exact(4).map(|pixel| pixel[3]).collect())
        .collect();
}

fn create_test_glyph_rasterize_options(font_size: f32) -> GlyphRasterizeOptions {
    return GlyphRasterizeOptions {
        antialiasing: None,
        hinting: None,
        subpixel_offset_x: None,
        font_family: "embedded".to_string(),
        font_size,
        font_style: None,
        font_weight: None,
    };
}

mod allocate_hinted_glyph_rasterizer_backend_from_glyph_outline_source {
    use super::*;

    #[test]
    fn fits_horizontal_edges_to_whole_rows_for_light_hinting_and_keeps_columns() {
        let backend = allocate_hinted_glyph_rasterizer_backend_from_glyph_outline_source(
            create_rectangle_glyph_outline_source(0.25, 0.3, 2.5, 3.6, 3.4),
        );
        let options = GlyphRasterizeOptions {
            hinting: Some(GlyphHinting::Light),
            ..create_test_glyph_rasterize_options(1.0)
        };
        let raster = (backend.rasterize)(0x41, &options).unwrap();
        // Rows 0..4 after snapping 0.3 -> 0 and 3.6 -> 4; the guard row sits above and below.
        let rows = read_raster_alpha_rows(&raster);
        let inked: Vec<usize> = (0..rows.len())
            .filter(|row| rows[*row].iter().any(|alpha| *alpha > 0))
            .collect();
        assert_eq!(raster.bearing_y - inked[0] as i32, 0);
        assert_eq!(inked.len(), 4);
        // Whole rows: the top and bottom inked rows match the middle, with no partial coverage.
        assert!(inked.iter().all(|row| rows[*row] == rows[inked[0]]));
        // Columns keep their design: the 0.25 and 2.5 edges stay fractional.
        let middle = &rows[inked[1]];
        assert!(middle.iter().any(|alpha| *alpha > 0 && *alpha < 0xff));
        assert_eq!(raster.advance, 3.4);
    }

    #[test]
    fn fits_both_axes_and_rounds_the_advance_for_full_hinting() {
        let backend = allocate_hinted_glyph_rasterizer_backend_from_glyph_outline_source(
            create_rectangle_glyph_outline_source(0.25, 0.3, 2.6, 3.6, 3.4),
        );
        let options = GlyphRasterizeOptions {
            hinting: Some(GlyphHinting::Full),
            ..create_test_glyph_rasterize_options(1.0)
        };
        let raster = (backend.rasterize)(0x41, &options).unwrap();
        assert!(
            raster
                .pixels
                .chunks_exact(4)
                .all(|pixel| pixel[3] == 0 || pixel[3] == 0xff)
        );
        let covered = raster
            .pixels
            .chunks_exact(4)
            .filter(|pixel| pixel[3] == 0xff)
            .count();
        assert_eq!(covered, 3 * 4);
        assert_eq!(raster.advance, 3.0);
    }

    #[test]
    fn matches_the_unhinted_backend_when_hinting_is_none_shifted_or_not() {
        let source = create_rectangle_glyph_outline_source(0.25, 0.3, 2.6, 3.6, 3.4);
        let hinted =
            allocate_hinted_glyph_rasterizer_backend_from_glyph_outline_source(source.clone());
        let unhinted = allocate_glyph_rasterizer_backend_from_glyph_outline_source(source);
        for offset in [0.0, 0.5] {
            let options = GlyphRasterizeOptions {
                hinting: Some(GlyphHinting::None),
                subpixel_offset_x: Some(offset),
                ..create_test_glyph_rasterize_options(1.0)
            };
            let left = (hinted.rasterize)(0x41, &options).unwrap();
            let right = (unhinted.rasterize)(0x41, &options).unwrap();
            assert_eq!(left.pixels, right.pixels);
            assert_eq!(left.bearing_x, right.bearing_x);
            assert_eq!(left.advance, right.advance);
        }
    }
}

mod initialize_hinted_glyph_rasterizer_backend_from_glyph_outline_source {
    use super::*;

    #[test]
    fn replaces_an_existing_capability_with_the_hinted_backend() {
        let source = create_rectangle_glyph_outline_source(0.25, 0.3, 2.6, 3.6, 3.4);
        let mut backend = HostGlyphRasterizerCapability {
            measure_metrics: None,
            provider: Arc::new(()),
            rasterize: Arc::new(|_code_point, _options| None),
        };
        initialize_hinted_glyph_rasterizer_backend_from_glyph_outline_source(
            &mut backend,
            source.clone(),
        );
        let provider = backend
            .provider
            .clone()
            .downcast::<GlyphOutlineSource>()
            .unwrap();
        assert!(Arc::ptr_eq(&source, &provider));
        let options = GlyphRasterizeOptions {
            hinting: Some(GlyphHinting::Full),
            ..create_test_glyph_rasterize_options(1.0)
        };
        assert_eq!((backend.rasterize)(0x41, &options).unwrap().advance, 3.0);
        assert!(backend.measure_metrics.is_some());
    }
}
