//! Native canvas host lifetime, its Canvas 2D capability, and surface pixel readback.

use std::any::Any;
use std::sync::Arc;

use flight_font::{HostGlyphCapabilities, HostGlyphRasterizerCapability};
use flight_host::{
    Canvas2DContext, CanvasRenderingContext2D, HostImageSource, NativeSurfaceHandle, ProviderRef,
};
use flight_surface::{
    CanvasSurface, CanvasTextRaster, HostCanvasCapabilities, HostCanvasCapability, SurfaceRef,
    allocate_surface, get_surface_handle,
};

use crate::native_canvas::{
    NativeCanvas, create_native_canvas, destroy_native_canvas, get_native_canvas_extent,
    get_native_canvas_image_canvas, read_native_canvas_pixels, set_native_canvas_text_raster,
};
use crate::types::*;

/// The provider value behind a native canvas host's capability: identity only, no state.
struct NativeCanvasHostProvider;

fn create_native_canvas_context(
    provider: &ProviderRef,
    canvas: Arc<NativeCanvas>,
) -> CanvasRenderingContext2D {
    return CanvasRenderingContext2D {
        provider: provider.clone(),
        handle: canvas,
    };
}

/// Creates a native canvas host. Its surfaces draw text with `glyphs`' rasterizer (the faces a text
/// host registered); without one, text draws and measures nothing. It holds no OS resource, so
/// creation cannot fail.
pub fn create_native_canvas_host(glyphs: Option<&HostGlyphCapabilities>) -> NativeCanvasHost {
    let provider: ProviderRef = Arc::new(NativeCanvasHostProvider);
    let rasterizer = glyphs.and_then(|glyphs| glyphs.rasterizer.clone());
    let acquire_provider = provider.clone();
    let surface_provider = provider.clone();
    let destroy_provider = provider.clone();
    let raster_provider = provider.clone();
    let context = HostCanvasCapability {
        provider: provider.clone(),
        acquire: Arc::new(move |surface, _options| {
            let canvas = get_native_canvas(&acquire_provider, surface)?;
            return Some(create_native_canvas_context(&acquire_provider, canvas));
        }),
        create: Arc::new(|_window, _width, _height, _options| None),
        create_surface: Arc::new(move |width, height| {
            return create_native_canvas_surface(&surface_provider, &rasterizer, width, height);
        }),
        destroy_surface: Arc::new(move |surface| {
            let erased: SurfaceRef = surface.clone();
            if let Some(canvas) = get_native_canvas(&destroy_provider, &erased) {
                destroy_native_canvas(&canvas);
            }
        }),
        release: Arc::new(|_surface| {}),
        set_text_raster: Some(Arc::new(move |surface, raster: &CanvasTextRaster| {
            let Some(canvas) = get_native_canvas(&raster_provider, surface) else {
                return false;
            };
            set_native_canvas_text_raster(&canvas, raster);
            return true;
        })),
    };
    return NativeCanvasHost {
        capabilities: HostCanvasCapabilities {
            context: Some(context.clone()),
        },
        context,
        glyphs: glyphs.and_then(|glyphs| glyphs.rasterizer.clone()),
    };
}

/// An image source holding a copy of `pixels`, straight-alpha RGBA rows of `width`x`height`, that
/// this host's contexts draw with `drawImage` and fill patterns with. Pixels whose length is not
/// `width * height * 4`, or an extent the rasterizer cannot allocate, create nothing.
pub fn create_native_canvas_image_source(
    host: &NativeCanvasHost,
    width: u32,
    height: u32,
    pixels: &[u8],
) -> Option<Arc<HostImageSource>> {
    return create_native_canvas_provider_image_source(
        &host.context.provider,
        width,
        height,
        pixels,
    );
}

// The private canvas behind a surface this provider created; any other surface has none.
// A native canvas image stamped with `provider`, holding a copy of straight RGBA `pixels`.
pub(crate) fn create_native_canvas_provider_image_source(
    provider: &ProviderRef,
    width: u32,
    height: u32,
    pixels: &[u8],
) -> Option<Arc<HostImageSource>> {
    let length = (width as usize)
        .checked_mul(height as usize)
        .and_then(|count| count.checked_mul(4));
    if length != Some(pixels.len()) {
        return None;
    }
    let canvas = Arc::new(create_native_canvas(provider, width, height, None)?);
    canvas.put_image_data(pixels, width, height, 0, 0);
    return Some(Arc::new(HostImageSource {
        provider: provider.clone(),
        handle: canvas,
    }));
}

