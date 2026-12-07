use flight_entity::Ref;
use flight_host::Canvas2DContext;
use flight_host_canvas::*;
use flight_surface::{CanvasSurface, SurfaceRef, allocate_surface};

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
    fn has_no_windowed_drawables() {
        let host = create_native_canvas_host();
        let capability = get_native_canvas_host_capability(&host);
        let window = flight_app::create_app_window();
        assert!((capability.create)(&window, 4.0, 4.0, None).is_none());
    }

    #[test]
    fn creates_transparent_surfaces_truncated_to_whole_pixels() {
        let host = create_native_canvas_host();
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
        let host = create_native_canvas_host();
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
    fn destroyed_surfaces_read_and_draw_nothing() {
        let host = create_native_canvas_host();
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

mod get_native_canvas_host_capabilities {
    use super::*;

    #[test]
    fn fills_the_context_slot_with_the_lent_capability() {
        let host = create_native_canvas_host();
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
        let host = create_native_canvas_host();
        let capability = get_native_canvas_host_capability(&host);
        let surface: SurfaceRef = create_surface(&host, 2.0, 2.0);
        assert!((capability.acquire)(&surface, None).is_some());
        let foreign: SurfaceRef = allocate_surface::<CanvasSurface>(None);
        assert!((capability.acquire)(&foreign, None).is_none());
        let other = create_native_canvas_host();
        let theirs: SurfaceRef = create_surface(&other, 2.0, 2.0);
        assert!((capability.acquire)(&theirs, None).is_none());
    }
}

mod read_native_canvas_surface_pixels {
    use super::*;

    #[test]
    fn fills_rectangles_with_css_colors_and_global_alpha() {
        let host = create_native_canvas_host();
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
        let host = create_native_canvas_host();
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
        let host = create_native_canvas_host();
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
        let host = create_native_canvas_host();
        let surface = create_surface(&host, 8.0, 8.0);
        let ctx = context(&surface);
        ctx.save();
        ctx.begin_path();
        ctx.rect(2.0, 2.0, 4.0, 4.0);
        ctx.clip();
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
    fn strokes_paths_and_rectangles_with_the_line_width() {
        let host = create_native_canvas_host();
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
}
