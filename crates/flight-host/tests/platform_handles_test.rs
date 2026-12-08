//! flight-compiler: rust-only
//!
//! The module under test is Rust-only (H6): TypeScript keeps its current companion shapes.

use std::sync::{Arc, Mutex};

use flight_host::contract::*;

struct NativeContext {
    generation: u32,
}

// A recording fake of the platform 2D drawing API: each call is logged under its DOM name.
#[derive(Default)]
struct RecordingCanvas2D {
    calls: Mutex<Vec<String>>,
}

impl RecordingCanvas2D {
    fn log(&self, call: String) {
        self.calls.lock().unwrap().push(call);
    }
}

struct RecordingCanvas2DGradient;

impl flight_host::Canvas2DGradient for RecordingCanvas2DGradient {
    fn add_color_stop(&self, _offset: f64, _color: &str) {}
}

impl Canvas2DContext for RecordingCanvas2D {
    fn arc(
        &self,
        x: f64,
        y: f64,
        radius: f64,
        start_angle: f64,
        end_angle: f64,
        counterclockwise: bool,
    ) {
        self.log(format!(
            "arc({x},{y},{radius},{start_angle},{end_angle},{counterclockwise})"
        ));
    }
    fn begin_path(&self) {
        self.log("beginPath()".to_string());
    }
    fn bezier_curve_to(&self, cp1x: f64, cp1y: f64, cp2x: f64, cp2y: f64, x: f64, y: f64) {
        self.log(format!(
            "bezierCurveTo({cp1x},{cp1y},{cp2x},{cp2y},{x},{y})"
        ));
    }
    fn clear_rect(&self, x: f64, y: f64, width: f64, height: f64) {
        self.log(format!("clearRect({x},{y},{width},{height})"));
    }
    fn clip(&self, _fill_rule: &str) {
        self.log("clip()".to_string());
    }
    fn close_path(&self) {
        self.log("closePath()".to_string());
    }
    fn create_linear_gradient(
        &self,
        x0: f64,
        y0: f64,
        x1: f64,
        y1: f64,
    ) -> flight_host::CanvasGradient {
        self.log(format!("createLinearGradient({x0},{y0},{x1},{y1})"));
        return flight_host::CanvasGradient {
            provider: Arc::new(()),
            handle: Arc::new(RecordingCanvas2DGradient),
        };
    }
    fn create_pattern(
        &self,
        _image: &flight_host::HostImageSource,
        repetition: &str,
    ) -> Option<flight_host::CanvasPattern> {
        self.log(format!("createPattern({repetition})"));
        return None;
    }
    fn create_radial_gradient(
        &self,
        x0: f64,
        y0: f64,
        r0: f64,
        x1: f64,
        y1: f64,
        r1: f64,
    ) -> flight_host::CanvasGradient {
        self.log(format!(
            "createRadialGradient({x0},{y0},{r0},{x1},{y1},{r1})"
        ));
        return flight_host::CanvasGradient {
            provider: Arc::new(()),
            handle: Arc::new(RecordingCanvas2DGradient),
        };
    }
    fn draw_image(&self, _image: &flight_host::HostImageSource, dx: f64, dy: f64) {
        self.log(format!("drawImage({dx},{dy})"));
    }
    fn draw_image_region(
        &self,
        _image: &flight_host::HostImageSource,
        sx: f64,
        sy: f64,
        sw: f64,
        sh: f64,
        dx: f64,
        dy: f64,
        dw: f64,
        dh: f64,
    ) {
        self.log(format!(
            "drawImage({sx},{sy},{sw},{sh},{dx},{dy},{dw},{dh})"
        ));
    }
    fn ellipse(
        &self,
        x: f64,
        y: f64,
        radius_x: f64,
        radius_y: f64,
        rotation: f64,
        start_angle: f64,
        end_angle: f64,
        counterclockwise: bool,
    ) {
        self.log(format!("ellipse({x},{y},{radius_x},{radius_y},{rotation},{start_angle},{end_angle},{counterclockwise})"));
    }
    fn fill(&self, fill_rule: &str) {
        self.log(format!("fill({fill_rule})"));
    }
    fn fill_rect(&self, x: f64, y: f64, width: f64, height: f64) {
        self.log(format!("fillRect({x},{y},{width},{height})"));
    }
    fn fill_text(&self, text: &str, x: f64, y: f64) {
        self.log(format!("fillText({text},{x},{y})"));
    }
    fn get_canvas_height(&self) -> u32 {
        self.log("canvas.height".to_string());
        return 0;
    }
    fn get_canvas_width(&self) -> u32 {
        self.log("canvas.width".to_string());
        return 0;
    }
    fn get_image_data(&self, _out: &mut Vec<u8>, sx: i32, sy: i32, sw: u32, sh: u32) -> bool {
        self.log(format!("getImageData({sx},{sy},{sw},{sh})"));
        return false;
    }
    fn get_transform(&self) -> CanvasTransform {
        self.log("getTransform()".to_string());
        return CanvasTransform {
            a: 1.0,
            b: 0.0,
            c: 0.0,
            d: 1.0,
            e: 0.0,
            f: 0.0,
        };
    }
    fn line_to(&self, x: f64, y: f64) {
        self.log(format!("lineTo({x},{y})"));
    }
    fn measure_text(&self, text: &str) -> CanvasTextMetrics {
        return CanvasTextMetrics {
            actual_bounding_box_ascent: 0.0,
            actual_bounding_box_descent: 0.0,
            font_bounding_box_ascent: 0.0,
            font_bounding_box_descent: 0.0,
            width: text.chars().count() as f32 * 5.0,
        };
    }
    fn move_to(&self, x: f64, y: f64) {
        self.log(format!("moveTo({x},{y})"));
    }
    fn put_image_data(&self, _data: &[u8], width: u32, height: u32, dx: i32, dy: i32) {
        self.log(format!("putImageData({width},{height},{dx},{dy})"));
    }
    fn quadratic_curve_to(&self, cpx: f64, cpy: f64, x: f64, y: f64) {
        self.log(format!("quadraticCurveTo({cpx},{cpy},{x},{y})"));
    }
    fn rect(&self, x: f64, y: f64, width: f64, height: f64) {
        self.log(format!("rect({x},{y},{width},{height})"));
    }
    fn restore(&self) {
        self.log("restore()".to_string());
    }
    fn round_rect(&self, x: f64, y: f64, width: f64, height: f64, radius: f64) {
        self.log(format!("roundRect({x},{y},{width},{height},{radius})"));
    }
    fn save(&self) {
        self.log("save()".to_string());
    }
    fn set_direction(&self, value: &str) {
        self.log(format!("direction={value}"));
    }
    fn set_fill_style(&self, style: &str) {
        self.log(format!("fillStyle={style}"));
    }
    fn set_fill_style_gradient(&self, _gradient: &flight_host::CanvasGradient) {
        self.log("fillStyle=<gradient>".to_string());
    }
    fn set_fill_style_pattern(&self, _pattern: &flight_host::CanvasPattern) {
        self.log("fillStyle=<pattern>".to_string());
    }
    fn set_filter(&self, filter: &str) {
        self.log(format!("filter={filter}"));
    }
    fn set_font(&self, font: &str) {
        self.log(format!("font={font}"));
    }
    fn set_global_alpha(&self, alpha: f32) {
        self.log(format!("globalAlpha={alpha}"));
    }
    fn set_global_composite_operation(&self, operation: &str) {
        self.log(format!("globalCompositeOperation={operation}"));
    }
    fn set_image_smoothing_enabled(&self, enabled: bool) {
        self.log(format!("imageSmoothingEnabled={enabled}"));
    }
    fn set_image_smoothing_quality(&self, quality: &str) {
        self.log(format!("imageSmoothingQuality={quality}"));
    }
    fn set_letter_spacing(&self, value: &str) {
        self.log(format!("letterSpacing={value}"));
    }
    fn set_line_cap(&self, cap: &str) {
        self.log(format!("lineCap={cap}"));
    }
    fn set_line_join(&self, join: &str) {
        self.log(format!("lineJoin={join}"));
    }
    fn set_line_width(&self, width: f64) {
        self.log(format!("lineWidth={width}"));
    }
    fn set_miter_limit(&self, limit: f64) {
        self.log(format!("miterLimit={limit}"));
    }
    fn set_stroke_style(&self, style: &str) {
        self.log(format!("strokeStyle={style}"));
    }
    fn set_stroke_style_gradient(&self, _gradient: &flight_host::CanvasGradient) {
        self.log("strokeStyle=<gradient>".to_string());
    }
    fn set_stroke_style_pattern(&self, _pattern: &flight_host::CanvasPattern) {
        self.log("strokeStyle=<pattern>".to_string());
    }
    fn set_text_align(&self, align: &str) {
        self.log(format!("textAlign={align}"));
    }
    fn set_text_baseline(&self, baseline: &str) {
        self.log(format!("textBaseline={baseline}"));
    }
    fn set_transform(&self, a: f64, b: f64, c: f64, d: f64, e: f64, f: f64) {
        self.log(format!("setTransform({a},{b},{c},{d},{e},{f})"));
    }
    fn set_word_spacing(&self, value: &str) {
        self.log(format!("wordSpacing={value}"));
    }
    fn stroke(&self) {
        self.log("stroke()".to_string());
    }
    fn stroke_rect(&self, x: f64, y: f64, width: f64, height: f64) {
        self.log(format!("strokeRect({x},{y},{width},{height})"));
    }
    fn transform(&self, a: f64, b: f64, c: f64, d: f64, e: f64, f: f64) {
        self.log(format!("transform({a},{b},{c},{d},{e},{f})"));
    }
}

