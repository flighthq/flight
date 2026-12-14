use flight_entity::Ref;
use flight_font_formats::{
    SyntheticFontOptions, create_synthetic_font, empty_synthetic_glyph, square_synthetic_glyph,
};
use flight_host::Canvas2DContext;
use flight_host_canvas::*;
use flight_host_text::{
    TextHost, create_text_host, get_text_host_glyph_capabilities, load_font_bytes_with_text_host,
};
use flight_surface::{CanvasSurface, SurfaceRef, allocate_surface};

// A text host with family `square` registered: `A` is a 700-unit square on the baseline with a
// 600-unit advance in a 1000-unit em, so at 20px it covers 14x14 pixels and advances 12. A space is
// inkless with a 250-unit advance (5 pixels at 20px).
fn create_square_text_host() -> TextHost {
    let host = create_text_host(None);
    let font = create_synthetic_font(Some(&SyntheticFontOptions {
        advances: Some(vec![500.0, 600.0, 250.0]),
        codepoints: Some(vec![(32.0, 2.0), (65.0, 1.0)]),
        glyphs: Some(vec![
            empty_synthetic_glyph(),
            square_synthetic_glyph(700.0),
            empty_synthetic_glyph(),
        ]),
        units_per_em: Some(1_000.0),
        charstrings: None,
        cid: None,
        flavor: None,
        omit_table: None,
    }));
    assert!(load_font_bytes_with_text_host(&host, "square", &font, None).is_some());
    return host;
}

fn covered_rows(host: &NativeCanvasHost, surface: &Ref<CanvasSurface>, x: u32) -> Vec<u32> {
    let erased: SurfaceRef = surface.clone();
    let mut pixels = Vec::new();
    let (width, height) = read_native_canvas_surface_pixels(&mut pixels, host, &erased).unwrap();
    return (0..height)
        .filter(|y| pixels[((y * width + x) * 4 + 3) as usize] != 0)
        .collect();
}

fn get_rightmost_covered_column(
    host: &NativeCanvasHost,
    surface: &Ref<CanvasSurface>,
    y: u32,
) -> Option<u32> {
    let erased: SurfaceRef = surface.clone();
    let mut pixels = Vec::new();
    let (width, _) = read_native_canvas_surface_pixels(&mut pixels, host, &erased).unwrap();
    return (0..width)
        .rev()
        .find(|x| pixels[((y * width + x) * 4 + 3) as usize] != 0);
}

fn create_surface(host: &NativeCanvasHost, width: f64, height: f64) -> Ref<CanvasSurface> {
    let capability = get_native_canvas_host_capability(host);
    return (capability.create_surface)(width, height).expect("the host allocates the surface");
}

fn context(surface: &Ref<CanvasSurface>) -> std::sync::Arc<dyn Canvas2DContext> {
    return surface.read().unwrap().context.handle.clone();
}

fn pixel(host: &NativeCanvasHost, surface: &Ref<CanvasSurface>, x: u32, y: u32) -> [u8; 4] {
    let erased: SurfaceRef = surface.clone();
    let mut pixels = Vec::new();
    let (width, _) = read_native_canvas_surface_pixels(&mut pixels, host, &erased).unwrap();
    let at = ((y * width + x) * 4) as usize;
    return [pixels[at], pixels[at + 1], pixels[at + 2], pixels[at + 3]];
}

mod create_native_canvas_host {
    use super::*;

    #[test]
    fn draws_and_measures_no_text_without_glyphs() {
        let host = create_native_canvas_host(None);
        let surface = create_surface(&host, 8.0, 8.0);
        let ctx = context(&surface);
        ctx.set_font("8px sans-serif");
        ctx.fill_text("A", 0.0, 8.0);
        assert_eq!(ctx.measure_text("A").width, 0.0);
        assert!(covered_rows(&host, &surface, 2).is_empty());
    }

    #[test]
    fn has_no_windowed_drawables() {
        let host = create_native_canvas_host(None);
        let capability = get_native_canvas_host_capability(&host);
        let window = flight_app::create_app_window();
        assert!((capability.create)(&window, 4.0, 4.0, None).is_none());
    }

    #[test]
    fn creates_transparent_surfaces_truncated_to_whole_pixels() {
        let host = create_native_canvas_host(None);
        let surface = create_surface(&host, 3.9, 2.2);
        let erased: SurfaceRef = surface.clone();
        let mut pixels = Vec::new();
        assert_eq!(
            read_native_canvas_surface_pixels(&mut pixels, &host, &erased),
            Some((3, 2))
        );
        assert!(pixels.iter().all(|&byte| byte == 0));
    }

    #[test]
    fn refuses_extents_under_one_pixel_or_not_finite() {
        let host = create_native_canvas_host(None);
        let capability = get_native_canvas_host_capability(&host);
        for (width, height) in [
            (0.0, 4.0),
            (4.0, 0.5),
            (-2.0, 4.0),
            (f64::NAN, 4.0),
            (4.0, f64::INFINITY),
        ] {
            assert!((capability.create_surface)(width, height).is_none());
        }
    }

    #[test]
    fn reports_the_drawable_extent_until_destroyed() {
        let host = create_native_canvas_host(None);
        let surface = create_surface(&host, 7.9, 3.0);
        let ctx = context(&surface);
        assert_eq!((ctx.get_canvas_width(), ctx.get_canvas_height()), (7, 3));
        let capability = get_native_canvas_host_capability(&host);
        (capability.destroy_surface)(&surface);
        assert_eq!((ctx.get_canvas_width(), ctx.get_canvas_height()), (0, 0));
    }

    #[test]
    fn destroyed_surfaces_read_and_draw_nothing() {
        let host = create_native_canvas_host(None);
        let capability = get_native_canvas_host_capability(&host);
        let surface = create_surface(&host, 2.0, 2.0);
        let ctx = context(&surface);
        (capability.destroy_surface)(&surface);
        ctx.fill_rect(0.0, 0.0, 2.0, 2.0);
        let erased: SurfaceRef = surface.clone();
        assert_eq!(
            read_native_canvas_surface_pixels(&mut Vec::new(), &host, &erased),
            None
        );
        (capability.release)(&erased);
    }
}

mod create_native_canvas_image_source {
    use super::*;

    #[test]
    fn copies_straight_alpha_rows_that_contexts_draw() {
        let host = create_native_canvas_host(None);
        let pixels = [255, 0, 0, 255, 0, 0, 255, 128];
        let image = create_native_canvas_image_source(&host, 2, 1, &pixels).unwrap();
        let surface = create_surface(&host, 4.0, 2.0);
        let ctx = context(&surface);
        ctx.draw_image(&image, 1.0, 1.0);
        assert_eq!(pixel(&host, &surface, 1, 1), [255, 0, 0, 255]);
        assert_eq!(pixel(&host, &surface, 2, 1), [0, 0, 255, 128]);
        assert_eq!(pixel(&host, &surface, 0, 0), [0, 0, 0, 0]);
        assert_eq!(pixel(&host, &surface, 3, 1), [0, 0, 0, 0]);
    }