// flight-lint: allow(f64) D1: the canvas extent is the TS Number device-pixel width and height HostCanvasCapability carries; it truncates once to whole pixels here
// A drawable of `width`x`height` device pixels with its 2D context acquired. As a canvas element's
// `width` does, the extent truncates to whole pixels; an extent under one pixel, or one the
// rasterizer cannot allocate, creates nothing.
fn create_native_canvas_surface(
    provider: &ProviderRef,
    glyphs: &Option<HostGlyphRasterizerCapability>,
    width: f64,
    height: f64,
) -> Option<flight_entity::Ref<CanvasSurface>> {
    if !(width.is_finite() && height.is_finite() && width >= 1.0 && height >= 1.0) {
        return None;
    }
    if width > u32::MAX as f64 || height > u32::MAX as f64 {
        return None;
    }
    let canvas = Arc::new(create_native_canvas(
        provider,
        width as u32,
        height as u32,
        glyphs.clone(),
    )?);
    let handle: Arc<dyn Any + Send + Sync> = canvas.clone();
    let surface: flight_entity::Ref<CanvasSurface> = allocate_surface(Some(NativeSurfaceHandle {
        provider: provider.clone(),
        handle,
    }));
    surface.write().unwrap().context = create_native_canvas_context(provider, canvas);
    return Some(surface);
}

pub(crate) fn get_native_canvas(
    provider: &ProviderRef,
    surface: &SurfaceRef,
) -> Option<Arc<NativeCanvas>> {
    let handle = get_surface_handle(&*surface.read().unwrap())?;
    if !Arc::ptr_eq(&handle.provider, provider) {
        return None;
    }
    return handle.handle.downcast::<NativeCanvas>().ok();
}

/// Borrows the canvas capability group, with its `context` slot filled.
pub fn get_native_canvas_host_capabilities(host: &NativeCanvasHost) -> &HostCanvasCapabilities {
    return &host.capabilities;
}

/// Borrows the Canvas 2D capability.
pub fn get_native_canvas_host_capability(host: &NativeCanvasHost) -> &HostCanvasCapability {
    return &host.context;
}

/// The current device extent of a native canvas image source: a surface lent through
/// `get_native_canvas_surface_image_source`, or an image a native canvas image host issued. It reads
/// the canvas live, so a resized surface reports its new extent. `None` for a source that is not a
/// native canvas, or whose surface was destroyed.
pub fn get_native_canvas_image_source_extent(source: &HostImageSource) -> Option<(u32, u32)> {
    let canvas = get_native_canvas_image_canvas(source)?;
    let (width, height) = get_native_canvas_extent(&canvas);
    if width == 0 || height == 0 {
        return None;
    }
    return Some((width, height));
}

/// A native canvas surface as an image source (as a DOM canvas element is one), for the contexts of
/// the host that lent `canvas` to draw with `drawImage`, or for a backend to upload. It reads the
/// surface live: drawing on the surface later shows in later draws and reads, and a destroyed
/// surface draws and reads nothing. A surface another host created has none.
pub fn get_native_canvas_surface_image_source(
    canvas: &HostCanvasCapability,
    surface: &SurfaceRef,
) -> Option<Arc<HostImageSource>> {
    let native = get_native_canvas(&canvas.provider, surface)?;
    return Some(Arc::new(HostImageSource {
        provider: canvas.provider.clone(),
        handle: native,
    }));
}

/// Copies a native canvas image source's current pixels into `out` as straight-alpha RGBA rows, top
/// row first, and returns its device extent. `None`, with `out` unchanged, for a source that is not
/// a native canvas, or whose surface was destroyed.
pub fn read_native_canvas_image_source_pixels(
    out: &mut Vec<u8>,
    source: &HostImageSource,
) -> Option<(u32, u32)> {
    let canvas = get_native_canvas_image_canvas(source)?;
    return read_native_canvas_pixels(out, &canvas);
}

/// Copies a native canvas surface's pixels into `out` as straight-alpha RGBA rows, top row first,
/// and returns its device extent. A surface this host did not create, or one it destroyed, reads
/// nothing.
pub fn read_native_canvas_surface_pixels(
    out: &mut Vec<u8>,
    host: &NativeCanvasHost,
    surface: &SurfaceRef,
) -> Option<(u32, u32)> {
    let canvas = get_native_canvas(&host.context.provider, surface)?;
    return read_native_canvas_pixels(out, &canvas);
}
