//! Host-provided opaque platform handles (D26 host vocabulary): objects the SDK passes but does not
//! define. Each is `{ provider, handle }`. The `Arc` identity of `handle` is the platform object's
//! identity, and only the backend that consumes a handle narrows it to its native type. Where TS
//! allows the object to be null, the SDK field is an `Option` of the handle. No GL, GPU or windowing
//! dependency lives here.
//! flight-compiler: rust-only

use std::any::Any;
use std::fmt;
use std::sync::Arc;

use crate::provider_ref::ProviderRef;

/// The platform Canvas 2D drawing API (the subset of the DOM `CanvasRenderingContext2D` the SDK
/// calls), host vocabulary the way `glow::Context` is the GL API. Each member maps 1:1 to the DOM
/// member: a method to the method of the same name (`fill_rect` → `fillRect`), a `set_*` to the
/// property assignment (`set_fill_style(s)` → `fillStyle = s`). The web target is the browser
/// object itself; native 2D providers (tiny-skia / Cairo hosts, D19) implement it, and tests use a
/// recording fake. Every member takes `&self`: a context is a shared host object.
pub trait Canvas2DContext: Send + Sync {
    fn arc(
        &self,
        x: f64,
        y: f64,
        radius: f64,
        start_angle: f64,
        end_angle: f64,
        counterclockwise: bool,
    );
    fn begin_path(&self);
    fn bezier_curve_to(&self, cp1x: f64, cp1y: f64, cp2x: f64, cp2y: f64, x: f64, y: f64);
    fn clear_rect(&self, x: f64, y: f64, width: f64, height: f64);
    /// `clip(fillRule)`: intersects the clip with the current path; `fill_rule` is `"nonzero"`
    /// or `"evenodd"`, and any other value leaves the clip unchanged.
    fn clip(&self, fill_rule: &str);
    fn close_path(&self);
    /// `createLinearGradient(x0, y0, x1, y1)`: a gradient along the line in user space at the time
    /// it paints.
    fn create_linear_gradient(&self, x0: f64, y0: f64, x1: f64, y1: f64) -> CanvasGradient;
    /// `createPattern(image, repetition)`: `None` for an image with no pixels, an image this
    /// context cannot read, or an unknown repetition keyword.
    fn create_pattern(&self, image: &HostImageSource, repetition: &str) -> Option<CanvasPattern>;
    /// Creates a pattern repeated on both axes with a tile-to-user-space transform.
    fn create_transformed_repeating_pattern(
        &self,
        _image: &HostImageSource,
        _transform: CanvasTransform,
    ) -> Option<CanvasPattern> {
        return None;
    }
    /// `createRadialGradient(x0, y0, r0, x1, y1, r1)`: a gradient between the two circles.
    fn create_radial_gradient(
        &self,
        x0: f64,
        y0: f64,
        r0: f64,
        x1: f64,
        y1: f64,
        r1: f64,
    ) -> CanvasGradient;
    /// `drawImage(image, dx, dy)`: the whole image at its own size.
    fn draw_image(&self, image: &HostImageSource, dx: f64, dy: f64);
    /// `drawImage(image, sx, sy, sw, sh, dx, dy, dw, dh)`: the source rectangle scaled into the
    /// destination rectangle.
    fn draw_image_region(
        &self,
        image: &HostImageSource,
        sx: f64,
        sy: f64,
        sw: f64,
        sh: f64,
        dx: f64,
        dy: f64,
        dw: f64,
        dh: f64,
    );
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
    );
    fn fill(&self, fill_rule: &str);
    fn fill_rect(&self, x: f64, y: f64, width: f64, height: f64);
    fn fill_text(&self, text: &str, x: f64, y: f64);
    /// `canvas.height`: the drawable's height in device pixels (0 once it has no backing store).
    fn get_canvas_height(&self) -> u32;
    /// `canvas.width`: the drawable's width in device pixels (0 once it has no backing store).
    fn get_canvas_width(&self) -> u32;
    /// `getImageData(sx, sy, sw, sh).data`: writes the rectangle's straight-alpha RGBA rows into
    /// `out`, transparent where it leaves the canvas. An empty rectangle or a context with no
    /// backing store reads nothing and returns `false`.
    fn get_image_data(&self, out: &mut Vec<u8>, sx: i32, sy: i32, sw: u32, sh: u32) -> bool;
    fn get_transform(&self) -> CanvasTransform;
    fn line_to(&self, x: f64, y: f64);
    fn measure_text(&self, text: &str) -> CanvasTextMetrics;
    fn move_to(&self, x: f64, y: f64);
    /// `putImageData(new ImageData(data, width, height), dx, dy)`: replaces device pixels with the
    /// straight-alpha RGBA rows, ignoring the transform, alpha, compositing and clip.
    fn put_image_data(&self, data: &[u8], width: u32, height: u32, dx: i32, dy: i32);
    fn quadratic_curve_to(&self, cpx: f64, cpy: f64, x: f64, y: f64);
    fn rect(&self, x: f64, y: f64, width: f64, height: f64);
    fn restore(&self);
    fn round_rect(&self, x: f64, y: f64, width: f64, height: f64, radius: f64);
    fn save(&self);
    /// `direction = value`: `ltr`, `rtl` or `inherit`; another value leaves it unchanged.
    fn set_direction(&self, direction: &str);
    fn set_fill_style(&self, style: &str);
    /// `fillStyle = gradient`. A gradient another provider made leaves the style unchanged.
    fn set_fill_style_gradient(&self, gradient: &CanvasGradient);
    /// `fillStyle = pattern`. A pattern another provider made leaves the style unchanged.
    fn set_fill_style_pattern(&self, pattern: &CanvasPattern);
    /// `filter = value`: a CSS filter value (`none` or a list of filter functions); an unparseable
    /// value leaves the filter unchanged.
    fn set_filter(&self, filter: &str);
    fn set_font(&self, font: &str);
    fn set_global_alpha(&self, alpha: f32);
    fn set_global_composite_operation(&self, operation: &str);
    fn set_image_smoothing_enabled(&self, enabled: bool);
    fn set_image_smoothing_quality(&self, quality: &str);
    /// `letterSpacing = value`: a CSS length; an unparseable value leaves it unchanged.
    fn set_letter_spacing(&self, spacing: &str);
    fn set_line_cap(&self, cap: &str);
    fn set_line_join(&self, join: &str);
    fn set_line_width(&self, width: f64);
    fn set_miter_limit(&self, limit: f64);
    fn set_stroke_style(&self, style: &str);
    /// `strokeStyle = gradient`. A gradient another provider made leaves the style unchanged.
    fn set_stroke_style_gradient(&self, gradient: &CanvasGradient);
    /// `strokeStyle = pattern`. A pattern another provider made leaves the style unchanged.
    fn set_stroke_style_pattern(&self, pattern: &CanvasPattern);
    fn set_text_align(&self, align: &str);
    fn set_text_baseline(&self, baseline: &str);
    fn set_transform(&self, a: f64, b: f64, c: f64, d: f64, e: f64, f: f64);
    /// `wordSpacing = value`: a CSS length; an unparseable value leaves it unchanged.
    fn set_word_spacing(&self, spacing: &str);
    fn stroke(&self);
    fn stroke_rect(&self, x: f64, y: f64, width: f64, height: f64);
    fn transform(&self, a: f64, b: f64, c: f64, d: f64, e: f64, f: f64);
}