    #[test]
    fn refuses_pixels_that_do_not_match_the_extent() {
        let host = create_native_canvas_host(None);
        assert!(create_native_canvas_image_source(&host, 2, 2, &[0; 12]).is_none());
        assert!(create_native_canvas_image_source(&host, 0, 0, &[]).is_none());
    }
}

mod get_native_canvas_host_capabilities {
    use super::*;

    #[test]
    fn fills_the_context_slot_with_the_lent_capability() {
        let host = create_native_canvas_host(None);
        let capabilities = get_native_canvas_host_capabilities(&host);
        let context = capabilities.context.as_ref().unwrap();
        assert!(std::sync::Arc::ptr_eq(
            &context.provider,
            &get_native_canvas_host_capability(&host).provider
        ));
    }
}

mod get_native_canvas_host_capability {
    use super::*;

    #[test]
    fn acquires_contexts_only_for_its_own_surfaces() {
        let host = create_native_canvas_host(None);
        let capability = get_native_canvas_host_capability(&host);
        let surface: SurfaceRef = create_surface(&host, 2.0, 2.0);
        assert!((capability.acquire)(&surface, None).is_some());
        let foreign: SurfaceRef = allocate_surface::<CanvasSurface>(None);
        assert!((capability.acquire)(&foreign, None).is_none());
        let other = create_native_canvas_host(None);
        let theirs: SurfaceRef = create_surface(&other, 2.0, 2.0);
        assert!((capability.acquire)(&theirs, None).is_none());
    }

    #[test]
    fn rasterizes_text_on_the_device_grid_with_a_requested_text_raster() {
        let text = create_square_text_host();
        let host = create_native_canvas_host(Some(get_text_host_glyph_capabilities(&text)));
        let capability = get_native_canvas_host_capability(&host);
        let surface = create_surface(&host, 48.0, 32.0);
        let lent: SurfaceRef = surface.clone();
        let ctx = context(&surface);
        let mut raster = flight_surface::create_canvas_text_raster();
        raster.fractional_positioning = false;
        raster.hinting = flight_font::GlyphHinting::None;
        assert!(flight_surface::set_canvas_text_raster(
            capability, &lent, &raster
        ));
        // At scale 2 the 10px `A` rasterizes as a 14-pixel device square; a pen at user x 1.25 is
        // device x 2.5, which positioning-off snaps to column 3, with no partial column.
        ctx.set_font("10px square");
        ctx.set_transform(2.0, 0.0, 0.0, 2.0, 0.0, 0.0);
        ctx.fill_text("A", 1.25, 10.0);
        assert_eq!(pixel(&host, &surface, 2, 12)[3], 0);
        assert_eq!(pixel(&host, &surface, 3, 12)[3], 255);
        assert_eq!(pixel(&host, &surface, 16, 12)[3], 255);
        assert_eq!(pixel(&host, &surface, 17, 12)[3], 0);
        assert_eq!(
            covered_rows(&host, &surface, 5),
            (6..20).collect::<Vec<_>>()
        );
        // Positioning on keeps the half pixel: columns 2 and 16 are each half covered.
        ctx.clear_rect(0.0, 0.0, 48.0, 32.0);
        raster.fractional_positioning = true;
        assert!(flight_surface::set_canvas_text_raster(
            capability, &lent, &raster
        ));
        ctx.fill_text("A", 1.25, 10.0);
        assert_eq!(pixel(&host, &surface, 2, 12)[3], 128);
        assert_eq!(pixel(&host, &surface, 3, 12)[3], 255);
        assert_eq!(pixel(&host, &surface, 16, 12)[3], 128);
    }

    #[test]
    fn sets_the_text_raster_only_of_its_own_surfaces() {
        let host = create_native_canvas_host(None);
        let capability = get_native_canvas_host_capability(&host);
        let raster = flight_surface::create_canvas_text_raster();
        let other = create_native_canvas_host(None);
        let foreign: SurfaceRef = create_surface(&other, 2.0, 2.0);
        assert!(!flight_surface::set_canvas_text_raster(
            capability, &foreign, &raster
        ));
        let lent: SurfaceRef = create_surface(&host, 2.0, 2.0);
        assert!(flight_surface::set_canvas_text_raster(
            capability, &lent, &raster
        ));
        let mut explanation = flight_surface::create_canvas_text_raster_explanation();
        flight_surface::explain_canvas_text_raster(&mut explanation, capability, &raster);
        assert_eq!(
            explanation.reason,
            flight_surface::CanvasTextRasterExplanationReason::Applied
        );
        assert!(explanation.unsupported.is_empty());
    }
}

mod get_native_canvas_image_source_extent {
    use super::*;

    #[test]
    fn reads_a_surface_extent_live_and_none_once_destroyed() {
        let host = create_native_canvas_host(None);
        let capability = get_native_canvas_host_capability(&host);
        let surface = create_surface(&host, 4.0, 2.0);
        let erased: SurfaceRef = surface.clone();
        let image = get_native_canvas_surface_image_source(capability, &erased).unwrap();
        assert_eq!(get_native_canvas_image_source_extent(&image), Some((4, 2)));
        (capability.destroy_surface)(&surface);
        assert_eq!(get_native_canvas_image_source_extent(&image), None);
    }

    #[test]
    fn has_none_for_a_source_that_is_not_a_native_canvas() {
        let host = create_native_canvas_host(None);
        let foreign = flight_host::HostImageSource {
            provider: get_native_canvas_host_capability(&host).provider.clone(),
            handle: std::sync::Arc::new(()),
        };
        assert_eq!(get_native_canvas_image_source_extent(&foreign), None);
    }
}

mod get_native_canvas_surface_image_source {
    use super::*;

    #[test]
    fn draws_a_surface_live_scaled_and_cropped() {
        let host = create_native_canvas_host(None);
        let source = create_surface(&host, 4.0, 4.0);
        let erased: SurfaceRef = source.clone();
        let image = get_native_canvas_surface_image_source(
            get_native_canvas_host_capability(&host),
            &erased,
        )
        .unwrap();
        let target = create_surface(&host, 8.0, 8.0);
        context(&source).set_fill_style("#00ff00");
        context(&source).fill_rect(2.0, 2.0, 2.0, 2.0);
        let ctx = context(&target);
        ctx.set_image_smoothing_enabled(false);
        ctx.draw_image_region(&image, 2.0, 2.0, 4.0, 4.0, 0.0, 0.0, 8.0, 8.0);
        // The source rectangle clips to the 4x4 image, so only its 2x2 green corner lands, at
        // twice its size.
        assert_eq!(pixel(&host, &target, 0, 0), [0, 255, 0, 255]);
        assert_eq!(pixel(&host, &target, 3, 3), [0, 255, 0, 255]);
        assert_eq!(pixel(&host, &target, 4, 4), [0, 0, 0, 0]);
    }