// A record copy keeps the exact platform object: the handle's Arc identity is the platform identity,
// and the consuming backend narrows it back to its native type.
#[test]
fn a_gl_context_copy_shares_the_platform_handle_and_narrows_to_its_native_type() {
    let provider: ProviderRef = Arc::new(());
    let context = GlContext {
        provider: provider.clone(),
        handle: Arc::new(NativeContext { generation: 3 }),
    };
    let copy = context.clone();
    assert!(Arc::ptr_eq(&copy.handle, &context.handle));
    assert!(Arc::ptr_eq(&copy.provider, &provider));
    assert_eq!(
        copy.handle
            .downcast_ref::<NativeContext>()
            .map(|native| native.generation),
        Some(3)
    );
}

#[test]
fn wgpu_handles_from_one_provider_share_provider_identity_but_not_handle_identity() {
    let provider: ProviderRef = Arc::new(());
    let device = WgpuDevice {
        provider: provider.clone(),
        handle: Arc::new(1_u8),
    };
    let context = WgpuSurfaceContext {
        provider: provider.clone(),
        handle: Arc::new(2_u8),
    };
    assert!(Arc::ptr_eq(&device.provider, &context.provider));
    assert!(!Arc::ptr_eq(&device.handle, &context.handle));
    assert!(device.handle.downcast_ref::<u16>().is_none());
}

