//! flight-compiler: rust-only

// flight-lint: allow-file(contract-vocabulary, sugar-delegates) D16 structural Surface trait and Deref accessors preserve the derived surface family and are contract dispatch, not convenience methods
//! The surface contract types: opaque native handle, D16 surface fields and trait, the canonical
//! canvas surface, and the host capabilities (TS `Surface.ts`, `HostSurface.ts`, `HostCanvas.ts`,
//! `CanvasSurface.ts`, `HostGl.ts`, `WgpuHost.ts`). The Canvas, GL and WGPU contracts are written in
//! terms of the opaque host-vocabulary handles of the bottom flight-host crate (D26): the native
//! drawable, the Canvas 2D and GL contexts and the WebGPU device and context live there, and this
//! crate has no GL or GPU dependency. A null native drawable is `None`.

use std::any::Any;
use std::ops::{Deref, DerefMut};
use std::sync::Arc;

use flight_app::contract::AppWindow;
use std::future::Future;
use std::pin::Pin;

use flight_entity::{Entity, EntityRuntimeSlot, FlightError, Ref};
use flight_font::{GlyphAntialiasing, GlyphHinting};
use flight_host::{
    Canvas2DContext, CanvasRenderingContext2D, CanvasTextMetrics, CanvasTransform, GlContext,
    NativeSurfaceHandle, ProviderRef, WgpuDevice, WgpuSurfaceContext,
};

/// The D16 fields base for every surface entity (TS `Surface extends Entity`). It carries the
/// private entity runtime (and thereby the host handle binding); per-kind surfaces compose it and
/// Deref to it.
#[derive(Default)]
pub struct SurfaceFields {
    runtime: EntityRuntimeSlot,
}

/// The object-safe surface trait (TS `Surface`). `Ref<dyn Surface>` preserves the original derived
/// object's identity; hosts narrow the concrete kind with `as_any` inside the borrow.
pub trait Surface: Entity + Any + Send + Sync {
    fn surface_fields(&self) -> &SurfaceFields;

    fn surface_fields_mut(&mut self) -> &mut SurfaceFields;

    fn as_any(&self) -> &dyn Any;
}

/// Shared erased surface handle (TS `Surface` object identity).
pub type SurfaceRef = Ref<dyn Surface>;

/// Per-surface runtime data (TS `SurfaceRuntime extends EntityRuntime`).
pub struct SurfaceRuntime {
    pub handle: Option<NativeSurfaceHandle>,
}

/// The base drawable entity used when no kind-specific context is needed (TS bare `Surface`).
#[derive(Default)]
pub struct SurfaceBase {
    fields: SurfaceFields,
}