    #[test]
    fn draws_a_surface_onto_itself() {
        let host = create_native_canvas_host(None);
        let surface = create_surface(&host, 4.0, 2.0);
        let erased: SurfaceRef = surface.clone();
        let image = get_native_canvas_surface_image_source(
            get_native_canvas_host_capability(&host),
            &erased,
        )
        .unwrap();
        let ctx = context(&surface);
        ctx.set_fill_style("#ff0000");
        ctx.fill_rect(0.0, 0.0, 2.0, 2.0);
        ctx.draw_image(&image, 2.0, 0.0);
        assert_eq!(pixel(&host, &surface, 3, 1), [255, 0, 0, 255]);
    }

    #[test]
    fn has_none_for_foreign_surfaces() {
        let host = create_native_canvas_host(None);
        let other = create_native_canvas_host(None);
        let foreign: SurfaceRef = create_surface(&other, 2.0, 2.0);
        assert!(
            get_native_canvas_surface_image_source(
                get_native_canvas_host_capability(&host),
                &foreign
            )
            .is_none()
        );
        let bare: SurfaceRef = allocate_surface::<CanvasSurface>(None);
        assert!(
            get_native_canvas_surface_image_source(get_native_canvas_host_capability(&host), &bare)
                .is_none()
        );
    }
}

mod read_native_canvas_image_source_pixels {
    use super::*;

    #[test]
    fn reads_what_was_drawn_after_the_source_was_lent() {
        let host = create_native_canvas_host(None);
        let capability = get_native_canvas_host_capability(&host);
        let surface = create_surface(&host, 2.0, 1.0);
        let erased: SurfaceRef = surface.clone();
        let image = get_native_canvas_surface_image_source(capability, &erased).unwrap();
        context(&surface).set_fill_style("#0000ff");
        context(&surface).fill_rect(1.0, 0.0, 1.0, 1.0);
        let mut out = Vec::new();
        assert_eq!(
            read_native_canvas_image_source_pixels(&mut out, &image),
            Some((2, 1))
        );
        assert_eq!(out, [0, 0, 0, 0, 0, 0, 255, 255]);
    }

    #[test]
    fn reads_nothing_once_the_surface_is_destroyed() {
        let host = create_native_canvas_host(None);
        let capability = get_native_canvas_host_capability(&host);
        let surface = create_surface(&host, 2.0, 1.0);
        let erased: SurfaceRef = surface.clone();
        let image = get_native_canvas_surface_image_source(capability, &erased).unwrap();
        (capability.destroy_surface)(&surface);
        let mut out = vec![7];
        assert_eq!(
            read_native_canvas_image_source_pixels(&mut out, &image),
            None
        );
        assert_eq!(out, [7]);
    }
}

mod read_native_canvas_surface_pixels {
    use super::*;

    #[test]
    fn fills_rectangles_with_css_colors_and_global_alpha() {
        let host = create_native_canvas_host(None);
        let surface = create_surface(&host, 8.0, 4.0);
        let ctx = context(&surface);
        ctx.set_fill_style("rgba(255,0,0,1)");
        ctx.fill_rect(0.0, 0.0, 4.0, 4.0);
        ctx.set_fill_style("#0000ff");
        ctx.set_global_alpha(0.5);
        ctx.fill_rect(4.0, 0.0, 4.0, 4.0);
        assert_eq!(pixel(&host, &surface, 1, 1), [255, 0, 0, 255]);
        assert_eq!(pixel(&host, &surface, 6, 2), [0, 0, 255, 128]);
    }

    #[test]
    fn keeps_the_previous_style_for_an_unparseable_color() {
        let host = create_native_canvas_host(None);
        let surface = create_surface(&host, 2.0, 2.0);
        let ctx = context(&surface);
        ctx.set_fill_style("#00ff00");
        ctx.set_fill_style("not a color");
        ctx.set_fill_style("#12345");
        ctx.fill_rect(0.0, 0.0, 2.0, 2.0);
        assert_eq!(pixel(&host, &surface, 0, 0), [0, 255, 0, 255]);
    }

    #[test]
    fn transforms_restores_and_clears() {
        let host = create_native_canvas_host(None);
        let surface = create_surface(&host, 8.0, 8.0);
        let ctx = context(&surface);
        ctx.set_fill_style("#ffffff");
        ctx.save();
        ctx.set_transform(2.0, 0.0, 0.0, 2.0, 4.0, 4.0);
        ctx.set_fill_style("#ff0000");
        ctx.fill_rect(0.0, 0.0, 2.0, 2.0);
        ctx.restore();
        ctx.fill_rect(0.0, 0.0, 2.0, 2.0);
        assert_eq!(pixel(&host, &surface, 6, 6), [255, 0, 0, 255]);
        assert_eq!(pixel(&host, &surface, 1, 1), [255, 255, 255, 255]);
        ctx.clear_rect(5.0, 5.0, 3.0, 3.0);
        assert_eq!(pixel(&host, &surface, 6, 6), [0, 0, 0, 0]);
        assert_eq!(pixel(&host, &surface, 4, 4), [255, 0, 0, 255]);
    }

    #[test]
    fn clips_to_the_current_path_until_restore() {
        let host = create_native_canvas_host(None);
        let surface = create_surface(&host, 8.0, 8.0);
        let ctx = context(&surface);
        ctx.save();
        ctx.begin_path();
        ctx.rect(2.0, 2.0, 4.0, 4.0);
        ctx.clip("nonzero");
        ctx.set_fill_style("#00ff00");
        ctx.fill_rect(0.0, 0.0, 8.0, 8.0);
        ctx.restore();
        assert_eq!(pixel(&host, &surface, 3, 3), [0, 255, 0, 255]);
        assert_eq!(pixel(&host, &surface, 0, 0), [0, 0, 0, 0]);
        ctx.set_fill_style("#0000ff");
        ctx.fill_rect(0.0, 0.0, 1.0, 1.0);
        assert_eq!(pixel(&host, &surface, 0, 0), [0, 0, 255, 255]);
    }

    #[test]
    fn clips_with_the_requested_fill_rule() {
        let host = create_native_canvas_host(None);
        let surface = create_surface(&host, 8.0, 8.0);
        let ctx = context(&surface);
        for (rule, inner) in [("evenodd", [0, 0, 0, 0]), ("nonzero", [0, 255, 0, 255])] {
            ctx.clear_rect(0.0, 0.0, 8.0, 8.0);
            ctx.save();
            ctx.begin_path();
            ctx.rect(0.0, 0.0, 8.0, 8.0);
            ctx.rect(2.0, 2.0, 4.0, 4.0);
            ctx.clip(rule);
            ctx.set_fill_style("#00ff00");
            ctx.fill_rect(0.0, 0.0, 8.0, 8.0);
            ctx.restore();
            assert_eq!(pixel(&host, &surface, 0, 0), [0, 255, 0, 255]);
            assert_eq!(pixel(&host, &surface, 4, 4), inner);
        }
        ctx.save();
        ctx.begin_path();
        ctx.rect(0.0, 0.0, 1.0, 1.0);
        ctx.clip("unknown");
        ctx.set_fill_style("#0000ff");
        ctx.fill_rect(0.0, 0.0, 8.0, 8.0);
        ctx.restore();
        assert_eq!(pixel(&host, &surface, 4, 4), [0, 0, 255, 255]);
    }