#[test]
fn a_shared_host_image_source_keeps_one_platform_identity_across_holders() {
    let source = Arc::new(HostImageSource {
        provider: Arc::new(()),
        handle: Arc::new("image"),
    });
    let held = source.clone();
    assert!(Arc::ptr_eq(&held, &source));
    assert_eq!(held.handle.downcast_ref::<&str>(), Some(&"image"));
}

#[test]
fn native_handles_keep_their_platform_object_and_provider_through_a_copy() {
    let provider: ProviderRef = Arc::new(());
    let surface = NativeSurfaceHandle {
        provider: provider.clone(),
        handle: Arc::new(7_i32),
    };
    let window = NativeWindowHandle {
        provider: provider.clone(),
        handle: Arc::new(8_i32),
    };
    let view = NativeViewHandle {
        provider: provider.clone(),
        handle: Arc::new(9_i32),
    };
    let stream = MediaStreamHandle {
        provider: provider.clone(),
        handle: Arc::new(10_i32),
    };
    let face = FontFaceHandle {
        provider: provider.clone(),
        handle: Arc::new(11_i32),
    };
    let canvas = CanvasRenderingContext2D {
        provider: provider.clone(),
        handle: Arc::new(RecordingCanvas2D::default()),
    };
    assert!(Arc::ptr_eq(&surface.clone().handle, &surface.handle));
    assert!(Arc::ptr_eq(&window.clone().handle, &window.handle));
    assert!(Arc::ptr_eq(&view.clone().handle, &view.handle));
    assert!(Arc::ptr_eq(&stream.clone().handle, &stream.handle));
    assert!(Arc::ptr_eq(&face.clone().handle, &face.handle));
    assert!(Arc::ptr_eq(&canvas.clone().handle, &canvas.handle));
    for token in [
        &surface.provider,
        &window.provider,
        &view.provider,
        &stream.provider,
        &face.provider,
        &canvas.provider,
    ] {
        assert!(Arc::ptr_eq(token, &provider));
    }
    assert_eq!(surface.handle.downcast_ref::<i32>(), Some(&7));
}

// The 2D handle is the drawing API itself: callers draw through it directly, with no narrowing, and
// Spatial arguments are TS Numbers: 16777217 has no f32 value, so an f32 API would record 16777216.
#[test]
fn a_canvas_2d_context_carries_spatial_arguments_as_exact_numbers() {
    let canvas = Arc::new(RecordingCanvas2D::default());
    let context = CanvasRenderingContext2D {
        provider: Arc::new(()),
        handle: canvas.clone(),
    };
    context
        .handle
        .set_transform(1.1, 0.0, 0.0, 1.1, -16_777_217.0, 0.1);
    context.handle.fill_rect(0.1, 16_777_217.0, 2.5, 1.0);
    context.handle.fill_text("a", 16_777_217.0, 0.1);
    assert_eq!(
        *canvas.calls.lock().unwrap(),
        vec![
            "setTransform(1.1,0,0,1.1,-16777217,0.1)".to_string(),
            "fillRect(0.1,16777217,2.5,1)".to_string(),
            "fillText(a,16777217,0.1)".to_string()
        ]
    );
}

// a copy draws into the same platform object.
#[test]
fn a_canvas_2d_context_handle_draws_through_the_platform_api_it_carries() {
    let canvas = Arc::new(RecordingCanvas2D::default());
    let context = CanvasRenderingContext2D {
        provider: Arc::new(()),
        handle: canvas.clone(),
    };
    let copy = context.clone();
    copy.handle.set_fill_style("#ff0000");
    copy.handle.fill_rect(1.0, 2.0, 3.0, 4.0);
    assert_eq!(context.handle.measure_text("abc").width, 15.0);
    assert_eq!(
        *canvas.calls.lock().unwrap(),
        vec![
            "fillStyle=#ff0000".to_string(),
            "fillRect(1,2,3,4)".to_string()
        ]
    );
}
