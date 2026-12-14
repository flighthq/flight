//! flight-compiler: target-native

use std::sync::{Arc, Mutex};

use flight_app::contract::{AppWindow, create_app_window};
use flight_entity::Ref;
use flight_host::{
    Canvas2DContext, CanvasRenderingContext2D, CanvasTextMetrics, CanvasTransform,
    NativeSurfaceHandle,
};
use flight_surface::contract::*;

#[derive(Debug)]
struct ContextMarker;

// The marker context is identified by its Arc, never drawn through.
struct GradientMarker;

impl flight_host::Canvas2DGradient for GradientMarker {
    fn add_color_stop(&self, _offset: f64, _color: &str) {}
}

impl Canvas2DContext for ContextMarker {
    fn arc(
        &self,
        _x: f64,
        _y: f64,
        _radius: f64,
        _start_angle: f64,
        _end_angle: f64,
        _counterclockwise: bool,
    ) {
    }
    fn begin_path(&self) {}
    fn bezier_curve_to(&self, _cp1x: f64, _cp1y: f64, _cp2x: f64, _cp2y: f64, _x: f64, _y: f64) {}
    fn clear_rect(&self, _x: f64, _y: f64, _width: f64, _height: f64) {}
    fn clip(&self, _fill_rule: &str) {}
    fn close_path(&self) {}
    fn create_linear_gradient(
        &self,
        _x0: f64,
        _y0: f64,
        _x1: f64,
        _y1: f64,
    ) -> flight_host::CanvasGradient {
        return flight_host::CanvasGradient {
            provider: Arc::new(()),
            handle: Arc::new(GradientMarker),
        };
    }
    fn create_pattern(
        &self,
        _image: &flight_host::HostImageSource,
        _repetition: &str,
    ) -> Option<flight_host::CanvasPattern> {
        return None;
    }
    fn create_radial_gradient(
        &self,
        _x0: f64,
        _y0: f64,
        _r0: f64,
        _x1: f64,
        _y1: f64,
        _r1: f64,
    ) -> flight_host::CanvasGradient {
        return flight_host::CanvasGradient {
            provider: Arc::new(()),
            handle: Arc::new(GradientMarker),
        };
    }
    fn draw_image(&self, _image: &flight_host::HostImageSource, _dx: f64, _dy: f64) {}
    fn draw_image_region(
        &self,
        _image: &flight_host::HostImageSource,
        _sx: f64,
        _sy: f64,
        _sw: f64,
        _sh: f64,
        _dx: f64,
        _dy: f64,
        _dw: f64,
        _dh: f64,
    ) {
    }
    fn ellipse(
        &self,
        _x: f64,
        _y: f64,
        _radius_x: f64,
        _radius_y: f64,
        _rotation: f64,
        _start_angle: f64,
        _end_angle: f64,
        _counterclockwise: bool,
    ) {
    }
    fn fill(&self, _fill_rule: &str) {}
    fn fill_rect(&self, _x: f64, _y: f64, _width: f64, _height: f64) {}
    fn fill_text(&self, _text: &str, _x: f64, _y: f64) {}
    fn get_canvas_height(&self) -> u32 {
        return 0;
    }
    fn get_canvas_width(&self) -> u32 {
        return 0;
    }
    fn get_image_data(&self, _out: &mut Vec<u8>, _x: i32, _y: i32, _w: u32, _h: u32) -> bool {
        return false;
    }
    fn get_transform(&self) -> CanvasTransform {
        return CanvasTransform {
            a: 1.0,
            b: 0.0,
            c: 0.0,
            d: 1.0,
            e: 0.0,
            f: 0.0,
        };
    }
    fn line_to(&self, _x: f64, _y: f64) {}
    fn measure_text(&self, _text: &str) -> CanvasTextMetrics {
        return CanvasTextMetrics {
            actual_bounding_box_ascent: 0.0,
            actual_bounding_box_descent: 0.0,
            font_bounding_box_ascent: 0.0,
            font_bounding_box_descent: 0.0,
            width: 0.0,
        };
    }
    fn move_to(&self, _x: f64, _y: f64) {}
    fn put_image_data(&self, _data: &[u8], _width: u32, _height: u32, _dx: i32, _dy: i32) {}
    fn quadratic_curve_to(&self, _cpx: f64, _cpy: f64, _x: f64, _y: f64) {}
    fn rect(&self, _x: f64, _y: f64, _width: f64, _height: f64) {}
    fn restore(&self) {}
    fn round_rect(&self, _x: f64, _y: f64, _width: f64, _height: f64, _radius: f64) {}
    fn save(&self) {}
    fn set_direction(&self, _value: &str) {}
    fn set_fill_style(&self, _style: &str) {}
    fn set_fill_style_gradient(&self, _gradient: &flight_host::CanvasGradient) {}
    fn set_fill_style_pattern(&self, _pattern: &flight_host::CanvasPattern) {}
    fn set_filter(&self, _filter: &str) {}
    fn set_font(&self, _font: &str) {}
    fn set_global_alpha(&self, _alpha: f32) {}
    fn set_global_composite_operation(&self, _operation: &str) {}
    fn set_image_smoothing_enabled(&self, _enabled: bool) {}
    fn set_image_smoothing_quality(&self, _quality: &str) {}
    fn set_letter_spacing(&self, _value: &str) {}
    fn set_line_cap(&self, _cap: &str) {}
    fn set_line_join(&self, _join: &str) {}
    fn set_line_width(&self, _width: f64) {}
    fn set_miter_limit(&self, _limit: f64) {}
    fn set_stroke_style(&self, _style: &str) {}
    fn set_stroke_style_gradient(&self, _gradient: &flight_host::CanvasGradient) {}
    fn set_stroke_style_pattern(&self, _pattern: &flight_host::CanvasPattern) {}
    fn set_text_align(&self, _align: &str) {}
    fn set_text_baseline(&self, _baseline: &str) {}
    fn set_transform(&self, _a: f64, _b: f64, _c: f64, _d: f64, _e: f64, _f: f64) {}
    fn set_word_spacing(&self, _value: &str) {}
    fn stroke(&self) {}
    fn stroke_rect(&self, _x: f64, _y: f64, _width: f64, _height: f64) {}
    fn transform(&self, _a: f64, _b: f64, _c: f64, _d: f64, _e: f64, _f: f64) {}
}