    #[test]
    fn strokes_paths_and_rectangles_with_the_line_width() {
        let host = create_native_canvas_host(None);
        let surface = create_surface(&host, 10.0, 10.0);
        let ctx = context(&surface);
        ctx.set_stroke_style("rgb(255,0,0)");
        ctx.set_line_width(2.0);
        ctx.begin_path();
        ctx.move_to(0.0, 5.0);
        ctx.line_to(10.0, 5.0);
        ctx.stroke();
        assert_eq!(pixel(&host, &surface, 3, 4), [255, 0, 0, 255]);
        assert_eq!(pixel(&host, &surface, 3, 2), [0, 0, 0, 0]);
        ctx.set_stroke_style("#0000ff");
        ctx.stroke_rect(1.0, 1.0, 8.0, 2.0);
        assert_eq!(pixel(&host, &surface, 0, 2), [0, 0, 255, 255]);
    }

    #[test]
    fn fills_text_from_registered_faces_on_the_alphabetic_baseline() {
        let text = create_square_text_host();
        let host = create_native_canvas_host(Some(get_text_host_glyph_capabilities(&text)));
        let surface = create_surface(&host, 40.0, 24.0);
        let ctx = context(&surface);
        ctx.set_font("20px square, serif");
        ctx.set_fill_style("#ff0000");
        ctx.fill_text("AA", 2.0, 20.0);
        assert_eq!(pixel(&host, &surface, 5, 10), [255, 0, 0, 255]);
        assert_eq!(pixel(&host, &surface, 26, 10), [255, 0, 0, 255]);
        assert_eq!(pixel(&host, &surface, 30, 10), [0, 0, 0, 0]);
        assert_eq!(
            covered_rows(&host, &surface, 5),
            (6..20).collect::<Vec<_>>()
        );
        assert_eq!(ctx.measure_text("AA").width, 24.0);
        assert_eq!(ctx.measure_text("A?A").width, 24.0);
    }

    #[test]
    fn synthesizes_bold_and_italic_when_the_registered_family_has_only_a_regular_face() {
        let text = create_square_text_host();
        let host = create_native_canvas_host(Some(get_text_host_glyph_capabilities(&text)));
        let surface = create_surface(&host, 40.0, 24.0);
        let ctx = context(&surface);
        ctx.set_font("italic bold 20px square, serif");
        ctx.set_fill_style("#ff0000");
        ctx.fill_text("AA", 2.0, 20.0);
        // Bold widens each advance and glyph by one pixel at 20px; italic leans the top row 3 pixels right
        // of the bottom row, so the second glyph's ink ends at x 29 on the baseline row and x 32 on top.
        assert_eq!(ctx.measure_text("AA").width, 26.0);
        assert_eq!(get_rightmost_covered_column(&host, &surface, 19), Some(29));
        assert_eq!(get_rightmost_covered_column(&host, &surface, 6), Some(32));
    }

    #[test]
    fn aligns_and_raises_text_and_keeps_the_previous_font_for_an_unparseable_one() {
        let text = create_square_text_host();
        let host = create_native_canvas_host(Some(get_text_host_glyph_capabilities(&text)));
        let surface = create_surface(&host, 40.0, 40.0);
        let ctx = context(&surface);
        ctx.set_font("20px 'square'");
        ctx.set_font("square");
        ctx.set_font("20 square");
        ctx.set_text_align("end");
        ctx.fill_text("A", 30.0, 20.0);
        assert_eq!(pixel(&host, &surface, 19, 10), [0, 0, 0, 255]);
        assert_eq!(pixel(&host, &surface, 17, 10), [0, 0, 0, 0]);
        ctx.clear_rect(0.0, 0.0, 40.0, 40.0);
        ctx.set_text_align("left");
        ctx.set_text_baseline("top");
        ctx.fill_text("A", 2.0, 0.0);
        let rows = covered_rows(&host, &surface, 5);
        assert!(!rows.is_empty() && rows[0] > 0);
        ctx.clear_rect(0.0, 0.0, 40.0, 40.0);
        ctx.set_text_baseline("alphabetic");
        ctx.fill_text("A", 2.0, 0.0);
        assert!(covered_rows(&host, &surface, 5).is_empty());
    }

    #[test]
    fn fills_text_through_the_transform_global_alpha_and_clip() {
        let text = create_square_text_host();
        let host = create_native_canvas_host(Some(get_text_host_glyph_capabilities(&text)));
        let surface = create_surface(&host, 40.0, 40.0);
        let ctx = context(&surface);
        ctx.set_font("10px square");
        ctx.set_fill_style("#0000ff");
        ctx.set_global_alpha(0.5);
        ctx.set_transform(2.0, 0.0, 0.0, 2.0, 0.0, 0.0);
        ctx.save();
        ctx.begin_path();
        ctx.rect(0.0, 0.0, 4.0, 20.0);
        ctx.clip("nonzero");
        ctx.fill_text("A", 1.0, 10.0);
        ctx.restore();
        assert_eq!(pixel(&host, &surface, 5, 14), [0, 0, 255, 128]);
        assert_eq!(pixel(&host, &surface, 12, 14), [0, 0, 0, 0]);
    }

    #[test]
    fn fills_a_counterclockwise_zero_to_full_turn_arc_as_a_whole_circle() {
        let host = create_native_canvas_host(None);
        let surface = create_surface(&host, 20.0, 20.0);
        let ctx = context(&surface);
        ctx.begin_path();
        ctx.arc(10.0, 10.0, 8.0, 0.0, std::f64::consts::TAU, true);
        ctx.fill("nonzero");
        assert_eq!(pixel(&host, &surface, 10, 10), [0, 0, 0, 255]);
        assert_eq!(pixel(&host, &surface, 10, 3), [0, 0, 0, 255]);
        assert_eq!(pixel(&host, &surface, 3, 3), [0, 0, 0, 0]);
    }