/// The platform Canvas 2D gradient object (the DOM `CanvasGradient`), host vocabulary as
/// `Canvas2DContext` is. Stops are added in place, and a style already set to the gradient paints
/// the stops it has at the time it paints. `Any` lets the provider that made it recover its type.
pub trait Canvas2DGradient: Any + Send + Sync {
    /// `addColorStop(offset, color)`: an offset outside `[0, 1]` or an unparseable CSS color adds
    /// nothing.
    fn add_color_stop(&self, offset: f64, color: &str);
}

/// A Canvas 2D gradient (TS `CanvasGradient`), made by a context's `create_linear_gradient` or
/// `create_radial_gradient` and painted by setting it as a fill or stroke style.
// flight-lint: allow(contract-vocabulary) D26 host vocabulary: the handle is the platform gradient object (a trait object the host implements)
#[derive(Clone)]
pub struct CanvasGradient {
    pub provider: ProviderRef,
    pub handle: Arc<dyn Canvas2DGradient>,
}

/// A Canvas 2D pattern (TS `CanvasPattern`), made by a context's `create_pattern` and painted by
/// setting it as a fill or stroke style. Only its provider reads the handle.
// flight-lint: allow(contract-vocabulary) D26 opaque host-vocabulary handle: the Arc<dyn Any> identity is the platform object
#[derive(Clone)]
pub struct CanvasPattern {
    pub provider: ProviderRef,
    pub handle: Arc<dyn Any + Send + Sync>,
}

/// A host Canvas 2D context (TS `CanvasRenderingContext2D`), returned by `HostCanvasCapability`.
/// The handle is the platform drawing API itself; its `Arc` identity is the platform object.
// flight-lint: allow(contract-vocabulary) D26 host vocabulary: the handle is the platform Canvas 2D API (a trait object the host implements), as glow::Context is the GL API
#[derive(Clone)]
pub struct CanvasRenderingContext2D {
    pub provider: ProviderRef,
    pub handle: Arc<dyn Canvas2DContext>,
}

/// A Canvas 2D current transformation matrix (the six components of the DOM `DOMMatrix` a 2D context
/// reads and writes), returned by `Canvas2DContext::get_transform`. It maps user space to device
/// pixels as `x' = a*x + c*y + e`, `y' = b*x + d*y + f`. The default is all zeros, a record to
/// fill field by field, not the identity.
// flight-lint: allow(f64) D1: the components are the DOMMatrix JS-number doubles the 2D context reads and writes
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct CanvasTransform {
    pub a: f64,
    pub b: f64,
    pub c: f64,
    pub d: f64,
    pub e: f64,
    pub f: f64,
}