/// The DOM 2D context settings (TS `CanvasRenderingContext2DSettings`). Every field is optional so
/// omission stays distinct; `color_space` is the closed predefined color-space union.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u32)]
pub enum CanvasColorSpace {
    Srgb,
    DisplayP3,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CanvasRenderingContext2DSettings {
    pub alpha: Option<bool>,
    pub color_space: Option<CanvasColorSpace>,
    pub desynchronized: Option<bool>,
    pub will_read_frequently: Option<bool>,
}

/// A host-allocated drawable with an acquired 2D context (TS `CanvasSurface`).
pub struct CanvasSurface {
    fields: SurfaceFields,
    pub context: CanvasRenderingContext2D,
}

/// Resizes a surface's backing store in device pixels (TS `HostSurfaceResizeCapability`).
#[derive(Clone)]
pub struct HostSurfaceResizeCapability {
    pub provider: ProviderRef,
    pub resize: Arc<dyn Fn(&SurfaceRef, f32, f32) + Send + Sync>,
}

/// Sets the logical presentation size (TS `HostSurfaceDisplayCapability`).
#[derive(Clone)]
pub struct HostSurfaceDisplayCapability {
    pub provider: ProviderRef,
    pub set_display_size: Arc<dyn Fn(&SurfaceRef, f32, f32) + Send + Sync>,
}

/// The Canvas 2D capability group (TS `HostCanvasCapabilities`). An omitted slot is capability
/// absence.
#[derive(Clone, Default)]
pub struct HostCanvasCapabilities {
    pub context: Option<HostCanvasCapability>,
}

/// The surface capability group (TS `HostSurfaceCapabilities`). An omitted slot is capability
/// absence.
#[derive(Clone, Default)]
pub struct HostSurfaceCapabilities {
    pub display: Option<HostSurfaceDisplayCapability>,
    pub resize: Option<HostSurfaceResizeCapability>,
}

/// Canvas 2D drawable lifecycle (TS `HostCanvasCapability`); context and handles stay opaque.
// flight-lint: allow(f64) the canvas width and height are the TS Number device-pixel extent, carried as f64 for exact transport; the host narrows and validates them once where it writes its device extent (foreman-536d86b7, foreman-f740c531)
#[derive(Clone)]
pub struct HostCanvasCapability {
    pub provider: ProviderRef,
    pub acquire: Arc<
        dyn Fn(
                &SurfaceRef,
                Option<&CanvasRenderingContext2DSettings>,
            ) -> Option<CanvasRenderingContext2D>
            + Send
            + Sync,
    >,
    pub create: Arc<
        dyn Fn(
                &Ref<AppWindow>,
                f64,
                f64,
                Option<&CanvasRenderingContext2DSettings>,
            ) -> Option<NativeSurfaceHandle>
            + Send
            + Sync,
    >,
    pub create_surface: Arc<dyn Fn(f64, f64) -> Option<Ref<CanvasSurface>> + Send + Sync>,
    pub destroy_surface: Arc<dyn Fn(&Ref<CanvasSurface>) + Send + Sync>,
    pub release: Arc<dyn Fn(&SurfaceRef) + Send + Sync>,
    /// Sets how the surface context's later `fill_text` calls rasterize glyphs. Absent on a host
    /// whose text rasterization the platform owns, such as a browser canvas; `false` for a surface
    /// this host did not create.
    pub set_text_raster: Option<Arc<dyn Fn(&SurfaceRef, &CanvasTextRaster) -> bool + Send + Sync>>,
}

/// Where content of a given size lands inside a container it is fitted to, in container units (TS
/// `SurfaceFit`). `x` and `y` are the content's top-left corner relative to the container's, negative
/// under `Cover` where the content overflows; `scale` is container units per content unit.
#[derive(Clone, Copy, Debug, PartialEq)]
#[repr(C)]
pub struct SurfaceFit {
    pub height: f32,
    pub scale: f32,
    pub width: f32,
    pub x: f32,
    pub y: f32,
}

/// How [`compute_surface_fit`](crate::compute_surface_fit) scales content into a container, keeping
/// its aspect ratio and centring it (TS `SurfaceFitMode`): `Contain` shows all of it with bars on two
/// sides, `Cover` fills the container and crops the overflowing sides.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u32)]
pub enum SurfaceFitMode {
    Contain,
    Cover,
}

/// How a canvas rasterizes the text it fills (TS `CanvasTextRaster`). Positioning off snaps each
/// glyph's pen to a whole device pixel; on, a glyph between pixels rasterizes at its fraction.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(C)]
pub struct CanvasTextRaster {
    pub antialiasing: GlyphAntialiasing,
    pub fractional_positioning: bool,
    pub hinting: GlyphHinting,
}

/// Whether a canvas host applies a text raster request (TS `CanvasTextRasterExplanationReason`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u32)]
pub enum CanvasTextRasterExplanationReason {
    /// The host rasterizes text exactly as requested.
    Applied = 0,
    /// The platform rasterizes text by its own rules, which no request changes.
    PlatformRasterizesText = 1,
}

/// The answer to "will this canvas host rasterize text as asked?" (TS `CanvasTextRasterExplanation`).
/// `unsupported` names each requested setting the host will not apply, in field order:
/// `antialiasing`, `fractionalPositioning`, `hinting`. Nothing is approximated in their place.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CanvasTextRasterExplanation {
    pub reason: CanvasTextRasterExplanationReason,
    pub unsupported: Vec<String>,
}

/// The WebGL context-attribute preference (TS `WebGLPowerPreference`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u32)]
pub enum WebGlPowerPreference {
    Default,
    HighPerformance,
    LowPower,
}

/// WebGL context-creation attributes (TS DOM `WebGLContextAttributes`). Every field is optional so
/// omission stays distinct.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct WebGlContextAttributes {
    pub alpha: Option<bool>,
    pub antialias: Option<bool>,
    pub depth: Option<bool>,
    pub desynchronized: Option<bool>,
    pub fail_if_major_performance_caveat: Option<bool>,
    pub power_preference: Option<WebGlPowerPreference>,
    pub premultiplied_alpha: Option<bool>,
    pub preserve_drawing_buffer: Option<bool>,
    pub stencil: Option<bool>,
}

/// Options that affect only GL context acquisition (TS `GlContextOptions`).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct GlContextOptions {
    pub antialias: Option<bool>,
    pub context_attributes: Option<WebGlContextAttributes>,
    pub power_preference: Option<WebGlPowerPreference>,
}