    #[test]
    fn fills_ellipses_curves_and_round_rects() {
        let host = create_native_canvas_host(None);
        let surface = create_surface(&host, 40.0, 20.0);
        let ctx = context(&surface);
        ctx.begin_path();
        ctx.ellipse(10.0, 10.0, 8.0, 3.0, 0.0, 0.0, std::f64::consts::TAU, false);
        ctx.fill("nonzero");
        assert_eq!(pixel(&host, &surface, 16, 10), [0, 0, 0, 255]);
        assert_eq!(pixel(&host, &surface, 10, 15), [0, 0, 0, 0]);
        ctx.begin_path();
        ctx.round_rect(20.0, 0.0, 20.0, 20.0, 8.0);
        ctx.fill("nonzero");
        assert_eq!(pixel(&host, &surface, 30, 10), [0, 0, 0, 255]);
        assert_eq!(pixel(&host, &surface, 20, 0), [0, 0, 0, 0]);
        ctx.clear_rect(0.0, 0.0, 40.0, 20.0);
        ctx.begin_path();
        ctx.move_to(0.0, 20.0);
        ctx.quadratic_curve_to(10.0, 0.0, 20.0, 20.0);
        ctx.bezier_curve_to(25.0, 0.0, 35.0, 0.0, 40.0, 20.0);
        ctx.close_path();
        ctx.fill("nonzero");
        assert_eq!(pixel(&host, &surface, 10, 15), [0, 0, 0, 255]);
        assert_eq!(pixel(&host, &surface, 10, 5), [0, 0, 0, 0]);
        assert_eq!(pixel(&host, &surface, 30, 15), [0, 0, 0, 255]);
    }

    #[test]
    fn fills_under_the_fill_rule_and_rejects_unknown_rules() {
        let host = create_native_canvas_host(None);
        let surface = create_surface(&host, 20.0, 20.0);
        let ctx = context(&surface);
        ctx.begin_path();
        ctx.rect(0.0, 0.0, 20.0, 20.0);
        ctx.rect(5.0, 5.0, 10.0, 10.0);
        ctx.fill("sideways");
        assert_eq!(pixel(&host, &surface, 2, 2), [0, 0, 0, 0]);
        ctx.fill("evenodd");
        assert_eq!(pixel(&host, &surface, 2, 2), [0, 0, 0, 255]);
        assert_eq!(pixel(&host, &surface, 10, 10), [0, 0, 0, 0]);
        ctx.fill("nonzero");
        assert_eq!(pixel(&host, &surface, 10, 10), [0, 0, 0, 255]);
    }

    #[test]
    fn keeps_a_built_path_in_place_when_the_transform_changes_before_the_fill() {
        let host = create_native_canvas_host(None);
        let surface = create_surface(&host, 20.0, 20.0);
        let ctx = context(&surface);
        ctx.set_transform(1.0, 0.0, 0.0, 1.0, 10.0, 0.0);
        ctx.transform(2.0, 0.0, 0.0, 2.0, 0.0, 0.0);
        let current = ctx.get_transform();
        assert_eq!(
            (current.a, current.d, current.e, current.f),
            (2.0, 2.0, 10.0, 0.0)
        );
        ctx.begin_path();
        ctx.rect(0.0, 0.0, 2.0, 2.0);
        ctx.set_transform(1.0, 0.0, 0.0, 1.0, 0.0, 0.0);
        ctx.fill("nonzero");
        assert_eq!(pixel(&host, &surface, 12, 2), [0, 0, 0, 255]);
        assert_eq!(pixel(&host, &surface, 1, 1), [0, 0, 0, 0]);
    }

    #[test]
    fn strokes_with_caps_joins_and_the_transform_at_stroke_time() {
        let host = create_native_canvas_host(None);
        let surface = create_surface(&host, 20.0, 20.0);
        let ctx = context(&surface);
        ctx.begin_path();
        ctx.move_to(5.0, 5.0);
        ctx.line_to(15.0, 5.0);
        ctx.set_line_width(2.0);
        ctx.set_line_cap("square");
        ctx.set_line_join("round");
        ctx.set_miter_limit(4.0);
        ctx.stroke();
        assert_eq!(pixel(&host, &surface, 4, 5), [0, 0, 0, 255]);
        assert_eq!(pixel(&host, &surface, 3, 5), [0, 0, 0, 0]);
        ctx.clear_rect(0.0, 0.0, 20.0, 20.0);
        ctx.set_line_cap("butt");
        ctx.set_transform(1.0, 0.0, 0.0, 4.0, 0.0, 0.0);
        ctx.stroke();
        assert_eq!(pixel(&host, &surface, 10, 8), [0, 0, 0, 255]);
        assert_eq!(pixel(&host, &surface, 4, 5), [0, 0, 0, 0]);
    }

    #[test]
    fn composites_bounded_operators_inside_the_drawing() {
        let host = create_native_canvas_host(None);
        let surface = create_surface(&host, 4.0, 1.0);
        let ctx = context(&surface);
        ctx.set_fill_style("#ff0000");
        ctx.fill_rect(0.0, 0.0, 4.0, 1.0);
        ctx.set_global_composite_operation("destination-out");
        ctx.fill_rect(0.0, 0.0, 1.0, 1.0);
        ctx.set_global_composite_operation("lighter");
        ctx.set_fill_style("#0000ff");
        ctx.fill_rect(1.0, 0.0, 1.0, 1.0);
        // An unknown operator keeps `lighter`, so green adds to the red.
        ctx.set_global_composite_operation("bogus");
        ctx.set_fill_style("#00ff00");
        ctx.fill_rect(2.0, 0.0, 1.0, 1.0);
        assert_eq!(pixel(&host, &surface, 0, 0), [0, 0, 0, 0]);
        assert_eq!(pixel(&host, &surface, 1, 0), [255, 0, 255, 255]);
        assert_eq!(pixel(&host, &surface, 2, 0), [255, 255, 0, 255]);
        assert_eq!(pixel(&host, &surface, 3, 0), [255, 0, 0, 255]);
    }

    #[test]
    fn clears_outside_the_drawing_for_unbounded_operators_inside_the_clip() {
        let host = create_native_canvas_host(None);
        let surface = create_surface(&host, 4.0, 1.0);
        let ctx = context(&surface);
        ctx.set_fill_style("#ff0000");
        ctx.fill_rect(0.0, 0.0, 4.0, 1.0);
        ctx.begin_path();
        ctx.rect(0.0, 0.0, 3.0, 1.0);
        ctx.clip("nonzero");
        ctx.set_global_composite_operation("source-in");
        ctx.set_fill_style("#0000ff");
        ctx.fill_rect(0.0, 0.0, 1.0, 1.0);
        assert_eq!(pixel(&host, &surface, 0, 0), [0, 0, 255, 255]);
        assert_eq!(pixel(&host, &surface, 1, 0), [0, 0, 0, 0]);
        assert_eq!(pixel(&host, &surface, 3, 0), [255, 0, 0, 255]);
        ctx.set_global_composite_operation("copy");
        ctx.set_fill_style("rgba(0, 255, 0, 0.5)");
        ctx.fill_rect(1.0, 0.0, 1.0, 1.0);
        assert_eq!(pixel(&host, &surface, 0, 0), [0, 0, 0, 0]);
        assert_eq!(pixel(&host, &surface, 1, 0)[3], 128);
    }