/// The measured extent of a text run (the subset of the DOM `TextMetrics` the SDK reads), returned
/// by `Canvas2DContext::measure_text`. `width` is the advance. The bounding-box distances are
/// measured from the line the context's `textBaseline` names, positive upward for an ascent and
/// downward for a descent: `actual_*` bound the run's ink, `font_*` the font's ascent and descent.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct CanvasTextMetrics {
    pub actual_bounding_box_ascent: f32,
    pub actual_bounding_box_descent: f32,
    pub font_bounding_box_ascent: f32,
    pub font_bounding_box_descent: f32,
    pub width: f32,
}

/// A host-loaded font face (TS `FontFace`, the platform object). Font's SDK `FontFace` record holds
/// this handle together with its family metadata.
// flight-lint: allow(contract-vocabulary) D26 opaque host-vocabulary handle: the Arc<dyn Any> identity is the platform object
#[derive(Clone)]
pub struct FontFaceHandle {
    pub provider: ProviderRef,
    pub handle: Arc<dyn Any + Send + Sync>,
}

/// A GL backend's context (TS `GlContext`, a structural WebGL2 subset). The handle is a `Send`
/// token: a GL renderer builds its thread-bound native context from it on its own GL thread (D17).
// flight-lint: allow(contract-vocabulary) D26 opaque host-vocabulary handle: the Arc<dyn Any> identity is the platform object
#[derive(Clone)]
pub struct GlContext {
    pub provider: ProviderRef,
    pub handle: Arc<dyn Any + Send + Sync>,
}

/// An opaque host-side image handle carried across the native seam (TS `HostImageSource`; the web
/// target aliases the platform's drawable-source union). Shared as `Arc<HostImageSource>`, whose
/// `Arc::ptr_eq` is the source's object identity; it is never null (an absent source is
/// `Option<Arc<HostImageSource>>`). `provider` is the host that produced the handle, and `handle` the
/// host's own value, which portable code never inspects. Resources never own or free the handle.
// flight-lint: allow(contract-vocabulary) D26 opaque host-vocabulary handle: the Arc<dyn Any> identity is the platform object
pub struct HostImageSource {
    pub provider: ProviderRef,
    pub handle: Arc<dyn Any + Send + Sync>,
}

/// A host media stream (TS `MediaStream`, the `HostVideoCapability.attachStream` input), produced by
/// the webcam capability.
// flight-lint: allow(contract-vocabulary) D26 opaque host-vocabulary handle: the Arc<dyn Any> identity is the platform object
#[derive(Clone)]
pub struct MediaStreamHandle {
    pub provider: ProviderRef,
    pub handle: Arc<dyn Any + Send + Sync>,
}

/// A host-defined native drawable identity (TS `NativeSurfaceHandle`; on the web an
/// `HTMLCanvasElement`, natively an `SDL_Window`, `EGLSurface` or similar).
// flight-lint: allow(contract-vocabulary) D26 opaque host-vocabulary handle: the Arc<dyn Any> identity is the platform object
#[derive(Clone)]
pub struct NativeSurfaceHandle {
    pub provider: ProviderRef,
    pub handle: Arc<dyn Any + Send + Sync>,
}

/// A host element or platform view an `HtmlView` stands in for (TS `HTMLElement`; natively a
/// platform view).
// flight-lint: allow(contract-vocabulary) D26 opaque host-vocabulary handle: the Arc<dyn Any> identity is the platform object
#[derive(Clone)]
pub struct NativeViewHandle {
    pub provider: ProviderRef,
    pub handle: Arc<dyn Any + Send + Sync>,
}

/// A host-defined native window identity (TS `NativeWindowHandle`: an Electron `BrowserWindow`, a
/// Tauri `Window` or a platform window).
// flight-lint: allow(contract-vocabulary) D26 opaque host-vocabulary handle: the Arc<dyn Any> identity is the platform object
#[derive(Clone)]
pub struct NativeWindowHandle {
    pub provider: ProviderRef,
    pub handle: Arc<dyn Any + Send + Sync>,
}

/// A WebGPU device (TS `GPUDevice`). The queue is reached through the device (`device.queue`); a
/// native device handle carries device and queue together.
// flight-lint: allow(contract-vocabulary) D26 opaque host-vocabulary handle: the Arc<dyn Any> identity is the platform object
#[derive(Clone)]
pub struct WgpuDevice {
    pub provider: ProviderRef,
    pub handle: Arc<dyn Any + Send + Sync>,
}

/// A configured WebGPU presentation context (TS `GPUCanvasContext`).
// flight-lint: allow(contract-vocabulary) D26 opaque host-vocabulary handle: the Arc<dyn Any> identity is the platform object
#[derive(Clone)]
pub struct WgpuSurfaceContext {
    pub provider: ProviderRef,
    pub handle: Arc<dyn Any + Send + Sync>,
}

// flight-lint: allow(sugar-delegates) trait boilerplate: the handle is opaque, so Debug reports only that a source is present
impl fmt::Debug for HostImageSource {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        return f.debug_struct("HostImageSource").finish_non_exhaustive();
    }
}