fn context() -> CanvasRenderingContext2D {
    return CanvasRenderingContext2D {
        provider: Arc::new(()),
        handle: Arc::new(ContextMarker),
    };
}

fn native(value: &'static str) -> Option<NativeSurfaceHandle> {
    return Some(NativeSurfaceHandle {
        provider: Arc::new(()),
        handle: Arc::new(value),
    });
}

fn app_window() -> Ref<AppWindow> {
    return create_app_window();
}

pub(crate) fn capability(
    create_handle: Option<NativeSurfaceHandle>,
    acquired_context: Option<CanvasRenderingContext2D>,
    created: Arc<Mutex<Vec<(Ref<AppWindow>, f64, f64)>>>,
    acquired: Arc<Mutex<Vec<SurfaceRef>>>,
    released: Arc<Mutex<Vec<SurfaceRef>>>,
) -> HostCanvasCapability {
    let create_recorded = created.clone();
    let acquire_recorded = acquired.clone();
    return HostCanvasCapability {
        provider: Arc::new(()),
        acquire: Arc::new(
            move |surface: &SurfaceRef, _options: Option<&CanvasRenderingContext2DSettings>| {
                acquire_recorded.lock().unwrap().push(surface.clone());
                return acquired_context.clone();
            },
        ),
        create: Arc::new(
            move |window: &Ref<AppWindow>,
                  width: f64,
                  height: f64,
                  _options: Option<&CanvasRenderingContext2DSettings>| {
                create_recorded
                    .lock()
                    .unwrap()
                    .push((window.clone(), width, height));
                return create_handle.clone();
            },
        ),
        create_surface: Arc::new(|_width: f64, _height: f64| None),
        destroy_surface: Arc::new(|_surface: &Ref<CanvasSurface>| {}),
        release: Arc::new(move |surface: &SurfaceRef| {
            released.lock().unwrap().push(surface.clone());
        }),
        set_text_raster: None,
    };
}

mod create_canvas_surface {
    use super::*;