    #[test]
    fn gets_and_puts_image_data_ignoring_state() {
        let host = create_native_canvas_host(None);
        let surface = create_surface(&host, 3.0, 2.0);
        let ctx = context(&surface);
        ctx.set_global_alpha(0.5);
        ctx.set_transform(1.0, 0.0, 0.0, 1.0, 1.0, 1.0);
        ctx.put_image_data(&[10, 20, 30, 255, 40, 50, 60, 255], 2, 1, -1, 1);
        ctx.put_image_data(&[1, 2, 3], 1, 1, 0, 0);
        let mut out = Vec::new();
        assert!(ctx.get_image_data(&mut out, -1, 1, 3, 1));
        assert_eq!(out, [0, 0, 0, 0, 40, 50, 60, 255, 0, 0, 0, 0]);
        assert_eq!(pixel(&host, &surface, 0, 0), [0, 0, 0, 0]);
        assert!(!ctx.get_image_data(&mut out, 0, 0, 0, 1));
    }

    #[test]
    fn smooths_scaled_images_unless_disabled() {
        let host = create_native_canvas_host(None);
        let pixels = [0, 0, 0, 255, 255, 255, 255, 255];
        let image = create_native_canvas_image_source(&host, 2, 1, &pixels).unwrap();
        let surface = create_surface(&host, 8.0, 2.0);
        let ctx = context(&surface);
        ctx.draw_image_region(&image, 0.0, 0.0, 2.0, 1.0, 0.0, 0.0, 8.0, 1.0);
        ctx.set_image_smoothing_enabled(false);
        ctx.draw_image_region(&image, 0.0, 0.0, 2.0, 1.0, 0.0, 1.0, 8.0, 1.0);
        let smoothed = pixel(&host, &surface, 3, 0)[0];
        assert!(smoothed > 0 && smoothed < 255, "{smoothed}");
        assert_eq!(pixel(&host, &surface, 3, 1), [0, 0, 0, 255]);
        assert_eq!(pixel(&host, &surface, 4, 1), [255, 255, 255, 255]);
    }

    #[test]
    fn fills_linear_gradients_in_user_space_with_live_stops() {
        let host = create_native_canvas_host(None);
        let surface = create_surface(&host, 10.0, 1.0);
        let ctx = context(&surface);
        let gradient = ctx.create_linear_gradient(0.0, 0.0, 10.0, 0.0);
        ctx.set_fill_style_gradient(&gradient);
        // Stops added after the style is set still paint; bad offsets and colors add nothing.
        gradient.handle.add_color_stop(0.0, "#ff0000");
        gradient.handle.add_color_stop(1.0, "#0000ff");
        gradient.handle.add_color_stop(1.5, "#00ff00");
        gradient.handle.add_color_stop(0.5, "nope");
        ctx.fill_rect(0.0, 0.0, 10.0, 1.0);
        let left = pixel(&host, &surface, 0, 0);
        let right = pixel(&host, &surface, 9, 0);
        assert!(left[0] > 200 && left[2] < 40, "{left:?}");
        assert!(right[2] > 200 && right[0] < 40, "{right:?}");
        assert_eq!(left[1], 0);
    }

    #[test]
    fn maps_gradients_through_the_transform_at_paint_time() {
        let host = create_native_canvas_host(None);
        let surface = create_surface(&host, 10.0, 1.0);
        let ctx = context(&surface);
        let gradient = ctx.create_linear_gradient(0.0, 0.0, 5.0, 0.0);
        gradient.handle.add_color_stop(0.0, "#ff0000");
        gradient.handle.add_color_stop(0.5, "#ff0000");
        gradient.handle.add_color_stop(0.5, "#0000ff");
        ctx.set_fill_style_gradient(&gradient);
        ctx.begin_path();
        ctx.rect(0.0, 0.0, 10.0, 1.0);
        // The path was built at identity; the fill paints the gradient doubled in width.
        ctx.set_transform(2.0, 0.0, 0.0, 1.0, 0.0, 0.0);
        ctx.fill("nonzero");
        assert_eq!(pixel(&host, &surface, 4, 0), [255, 0, 0, 255]);
        assert_eq!(pixel(&host, &surface, 5, 0), [0, 0, 255, 255]);
    }

    #[test]
    fn paints_degenerate_and_empty_gradients_as_nothing_and_one_stop_as_its_color() {
        let host = create_native_canvas_host(None);
        let surface = create_surface(&host, 3.0, 1.0);
        let ctx = context(&surface);
        let empty = ctx.create_linear_gradient(0.0, 0.0, 3.0, 0.0);
        ctx.set_fill_style_gradient(&empty);
        ctx.fill_rect(0.0, 0.0, 1.0, 1.0);
        let point = ctx.create_linear_gradient(1.0, 0.0, 1.0, 0.0);
        point.handle.add_color_stop(0.0, "#ff0000");
        ctx.set_fill_style_gradient(&point);
        ctx.fill_rect(1.0, 0.0, 1.0, 1.0);
        let single = ctx.create_radial_gradient(f64::NAN, 0.0, 0.0, 0.0, 0.0, 1.0);
        single.handle.add_color_stop(0.3, "#00ff00");
        let solid = ctx.create_linear_gradient(0.0, 0.0, 1.0, 0.0);
        solid.handle.add_color_stop(0.3, "#00ff00");
        ctx.set_fill_style_gradient(&single);
        ctx.fill_rect(0.0, 0.0, 3.0, 1.0);
        assert_eq!(pixel(&host, &surface, 0, 0), [0, 0, 0, 0]);
        assert_eq!(pixel(&host, &surface, 1, 0), [0, 0, 0, 0]);
        ctx.set_fill_style_gradient(&solid);
        ctx.fill_rect(2.0, 0.0, 1.0, 1.0);
        assert_eq!(pixel(&host, &surface, 2, 0), [0, 255, 0, 255]);
    }

    #[test]
    fn fills_radial_gradients_from_a_focal_point_and_between_concentric_circles() {
        let host = create_native_canvas_host(None);
        let surface = create_surface(&host, 21.0, 2.0);
        let ctx = context(&surface);
        let focal = ctx.create_radial_gradient(10.5, 0.5, 0.0, 10.5, 0.5, 10.0);
        focal.handle.add_color_stop(0.0, "#ffffff");
        focal.handle.add_color_stop(1.0, "#000000");
        ctx.set_fill_style_gradient(&focal);
        ctx.fill_rect(0.0, 0.0, 21.0, 1.0);
        assert!(pixel(&host, &surface, 10, 0)[0] > 240);
        assert!(pixel(&host, &surface, 5, 0)[0] > 100 && pixel(&host, &surface, 5, 0)[0] < 155);
        assert!(pixel(&host, &surface, 0, 0)[0] < 15);
        // Between radii 5 and 10, the inside of the inner circle pads with the first stop.
        let ring = ctx.create_radial_gradient(10.5, 1.5, 5.0, 10.5, 1.5, 10.0);
        ring.handle.add_color_stop(0.0, "#ffffff");
        ring.handle.add_color_stop(1.0, "#000000");
        ctx.set_fill_style_gradient(&ring);
        ctx.fill_rect(0.0, 1.0, 21.0, 1.0);
        assert_eq!(pixel(&host, &surface, 8, 1), [255, 255, 255, 255]);
        let middle = pixel(&host, &surface, 3, 1)[0];
        assert!(middle > 100 && middle < 155, "{middle}");
    }