/// GL drawable lifecycle (TS `HostGlCapability`). `create` is the allocating lane: it takes the
/// window and returns the platform drawable (or `None`), which the surface keeps on its runtime; the
/// context options belong to creation because EGL chooses its config before the window surface
/// exists. `acquire` returns `None` when the drawable cannot yield a context; `release` drops the
/// host's record without forcing context loss, which the driver owns and `subscribe` reports; the
/// returned closure unsubscribes.
// flight-lint: allow(f64) `create` width and height are the TS Number device-pixel extent, carried as f64 for exact transport; the host narrows and validates them once where it writes its device extent (foreman-2c989291, foreman-36006344)
#[derive(Clone)]
pub struct HostGlCapability {
    pub provider: ProviderRef,
    pub acquire:
        Arc<dyn Fn(&SurfaceRef, Option<&GlContextOptions>) -> Option<GlContext> + Send + Sync>,
    pub create: Arc<
        dyn Fn(&Ref<AppWindow>, f64, f64, Option<&GlContextOptions>) -> Option<NativeSurfaceHandle>
            + Send
            + Sync,
    >,
    pub release: Arc<dyn Fn(&SurfaceRef) + Send + Sync>,
    pub subscribe: Arc<
        dyn Fn(
                &SurfaceRef,
                Arc<dyn Fn() + Send + Sync>,
                Arc<dyn Fn() + Send + Sync>,
            ) -> Arc<dyn Fn() + Send + Sync>
            + Send
            + Sync,
    >,
}

/// The GL capability group (TS `HostGlCapabilities`). An omitted slot is capability absence.
#[derive(Clone, Default)]
pub struct HostGlCapabilities {
    pub context: Option<HostGlCapability>,
}

/// A WebGPU texture format (TS `GPUTextureFormat`), carried as its exact WebGPU string.
pub type GpuTextureFormat = String;

/// Alpha compositing of the swap-chain texture against the page (TS `GPUCanvasAlphaMode`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u32)]
pub enum GpuCanvasAlphaMode {
    Opaque,
    Premultiplied,
}

/// The adapter preference for WebGPU device acquisition (TS `GPUPowerPreference`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u32)]
pub enum GpuPowerPreference {
    HighPerformance,
    LowPower,
}

/// Who created a WGPU acquisition's handles (TS `'caller' | 'flight'`): `Flight` for handles created
/// for Flight, `Caller` for exact borrowed handles.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u32)]
pub enum WgpuHostAcquisitionOwnership {
    Caller,
    Flight,
}

/// The presentation surface's current size, which every WGPU consumer reads once per frame (TS
/// `WgpuPresentationSurface`). The values are LIVE, never a snapshot: each read asks the provider for
/// the size the surface has now, so a resize is seen on the next read.
#[derive(Clone)]
pub struct WgpuPresentationSurface {
    pub height: Arc<dyn Fn() -> f32 + Send + Sync>,
    pub width: Arc<dyn Fn() -> f32 + Send + Sync>,
}

/// A WGPU device and presentation context acquired for a surface (TS `WgpuHostAcquisition`, an
/// Entity).
pub struct WgpuHostAcquisition {
    runtime: EntityRuntimeSlot,
    pub context: WgpuSurfaceContext,
    pub device: WgpuDevice,
    pub format: GpuTextureFormat,
    pub ownership: WgpuHostAcquisitionOwnership,
    pub surface: WgpuPresentationSurface,
}

/// Options for WGPU acquisition (TS `WgpuHostAcquisitionOptions`).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct WgpuHostAcquisitionOptions {
    pub format: Option<GpuTextureFormat>,
    pub power_preference: Option<GpuPowerPreference>,
}

/// Binds a device to a presentation surface (TS `WgpuSurfaceAttachment`).
#[derive(Clone)]
pub struct WgpuSurfaceAttachment {
    pub alpha_mode: GpuCanvasAlphaMode,
    pub device: WgpuDevice,
    pub format: GpuTextureFormat,
}

/// The configured swap-chain context and the resolved presentation surface (TS
/// `WgpuSurfaceAttachResult`).
#[derive(Clone)]
pub struct WgpuSurfaceAttachResult {
    pub context: WgpuSurfaceContext,
    pub surface: WgpuPresentationSurface,
}

/// The settled result of an asynchronous WGPU acquisition (TS `Promise`): a provider rejection is the
/// `Err` arm.
pub type WgpuProviderFuture<T> = Pin<Box<dyn Future<Output = Result<T, FlightError>> + Send>>;

/// Process-wide host seam for acquiring a WebGPU device and presentation context (TS
/// `HostWgpuCapability`). `create` is the allocating lane (as `HostGlCapability::create`);
/// `attach_surface` binds a device already in hand to another surface, or returns `None` when the
/// target cannot present; `release` ends an acquisition.
// flight-lint: allow(f64) `create` width and height are the TS Number device-pixel extent, carried as f64 for exact transport; the host narrows and validates them once where it writes its device extent (foreman-2c989291 parity, foreman-36006344)
#[derive(Clone)]
pub struct HostWgpuCapability {
    pub provider: ProviderRef,
    pub acquire: Arc<
        dyn Fn(&SurfaceRef, &WgpuHostAcquisitionOptions) -> WgpuProviderFuture<WgpuHostAcquisition>
            + Send
            + Sync,
    >,
    pub attach_surface: Arc<
        dyn Fn(&SurfaceRef, &WgpuSurfaceAttachment) -> Option<WgpuSurfaceAttachResult>
            + Send
            + Sync,
    >,
    pub create: Arc<dyn Fn(&Ref<AppWindow>, f64, f64) -> Option<NativeSurfaceHandle> + Send + Sync>,
    pub is_supported: Arc<dyn Fn() -> bool + Send + Sync>,
    pub release: Arc<dyn Fn(&WgpuHostAcquisition) + Send + Sync>,
}