    #[test]
    fn passes_the_device_pixel_extent_to_the_host_exactly() {
        // The device-pixel extent is a TS Number carried as f64 until the host writes its device
        // storage. 16777217 and 16777219 are integers an f32 lane cannot hold: it would pass
        // 16777216 and 16777220.
        let created = Arc::new(Mutex::new(Vec::new()));
        let capability = capability(
            native("canvas"),
            Some(context()),
            created.clone(),
            Arc::new(Mutex::new(Vec::new())),
            Arc::new(Mutex::new(Vec::new())),
        );
        let window = app_window();
        create_canvas_surface(&capability, &window, 16_777_217.0, 16_777_219.0, None);
        let created = created.lock().unwrap();
        assert_eq!((created[0].1, created[0].2), (16_777_217.0, 16_777_219.0));
    }

    #[test]
    fn allocates_a_drawable_in_the_window_and_acquires_a_2d_context() {
        let created = Arc::new(Mutex::new(Vec::new()));
        let acquired = Arc::new(Mutex::new(Vec::new()));
        let handle = native("canvas");
        let expected_context = context();
        let capability = capability(
            handle,
            Some(expected_context.clone()),
            created.clone(),
            acquired.clone(),
            Arc::new(Mutex::new(Vec::new())),
        );
        let window = app_window();
        let surface = create_canvas_surface(&capability, &window, 320.0, 240.0, None)
            .expect("surface is created");
        let borrowed = surface.read().unwrap();
        let created = created.lock().unwrap();
        assert!(Arc::ptr_eq(&created[0].0, &window));
        assert_eq!((created[0].1, created[0].2), (320.0, 240.0));
        let stored_handle = get_surface_handle(&*borrowed).expect("handle");
        assert_eq!(
            stored_handle.handle.downcast_ref::<&'static str>(),
            Some(&"canvas")
        );
        assert!(Arc::ptr_eq(
            &borrowed.context.handle,
            &expected_context.handle
        ));
    }

    #[test]
    fn returns_null_without_acquiring_when_the_window_cannot_yield_a_drawable() {
        let acquired = Arc::new(Mutex::new(Vec::new()));
        let capability = capability(
            None,
            Some(context()),
            Arc::new(Mutex::new(Vec::new())),
            acquired.clone(),
            Arc::new(Mutex::new(Vec::new())),
        );
        assert!(create_canvas_surface(&capability, &app_window(), 8.0, 8.0, None).is_none());
        assert!(acquired.lock().unwrap().is_empty());
    }

    #[test]
    fn returns_null_when_the_drawable_cannot_rasterize_2d() {
        let capability = capability(
            native("canvas"),
            None,
            Arc::new(Mutex::new(Vec::new())),
            Arc::new(Mutex::new(Vec::new())),
            Arc::new(Mutex::new(Vec::new())),
        );
        assert!(create_canvas_surface(&capability, &app_window(), 8.0, 8.0, None).is_none());
    }
}

mod create_canvas_surface_from_native_handle {
    use super::*;

    #[test]
    fn adopts_a_drawable_the_caller_owns_without_allocating_one() {
        let created = Arc::new(Mutex::new(Vec::new()));
        let capability = capability(
            native("unused"),
            Some(context()),
            created.clone(),
            Arc::new(Mutex::new(Vec::new())),
            Arc::new(Mutex::new(Vec::new())),
        );
        let surface =
            create_canvas_surface_from_native_handle(&capability, native("adopted"), None)
                .expect("surface is adopted");
        let borrowed = surface.read().unwrap();
        let handle = get_surface_handle(&*borrowed).expect("adopted handle");
        assert_eq!(handle.handle.downcast_ref::<&str>(), Some(&"adopted"));
        assert!(created.lock().unwrap().is_empty());
    }
}

mod destroy_canvas_surface {
    use super::*;

    #[test]
    fn releases_the_surface_through_the_capability_preserving_identity() {
        let released = Arc::new(Mutex::new(Vec::new()));
        let capability = capability(
            native("canvas"),
            Some(context()),
            Arc::new(Mutex::new(Vec::new())),
            Arc::new(Mutex::new(Vec::new())),
            released.clone(),
        );
        let surface = create_canvas_surface(&capability, &app_window(), 8.0, 8.0, None)
            .expect("surface is created");
        destroy_canvas_surface(&capability, &surface);
        let released = released.lock().unwrap();
        let erased: SurfaceRef = surface.clone();
        assert!(Arc::ptr_eq(&released[0], &erased));
    }
}