    #[test]
    fn strokes_with_gradients_and_fills_text_with_patterns() {
        let text_host = create_square_text_host();
        let glyphs = get_text_host_glyph_capabilities(&text_host);
        let host = create_native_canvas_host(Some(&glyphs));
        let tile = create_native_canvas_image_source(&host, 1, 1, &[0, 255, 0, 255]).unwrap();
        let surface = create_surface(&host, 20.0, 20.0);
        let ctx = context(&surface);
        let pattern = ctx.create_pattern(&tile, "repeat").unwrap();
        ctx.set_fill_style_pattern(&pattern);
        ctx.set_font("20px square");
        ctx.fill_text("A", 0.0, 20.0);
        assert_eq!(pixel(&host, &surface, 5, 15), [0, 255, 0, 255]);
        assert_eq!(pixel(&host, &surface, 5, 2), [0, 0, 0, 0]);
        let gradient = ctx.create_linear_gradient(0.0, 0.0, 0.0, 1.0);
        gradient.handle.add_color_stop(0.0, "#0000ff");
        ctx.set_stroke_style_gradient(&gradient);
        ctx.set_line_width(2.0);
        ctx.begin_path();
        ctx.move_to(0.0, 1.0);
        ctx.line_to(20.0, 1.0);
        ctx.stroke();
        assert_eq!(pixel(&host, &surface, 10, 1), [0, 0, 255, 255]);
    }

    #[test]
    fn repeats_patterns_along_the_axes_its_repetition_names() {
        let host = create_native_canvas_host(None);
        let pixels = [255, 0, 0, 255, 0, 0, 255, 255];
        let tile = create_native_canvas_image_source(&host, 2, 1, &pixels).unwrap();
        let surface = create_surface(&host, 6.0, 3.0);
        let ctx = context(&surface);
        assert!(ctx.create_pattern(&tile, "sideways").is_none());
        let repeat_x = ctx.create_pattern(&tile, "repeat-x").unwrap();
        ctx.set_fill_style_pattern(&repeat_x);
        ctx.fill_rect(0.0, 0.0, 6.0, 3.0);
        assert_eq!(pixel(&host, &surface, 4, 0), [255, 0, 0, 255]);
        assert_eq!(pixel(&host, &surface, 5, 0), [0, 0, 255, 255]);
        assert_eq!(pixel(&host, &surface, 4, 1), [0, 0, 0, 0]);
        ctx.clear_rect(0.0, 0.0, 6.0, 3.0);
        let once = ctx.create_pattern(&tile, "no-repeat").unwrap();
        ctx.set_stroke_style_pattern(&once);
        ctx.set_fill_style_pattern(&once);
        ctx.set_transform(1.0, 0.0, 0.0, 1.0, 2.0, 1.0);
        ctx.fill_rect(-2.0, -1.0, 6.0, 3.0);
        assert_eq!(pixel(&host, &surface, 2, 1), [255, 0, 0, 255]);
        assert_eq!(pixel(&host, &surface, 3, 1), [0, 0, 255, 255]);
        assert_eq!(pixel(&host, &surface, 4, 1), [0, 0, 0, 0]);
        assert_eq!(pixel(&host, &surface, 2, 2), [0, 0, 0, 0]);
    }

    #[test]
    fn ignores_gradients_and_patterns_another_provider_made() {
        let host = create_native_canvas_host(None);
        let surface = create_surface(&host, 1.0, 1.0);
        let ctx = context(&surface);
        let foreign = flight_host::CanvasPattern {
            provider: std::sync::Arc::new(()),
            handle: std::sync::Arc::new(1_u8),
        };
        ctx.set_fill_style("#00ff00");
        ctx.set_fill_style_pattern(&foreign);
        ctx.fill_rect(0.0, 0.0, 1.0, 1.0);
        assert_eq!(pixel(&host, &surface, 0, 0), [0, 255, 0, 255]);
    }

    #[test]
    fn blurs_drawings_through_the_filter_in_device_pixels() {
        let host = create_native_canvas_host(None);
        let surface = create_surface(&host, 21.0, 21.0);
        let ctx = context(&surface);
        ctx.set_filter("blur(2px)");
        ctx.set_transform(4.0, 0.0, 0.0, 4.0, 0.0, 0.0);
        ctx.set_fill_style("#ff0000");
        ctx.fill_rect(2.0, 2.0, 1.25, 1.25);
        let center = pixel(&host, &surface, 10, 10);
        assert!(center[3] > 128 && center[3] < 255, "{center:?}");
        assert!(center[0] >= 250 && center[1] == 0, "{center:?}");
        assert!(pixel(&host, &surface, 5, 10)[3] > 0);
        assert_eq!(pixel(&host, &surface, 0, 0), [0, 0, 0, 0]);
    }

    #[test]
    fn maps_colors_through_the_filter_functions() {
        let host = create_native_canvas_host(None);
        let surface = create_surface(&host, 8.0, 1.0);
        let ctx = context(&surface);
        let cases = [
            ("grayscale(100%)", "#ff0000"),
            ("invert(1)", "#ff0000"),
            ("brightness(50%)", "#ff0000"),
            ("contrast(0)", "#ff0000"),
            ("opacity(0.5)", "#ff0000"),
            ("sepia(1)", "#ffffff"),
            ("saturate(0) brightness(2)", "#808080"),
            ("hue-rotate(0deg)", "#ff0000"),
        ];
        for (index, (filter, color)) in cases.iter().enumerate() {
            ctx.set_filter(filter);
            ctx.set_fill_style(color);
            ctx.fill_rect(index as f64, 0.0, 1.0, 1.0);
        }
        assert_eq!(pixel(&host, &surface, 0, 0), [54, 54, 54, 255]);
        assert_eq!(pixel(&host, &surface, 1, 0), [0, 255, 255, 255]);
        assert_eq!(pixel(&host, &surface, 2, 0), [128, 0, 0, 255]);
        assert_eq!(pixel(&host, &surface, 3, 0), [128, 128, 128, 255]);
        assert_eq!(pixel(&host, &surface, 4, 0)[3], 128);
        assert_eq!(pixel(&host, &surface, 5, 0), [255, 255, 239, 255]);
        assert_eq!(pixel(&host, &surface, 6, 0), [255, 255, 255, 255]);
        assert_eq!(pixel(&host, &surface, 7, 0), [255, 0, 0, 255]);
    }