/// The WGPU capability group (TS `HostWgpuCapabilities`). An omitted slot is capability absence.
#[derive(Clone, Default)]
pub struct HostWgpuCapabilities {
    pub context: Option<HostWgpuCapability>,
}

// The drawing API a `CanvasSurface` holds until `create_canvas_surface_from_native_handle` stores
// the acquired host context.
struct UnacquiredCanvas2DContext;

// The gradient an unacquired context makes: it holds no stops.
struct UnacquiredCanvas2DGradient;

// The construction placeholder `create_canvas_surface_from_native_handle` overwrites with the
// acquired context; the host context itself has no default.
impl Default for CanvasSurface {
    fn default() -> Self {
        return CanvasSurface {
            fields: SurfaceFields::default(),
            context: CanvasRenderingContext2D {
                provider: Arc::new(()),
                handle: Arc::new(UnacquiredCanvas2DContext),
            },
        };
    }
}

// flight-lint: allow(f64) the stop offset is a TS Number carried as f64 (foreman-536d86b7); this unacquired gradient ignores it
impl flight_host::Canvas2DGradient for UnacquiredCanvas2DGradient {
    fn add_color_stop(&self, _offset: f64, _color: &str) {}
}

// The placeholder's drawing API before a context is acquired: it draws nothing and measures zero.
// flight-lint: allow(f64) Canvas 2D spatial arguments are TS Numbers carried as f64 (foreman-536d86b7); this unacquired context ignores them
impl Canvas2DContext for UnacquiredCanvas2DContext {
    fn create_linear_gradient(
        &self,
        _x0: f64,
        _y0: f64,
        _x1: f64,
        _y1: f64,
    ) -> flight_host::CanvasGradient {
        return flight_host::CanvasGradient {
            provider: Arc::new(()),
            handle: Arc::new(UnacquiredCanvas2DGradient),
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
            handle: Arc::new(UnacquiredCanvas2DGradient),
        };
    }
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
        return CanvasTextMetrics::default();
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

impl Default for WgpuHostAcquisition {
    fn default() -> Self {
        return WgpuHostAcquisition {
            runtime: EntityRuntimeSlot::default(),
            context: WgpuSurfaceContext {
                provider: Arc::new(()),
                handle: Arc::new(()),
            },
            device: WgpuDevice {
                provider: Arc::new(()),
                handle: Arc::new(()),
            },
            format: String::new(),
            ownership: WgpuHostAcquisitionOwnership::Flight,
            surface: WgpuPresentationSurface::default(),
        };
    }
}

impl Default for WgpuPresentationSurface {
    fn default() -> Self {
        return WgpuPresentationSurface {
            height: Arc::new(|| 0.0),
            width: Arc::new(|| 0.0),
        };
    }
}

impl Deref for SurfaceBase {
    type Target = SurfaceFields;

    fn deref(&self) -> &SurfaceFields {
        return &self.fields;
    }
}

impl DerefMut for SurfaceBase {
    fn deref_mut(&mut self) -> &mut SurfaceFields {
        return &mut self.fields;
    }
}

impl Deref for CanvasSurface {
    type Target = SurfaceFields;

    fn deref(&self) -> &SurfaceFields {
        return &self.fields;
    }
}

impl DerefMut for CanvasSurface {
    fn deref_mut(&mut self) -> &mut SurfaceFields {
        return &mut self.fields;
    }
}

impl Surface for SurfaceBase {
    fn as_any(&self) -> &dyn Any {
        return self;
    }

    fn surface_fields(&self) -> &SurfaceFields {
        return &self.fields;
    }

    fn surface_fields_mut(&mut self) -> &mut SurfaceFields {
        return &mut self.fields;
    }
}

impl Surface for CanvasSurface {
    fn as_any(&self) -> &dyn Any {
        return self;
    }

    fn surface_fields(&self) -> &SurfaceFields {
        return &self.fields;
    }

    fn surface_fields_mut(&mut self) -> &mut SurfaceFields {
        return &mut self.fields;
    }
}

flight_entity::impl_entity!(SurfaceBase);

flight_entity::impl_entity!(CanvasSurface);

flight_entity::impl_entity!(WgpuHostAcquisition);
