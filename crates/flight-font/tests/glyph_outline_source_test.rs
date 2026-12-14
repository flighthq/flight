//! flight-compiler: target-native

use std::sync::Arc;

use flight_font::contract::*;
use flight_path::{PathWinding, append_path_close, append_path_line_to, append_path_move_to};

fn create_test_glyph_outline_source() -> Arc<GlyphOutlineSource> {
    return Arc::new(create_glyph_outline_source(
        Arc::new(|out, glyph_index| {
            out.commands.clear();
            out.data.clear();
            out.winding = PathWinding::NonZero;
            if glyph_index == 1 {
                return true;
            }
            if glyph_index != 0 {
                return false;
            }
            append_path_move_to(out, -100.0, -800.0);
            append_path_line_to(out, 500.0, -800.0);
            append_path_line_to(out, 500.0, 200.0);
            append_path_line_to(out, -100.0, 200.0);
            append_path_close(out);
            return true;
        }),
        Arc::new(|glyph_index| {
            return if glyph_index == 1 { 250.0 } else { 600.0 };
        }),
        Arc::new(|code_point| {
            return match code_point {
                0x41 => 0,
                0x20 => 1,
                _ => -1,
            };
        }),
        {
            let metrics = Arc::new(GlyphOutlineMetrics {
                ascent: 800.0,
                descent: 200.0,
                line_gap: 100.0,
                units_per_em: 1000.0,
            });
            Arc::new(move || Arc::clone(&metrics))
        },
    ));
}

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

mod allocate_glyph_rasterizer_backend_from_glyph_outline_source {
    use super::*;