    #[test]
    fn draws_drop_shadows_with_the_color_first_or_last() {
        let host = create_native_canvas_host(None);
        let surface = create_surface(&host, 6.0, 2.0);
        let ctx = context(&surface);
        ctx.set_fill_style("#ff0000");
        ctx.set_filter("drop-shadow(3px 0px rgba(0, 0, 255, 1))");
        ctx.fill_rect(0.0, 0.0, 2.0, 1.0);
        ctx.set_filter("drop-shadow(#00ff00 3px 0px 0px)");
        ctx.fill_rect(0.0, 1.0, 2.0, 1.0);
        assert_eq!(pixel(&host, &surface, 0, 0), [255, 0, 0, 255]);
        assert_eq!(pixel(&host, &surface, 3, 0), [0, 0, 255, 255]);
        assert_eq!(pixel(&host, &surface, 2, 0), [0, 0, 0, 0]);
        assert_eq!(pixel(&host, &surface, 4, 1), [0, 255, 0, 255]);
        assert_eq!(pixel(&host, &surface, 5, 1), [0, 0, 0, 0]);
    }

    #[test]
    fn keeps_the_previous_filter_for_an_unparseable_one_and_clears_it_with_none() {
        let host = create_native_canvas_host(None);
        let surface = create_surface(&host, 3.0, 1.0);
        let ctx = context(&surface);
        ctx.set_fill_style("#ff0000");
        ctx.set_filter("invert(1)");
        for bad in ["url(#glow)", "blur(-1px)", "blur(2)", "glow(1)", "invert(1"] {
            ctx.set_filter(bad);
        }
        ctx.fill_rect(0.0, 0.0, 1.0, 1.0);
        ctx.set_filter("none");
        ctx.fill_rect(1.0, 0.0, 1.0, 1.0);
        assert_eq!(pixel(&host, &surface, 0, 0), [0, 255, 255, 255]);
        assert_eq!(pixel(&host, &surface, 1, 0), [255, 0, 0, 255]);
    }

    #[test]
    fn filters_before_the_clip_and_the_operator() {
        let host = create_native_canvas_host(None);
        let surface = create_surface(&host, 6.0, 1.0);
        let ctx = context(&surface);
        ctx.set_fill_style("#0000ff");
        ctx.fill_rect(0.0, 0.0, 6.0, 1.0);
        ctx.begin_path();
        ctx.rect(0.0, 0.0, 4.0, 1.0);
        ctx.clip("nonzero");
        ctx.set_filter("drop-shadow(2px 0px #00ff00)");
        ctx.set_global_composite_operation("source-in");
        ctx.set_fill_style("#ff0000");
        ctx.fill_rect(0.0, 0.0, 1.0, 1.0);
        assert_eq!(pixel(&host, &surface, 0, 0), [255, 0, 0, 255]);
        assert_eq!(pixel(&host, &surface, 1, 0), [0, 0, 0, 0]);
        assert_eq!(pixel(&host, &surface, 2, 0), [0, 255, 0, 255]);
        assert_eq!(pixel(&host, &surface, 3, 0), [0, 0, 0, 0]);
        assert_eq!(pixel(&host, &surface, 5, 0), [0, 0, 255, 255]);
    }

    #[test]
    fn measures_advances_with_letter_and_word_spacing() {
        let text_host = create_square_text_host();
        let glyphs = get_text_host_glyph_capabilities(&text_host);
        let host = create_native_canvas_host(Some(&glyphs));
        let surface = create_surface(&host, 4.0, 4.0);
        let ctx = context(&surface);
        ctx.set_font("20px square");
        assert_eq!(ctx.measure_text("A A").width, 29.0);
        ctx.set_letter_spacing("2px");
        assert_eq!(ctx.measure_text("A A").width, 35.0);
        ctx.set_letter_spacing("0.5em");
        ctx.set_letter_spacing("2");
        ctx.set_word_spacing("3pt");
        assert_eq!(ctx.measure_text("A A").width, 63.0);
        ctx.set_letter_spacing("0");
        ctx.set_word_spacing("-1px");
        assert_eq!(ctx.measure_text("A A").width, 28.0);
    }

    #[test]
    fn spaces_drawn_glyphs_as_it_measures_them() {
        let text_host = create_square_text_host();
        let glyphs = get_text_host_glyph_capabilities(&text_host);
        let host = create_native_canvas_host(Some(&glyphs));
        let surface = create_surface(&host, 40.0, 20.0);
        let ctx = context(&surface);
        ctx.set_font("20px square");
        ctx.set_letter_spacing("6px");
        ctx.fill_text("AA", 0.0, 20.0);
        // The first glyph inks columns 0 to 13; the second starts one advance plus the spacing in,
        // at 18.
        assert!(!covered_rows(&host, &surface, 13).is_empty());
        assert!(covered_rows(&host, &surface, 16).is_empty());
        assert!(!covered_rows(&host, &surface, 18).is_empty());
    }

    #[test]
    fn aligns_start_and_end_by_direction() {
        let text_host = create_square_text_host();
        let glyphs = get_text_host_glyph_capabilities(&text_host);
        let host = create_native_canvas_host(Some(&glyphs));
        let surface = create_surface(&host, 40.0, 20.0);
        let ctx = context(&surface);
        ctx.set_font("20px square");
        ctx.set_direction("rtl");
        ctx.set_direction("sideways");
        ctx.fill_text("A", 20.0, 20.0);
        assert!(!covered_rows(&host, &surface, 9).is_empty());
        assert!(covered_rows(&host, &surface, 22).is_empty());
        ctx.clear_rect(0.0, 0.0, 40.0, 20.0);
        ctx.set_text_align("end");
        ctx.fill_text("A", 20.0, 20.0);
        assert!(!covered_rows(&host, &surface, 21).is_empty());
        assert!(covered_rows(&host, &surface, 9).is_empty());
        ctx.clear_rect(0.0, 0.0, 40.0, 20.0);
        ctx.set_direction("inherit");
        ctx.set_text_align("right");
        ctx.fill_text("A", 20.0, 20.0);
        assert!(!covered_rows(&host, &surface, 9).is_empty());
    }

    #[test]
    fn measures_ink_and_font_extents_from_the_text_baseline() {
        let text_host = create_square_text_host();
        let glyphs = get_text_host_glyph_capabilities(&text_host);
        let host = create_native_canvas_host(Some(&glyphs));
        let surface = create_surface(&host, 4.0, 4.0);
        let ctx = context(&surface);
        ctx.set_font("20px square");
        let alphabetic = ctx.measure_text("A");
        assert_eq!(alphabetic.actual_bounding_box_ascent, 14.0);
        assert_eq!(alphabetic.actual_bounding_box_descent, 0.0);
        assert!(alphabetic.font_bounding_box_ascent > 0.0);
        ctx.set_text_baseline("top");
        let top = ctx.measure_text("A");
        assert_eq!(top.font_bounding_box_ascent, 0.0);
        let ascent = alphabetic.font_bounding_box_ascent;
        assert_eq!(top.actual_bounding_box_ascent, 14.0 - ascent);
        assert_eq!(
            top.font_bounding_box_descent,
            alphabetic.font_bounding_box_descent + ascent
        );
        let space = ctx.measure_text(" ");
        assert_eq!(space.actual_bounding_box_ascent, 0.0);
        assert_eq!(space.width, 5.0);
    }
}