    #[test]
    fn fits_horizontal_edges_to_whole_rows_for_light_hinting_and_keeps_columns() {
        let backend = allocate_glyph_rasterizer_backend_from_glyph_outline_source(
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
        let backend = allocate_glyph_rasterizer_backend_from_glyph_outline_source(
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
    fn rasterizes_full_or_empty_pixels_without_antialiasing() {
        let backend = allocate_glyph_rasterizer_backend_from_glyph_outline_source(
            create_rectangle_glyph_outline_source(0.0, 0.0, 2.6, 1.0, 3.0),
        );
        let options = GlyphRasterizeOptions {
            antialiasing: Some(GlyphAntialiasing::None),
            ..create_test_glyph_rasterize_options(1.0)
        };
        let raster = (backend.rasterize)(0x41, &options).unwrap();
        assert!(
            raster
                .pixels
                .chunks_exact(4)
                .all(|pixel| pixel[3] == 0 || pixel[3] == 0xff)
        );
        // Pixel centres 0.5, 1.5 and 2.5 fall inside the 2.6-wide rectangle.
        let covered = raster
            .pixels
            .chunks_exact(4)
            .filter(|pixel| pixel[3] == 0xff)
            .count();
        assert_eq!(covered, 3);
        let greyscale =
            (backend.rasterize)(0x41, &create_test_glyph_rasterize_options(1.0)).unwrap();
        assert!(
            greyscale
                .pixels
                .chunks_exact(4)
                .any(|pixel| pixel[3] > 0 && pixel[3] < 0xff)
        );
    }

    #[test]
    fn shifts_the_outline_right_by_a_subpixel_offset_and_rejects_offsets_outside_a_pixel() {
        let backend = allocate_glyph_rasterizer_backend_from_glyph_outline_source(
            create_rectangle_glyph_outline_source(0.0, 0.0, 1.0, 1.0, 1.0),
        );
        let options = |offset: f32| GlyphRasterizeOptions {
            subpixel_offset_x: Some(offset),
            ..create_test_glyph_rasterize_options(1.0)
        };
        let raster = (backend.rasterize)(0x41, &options(0.5)).unwrap();
        let rows = read_raster_alpha_rows(&raster);
        let row = rows
            .iter()
            .find(|row| row.iter().any(|alpha| *alpha > 0))
            .unwrap();
        let inked: Vec<(i32, u8)> = row
            .iter()
            .enumerate()
            .filter(|(_, alpha)| **alpha > 0)
            .map(|(column, alpha)| (raster.bearing_x + column as i32, *alpha))
            .collect();
        assert_eq!(inked, vec![(0, 0x80), (1, 0x80)]);
        assert!((backend.rasterize)(0x41, &options(1.0)).is_none());
        assert!((backend.rasterize)(0x41, &options(-0.25)).is_none());
        assert!((backend.rasterize)(0x41, &options(f32::NAN)).is_none());
    }

    #[test]
    fn maps_codepoints_and_rasterizes_design_unit_outlines_at_the_requested_em_size() {
        let backend = allocate_glyph_rasterizer_backend_from_glyph_outline_source(
            create_test_glyph_outline_source(),
        );
        let raster = (backend.rasterize)(0x41, &create_test_glyph_rasterize_options(20.0)).unwrap();
        assert_eq!(raster.advance, 12.0);
        assert_eq!(raster.bearing_x, -3);
        assert_eq!(raster.bearing_y, 17);
        assert_eq!(raster.width, 14);
        assert_eq!(raster.height, 22);
        assert!(
            raster
                .pixels
                .iter()
                .enumerate()
                .any(|(index, value)| index % 4 == 3 && *value == 0xff)
        );
        assert_eq!(raster.pixels[3], 0);
    }

    #[test]
    fn preserves_the_exact_bound_outline_source_as_provider_identity() {
        let source = create_test_glyph_outline_source();
        let backend = allocate_glyph_rasterizer_backend_from_glyph_outline_source(source.clone());
        let provider = backend
            .provider
            .clone()
            .downcast::<GlyphOutlineSource>()
            .unwrap();
        assert!(Arc::ptr_eq(&source, &provider));
    }

    #[test]
    fn places_the_pixel_grid_from_exact_design_unit_bounds_past_two_to_the_24() {
        // 2^24 + 1 has no f32 form: narrowed bounds would floor to 2^24 and shift the bearing by one.
        let edge = 16_777_217.0_f64;
        assert_ne!(edge as f32 as f64, edge);
        let source = Arc::new(create_glyph_outline_source(
            Arc::new(move |out, _glyph_index| {
                append_path_move_to(out, edge, 0.0);
                append_path_line_to(out, edge + 2.0, 0.0);
                append_path_line_to(out, edge + 2.0, 2.0);
                append_path_line_to(out, edge, 2.0);
                append_path_close(out);
                return true;
            }),
            Arc::new(|_glyph_index| 1.0),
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
        let backend = allocate_glyph_rasterizer_backend_from_glyph_outline_source(source);
        let raster = (backend.rasterize)(0x41, &create_test_glyph_rasterize_options(1.0)).unwrap();
        assert_eq!(raster.bearing_x, 16_777_216);
        assert_eq!(raster.width, 4);
    }

    #[test]
    fn rasterizes_fractional_coverage_with_the_four_by_four_rounding_rule() {
        let source = Arc::new(create_glyph_outline_source(
            Arc::new(|out, _glyph_index| {
                append_path_move_to(out, 0.0, 0.0);
                append_path_line_to(out, 0.5, 0.0);
                append_path_line_to(out, 0.5, 1.0);
                append_path_line_to(out, 0.0, 1.0);
                append_path_close(out);
                return true;
            }),
            Arc::new(|_glyph_index| 1.0),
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
        let backend = allocate_glyph_rasterizer_backend_from_glyph_outline_source(source);
        let raster = (backend.rasterize)(0x41, &create_test_glyph_rasterize_options(1.0)).unwrap();
        let covered_pixel = (1 * raster.width as usize + 1) * 4;
        assert_eq!(raster.pixels[covered_pixel], 0xff);
        assert_eq!(raster.pixels[covered_pixel + 3], 128);
    }

    #[test]
    fn returns_a_zero_area_raster_with_an_advance_for_an_empty_glyph() {
        let backend = allocate_glyph_rasterizer_backend_from_glyph_outline_source(
            create_test_glyph_outline_source(),
        );
        let raster = (backend.rasterize)(0x20, &create_test_glyph_rasterize_options(20.0)).unwrap();
        assert_eq!(raster.advance, 5.0);
        assert_eq!(raster.bearing_x, 0);
        assert_eq!(raster.bearing_y, 0);
        assert_eq!(raster.height, 0);
        assert!(raster.pixels.is_empty());
        assert_eq!(raster.width, 0);
    }

    #[test]
    fn returns_null_for_missing_glyphs_invalid_scales_and_nonfinite_advances() {
        let backend = allocate_glyph_rasterizer_backend_from_glyph_outline_source(
            create_test_glyph_outline_source(),
        );
        assert!((backend.rasterize)(0x42, &create_test_glyph_rasterize_options(20.0)).is_none());
        assert!((backend.rasterize)(0x41, &create_test_glyph_rasterize_options(0.0)).is_none());
        assert!(
            (backend.rasterize)(0x41, &create_test_glyph_rasterize_options(f32::NAN)).is_none()
        );
        assert!(
            (backend.rasterize)(0x41, &create_test_glyph_rasterize_options(f32::INFINITY))
                .is_none()
        );

        let source = Arc::new(create_glyph_outline_source(
            Arc::new(|_out, _glyph_index| true),
            Arc::new(|_glyph_index| f32::NAN),
            Arc::new(|_code_point| 0),
            {
                let metrics = Arc::new(GlyphOutlineMetrics {
                    ascent: 1.0,
                    descent: 1.0,
                    line_gap: 0.0,
                    units_per_em: 1.0,
                });
                Arc::new(move || Arc::clone(&metrics))
            },
        ));
        let backend = allocate_glyph_rasterizer_backend_from_glyph_outline_source(source);
        assert!((backend.rasterize)(0x41, &create_test_glyph_rasterize_options(1.0)).is_none());
    }

    #[test]
    fn returns_null_when_the_source_rejects_the_mapped_outline() {
        let source = Arc::new(create_glyph_outline_source(
            Arc::new(|_out, _glyph_index| false),
            Arc::new(|_glyph_index| 10.0),
            Arc::new(|_code_point| 0),
            {
                let metrics = Arc::new(GlyphOutlineMetrics {
                    ascent: 1.0,
                    descent: 1.0,
                    line_gap: 0.0,
                    units_per_em: 1.0,
                });
                Arc::new(move || Arc::clone(&metrics))
            },
        ));
        let backend = allocate_glyph_rasterizer_backend_from_glyph_outline_source(source);
        assert!((backend.rasterize)(0x41, &create_test_glyph_rasterize_options(1.0)).is_none());
    }

    #[test]
    fn returns_scaled_outline_metrics_to_the_consumer() {
        let backend = allocate_glyph_rasterizer_backend_from_glyph_outline_source(
            create_test_glyph_outline_source(),
        );
        assert_eq!(
            backend.measure_metrics.as_ref().unwrap()(&create_test_glyph_rasterize_options(20.0)),
            Some(GlyphMetrics {
                ascent: 16.0,
                descent: 4.0,
                line_gap: 2.0,
            })
        );
    }

    #[test]
    fn sentinels_metrics_and_rasters_for_an_invalid_design_unit_scale() {
        let source = Arc::new(create_glyph_outline_source(
            Arc::new(|_out, _glyph_index| true),
            Arc::new(|_glyph_index| 10.0),
            Arc::new(|_code_point| 0),
            {
                let metrics = Arc::new(GlyphOutlineMetrics {
                    ascent: 1.0,
                    descent: 1.0,
                    line_gap: 0.0,
                    units_per_em: 0.0,
                });
                Arc::new(move || Arc::clone(&metrics))
            },
        ));
        let backend = allocate_glyph_rasterizer_backend_from_glyph_outline_source(source);
        let options = create_test_glyph_rasterize_options(20.0);
        assert!(backend.measure_metrics.as_ref().unwrap()(&options).is_none());
        assert!((backend.rasterize)(0x41, &options).is_none());
    }
}

mod create_glyph_outline_source {
    use super::*;
    use flight_entity::{get_entity_uid, set_entity_uid};
    use flight_path::create_path;

    #[test]
    fn constructs_an_entity_and_retains_all_original_callback_and_metrics_identities() {
        let metrics = Arc::new(GlyphOutlineMetrics {
            ascent: 9.0,
            descent: 2.0,
            line_gap: 1.0,
            units_per_em: 16.0,
        });
        let retained = Arc::clone(&metrics);
        let outline: Arc<dyn Fn(&mut flight_path::Path, i32) -> bool + Send + Sync> =
            Arc::new(|_, glyph| glyph == 3);
        let advance: Arc<dyn Fn(i32) -> f32 + Send + Sync> = Arc::new(|glyph| glyph as f32 + 1.0);
        let index: Arc<dyn Fn(u32) -> i32 + Send + Sync> =
            Arc::new(|codepoint| codepoint as i32 - 1);
        let metrics_callback: Arc<dyn Fn() -> Arc<GlyphOutlineMetrics> + Send + Sync> =
            Arc::new(move || Arc::clone(&retained));
        let mut source = create_glyph_outline_source(
            Arc::clone(&outline),
            Arc::clone(&advance),
            Arc::clone(&index),
            Arc::clone(&metrics_callback),
        );
        set_entity_uid(&mut source, "caller-source".to_string());
        assert_eq!(get_entity_uid(&mut source), "caller-source");
        assert!(Arc::ptr_eq(&outline, &source.get_glyph_outline));
        assert!(Arc::ptr_eq(&advance, &source.get_glyph_outline_advance));
        assert!(Arc::ptr_eq(
            &index,
            &source.get_glyph_outline_index_for_code_point
        ));
        assert!(Arc::ptr_eq(
            &metrics_callback,
            &source.get_glyph_outline_metrics
        ));
        assert!((source.get_glyph_outline)(
            &mut create_path(Some(flight_path::PathWinding::NonZero)),
            3
        ));
        assert_eq!((source.get_glyph_outline_advance)(3), 4.0);
        assert_eq!((source.get_glyph_outline_index_for_code_point)(4), 3);
        let first = (source.get_glyph_outline_metrics)();
        let second = (source.get_glyph_outline_metrics)();
        assert!(Arc::ptr_eq(&metrics, &first));
        assert!(Arc::ptr_eq(&first, &second));
        let source = Arc::new(source);
        let backend =
            allocate_glyph_rasterizer_backend_from_glyph_outline_source(Arc::clone(&source));
        let provider = backend.provider.downcast::<GlyphOutlineSource>().unwrap();
        assert!(Arc::ptr_eq(&source, &provider));
    }
}

mod initialize_glyph_outline_source {
    use super::*;
    use flight_entity::{allocate_entity, get_entity_uid, set_entity_uid};

    #[test]
    fn initializes_allocated_entities_and_rebinds_callbacks_without_replacing_runtime() {
        let fixture = create_test_glyph_outline_source();
        let mut source: GlyphOutlineSource = allocate_entity();
        set_entity_uid(&mut source, "retained-runtime".to_string());
        initialize_glyph_outline_source(
            &mut source,
            Arc::clone(&fixture.get_glyph_outline),
            Arc::clone(&fixture.get_glyph_outline_advance),
            Arc::clone(&fixture.get_glyph_outline_index_for_code_point),
            Arc::clone(&fixture.get_glyph_outline_metrics),
        );
        assert_eq!(get_entity_uid(&mut source), "retained-runtime");
        assert_eq!((source.get_glyph_outline_advance)(0), 600.0);
        assert!(Arc::ptr_eq(
            &(source.get_glyph_outline_metrics)(),
            &(fixture.get_glyph_outline_metrics)()
        ));
        let metrics = Arc::new(GlyphOutlineMetrics {
            ascent: 1.0,
            descent: 2.0,
            line_gap: 3.0,
            units_per_em: 4.0,
        });
        let retained = Arc::clone(&metrics);
        initialize_glyph_outline_source(
            &mut source,
            Arc::new(|_, _| false),
            Arc::new(|_| 7.0),
            Arc::new(|_| -1),
            Arc::new(move || Arc::clone(&retained)),
        );
        assert_eq!(get_entity_uid(&mut source), "retained-runtime");
        assert_eq!((source.get_glyph_outline_advance)(0), 7.0);
        assert!(Arc::ptr_eq(&metrics, &(source.get_glyph_outline_metrics)()));
    }
}

mod initialize_glyph_rasterizer_backend_from_glyph_outline_source {
    use super::*;

    #[test]
    fn is_the_construction_initializer_of_allocate() {
        let source = create_test_glyph_outline_source();
        let mut backend = HostGlyphRasterizerCapability {
            measure_metrics: None,
            provider: Arc::new(()),
            rasterize: Arc::new(|_code_point, _options| None),
        };
        initialize_glyph_rasterizer_backend_from_glyph_outline_source(&mut backend, source.clone());
        let provider = backend
            .provider
            .clone()
            .downcast::<GlyphOutlineSource>()
            .unwrap();
        assert!(Arc::ptr_eq(&source, &provider));
        assert!((backend.rasterize)(0x41, &create_test_glyph_rasterize_options(20.0)).is_some());
    }
}
