//! A host image capability whose images a native canvas draws: bitmaps copied into native canvas
//! images, native canvas surfaces lent live, and URL images fetched and decoded through the host
//! net and decode capabilities it is given.

// flight-lint: allow-file(contract-vocabulary) D26 native image host: the HostImageSource handles it issues are native canvases, narrowed only here and by the canvas that draws them

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use flight_bitmap::contract::{BitmapReadbackBackendReason, BitmapReadbackOutcome};
use flight_bitmap::{Bitmap, BitmapReadbackMode, HostBitmapReadbackCapability, create_bitmap};
use flight_entity::{Ref, throw_type_error};
use flight_host::{Canvas2DContext, HostImageSource, ProviderRef};
use flight_image::contract::register_host_image_dimension_resolver;
use flight_image::{
    HostImageCapability, HostImageDimensions, ImageCrossOrigin, ImageResolverState, ImageResource,
    create_image_resolver_state, create_image_resource,
};
use flight_image_codec::HostImageDecodeCapabilities;
use flight_image_fetch::{
    decode_fetched_image, fetch_image_url_bytes, validate_decoded_image_extent,
};
use flight_net::HostNetCapability;
use flight_surface::SurfaceRef;
use flight_texture::{AlphaType, PixelFormat};

use crate::native_canvas::{get_native_canvas_extent, get_native_canvas_image_canvas};
use crate::native_canvas_host::{create_native_canvas_provider_image_source, get_native_canvas};
use crate::types::*;

/// Creates a native canvas image host over `canvas`: its images are native canvas images that
/// `canvas`'s contexts draw. `create_image_from_bitmap` copies a bitmap's pixels (BGRA and
/// premultiplied bitmaps converted to straight RGBA); `create_image_from_surface` lends one of
/// `canvas`'s surfaces live; `load_image_from_url` fetches base64 PNG and JPEG data URLs and
/// HTTP(S) images through `net` and decodes them with `decode`. Credentialed requests, URLs the
/// fetch layer refuses, foreign surfaces and invalid bitmaps throw type errors. Its resolver state
/// measures the images it issues, and its readback capability reads them back as straight RGBA.
pub fn create_native_canvas_image_host(
    canvas: &NativeCanvasHost,
    net: HostNetCapability,
    decode: HostImageDecodeCapabilities,
) -> NativeCanvasImageHost {
    let alive = Arc::new(AtomicBool::new(true));
    let provider: ProviderRef = canvas.context.provider.clone();
    let mut resolver = create_image_resolver_state();
    let measure_provider = provider.clone();
    register_host_image_dimension_resolver(
        &mut resolver,
        Arc::new(move |source, out| {
            return measure_native_canvas_image(&measure_provider, source, out);
        }),
    );
    let images = Arc::new(NativeCanvasImageHostImages {
        provider: provider.clone(),
        resolver: resolver.clone(),
    });

    let bitmap_alive = alive.clone();
    let bitmap_images = images.clone();
    let create_image_from_bitmap = Arc::new(move |bitmap: &Bitmap| {
        require_native_canvas_image_host_alive(&bitmap_alive);
        let (width, height, pixels) = read_native_canvas_bitmap_rgba(bitmap);
        return create_native_canvas_image_resource(&bitmap_images, width, height, &pixels);
    });

    let surface_alive = alive.clone();
    let surface_images = images.clone();
    let create_image_from_surface = Arc::new(move |surface: &SurfaceRef| {
        require_native_canvas_image_host_alive(&surface_alive);
        let provider = &surface_images.provider;
        let Some(canvas) = get_native_canvas(provider, surface) else {
            throw_type_error("native canvas image host accepts only its canvas host's surfaces");
        };
        let source = Arc::new(HostImageSource {
            provider: provider.clone(),
            handle: canvas,
        });
        return create_image_resource(source, &surface_images.resolver);
    });

    let load_alive = alive.clone();
    let load_images = images.clone();
    let load_image_from_url = Arc::new(
        move |url: String, cross_origin, signal| -> flight_image::HostImageResourceFuture {
            require_native_canvas_image_host_alive(&load_alive);
            if cross_origin == Some(ImageCrossOrigin::UseCredentials) {
                throw_type_error("native image host refuses credentialed image requests");
            }
            let alive = load_alive.clone();
            let images = load_images.clone();
            let net = net.clone();
            let decode = decode.clone();
            return Box::pin(async move {
                let (bytes, mime_type) = fetch_image_url_bytes(&net, &url, signal).await;
                require_native_canvas_image_host_alive(&alive);
                let decoded = decode_fetched_image(&decode, bytes, &mime_type).await;
                require_native_canvas_image_host_alive(&alive);
                let (width, height) = validate_decoded_image_extent(&decoded);
                return create_native_canvas_image_resource(&images, width, height, &decoded.data);
            });
        },
    );

    let readback_alive = alive.clone();
    let readback_provider = provider.clone();
    let readback = HostBitmapReadbackCapability {
        provider: provider.clone(),
        read_bitmap: Arc::new(move |source, width, height, mode| {
            require_native_canvas_image_host_alive(&readback_alive);
            return read_native_canvas_image_bitmap(
                &readback_provider,
                source,
                width,
                height,
                mode,
            );
        }),
    };

    return NativeCanvasImageHost {
        alive,
        capability: HostImageCapability {
            create_image_from_bitmap: Some(create_image_from_bitmap),
            create_image_from_surface: Some(create_image_from_surface),
            load_image_from_url,
            provider,
        },
        readback,
        resolver,
    };
}

fn create_native_canvas_image_resource(
    images: &NativeCanvasImageHostImages,
    width: u32,
    height: u32,
    pixels: &[u8],
) -> Ref<ImageResource> {
    let provider = &images.provider;
    let Some(source) = create_native_canvas_provider_image_source(provider, width, height, pixels)
    else {
        throw_type_error("native canvas image host cannot allocate the image");
    };
    return create_image_resource(source, &images.resolver);
}

/// Invalidates every capability callback the host lent; later calls throw. Images it already
/// issued stay drawable.
pub fn destroy_native_canvas_image_host(host: &NativeCanvasImageHost) {
    host.alive.store(false, Ordering::Release);
}

/// Borrows the bitmap readback capability: it reads this host's images back as straight RGBA,
/// scaled nearest to the requested extent, and refuses any other source.
pub fn get_native_canvas_image_host_bitmap_readback_capability(
    host: &NativeCanvasImageHost,
) -> &HostBitmapReadbackCapability {
    return &host.readback;
}

// The native canvas behind a source this host's provider issued.
fn get_native_canvas_image_host_canvas(
    provider: &ProviderRef,
    source: &HostImageSource,
) -> Option<Arc<crate::native_canvas::NativeCanvas>> {
    if !Arc::ptr_eq(provider, &source.provider) {
        return None;
    }
    return get_native_canvas_image_canvas(source);
}

/// Borrows the image capability.
pub fn get_native_canvas_image_host_capability(
    host: &NativeCanvasImageHost,
) -> &HostImageCapability {
    return &host.capability;
}

/// Borrows the resolver state that measures this host's images.
pub fn get_native_canvas_image_host_resolver_state(
    host: &NativeCanvasImageHost,
) -> &ImageResolverState {
    return &host.resolver;
}

/// Whether the host has been destroyed.
pub fn is_native_canvas_image_host_destroyed(host: &NativeCanvasImageHost) -> bool {
    return !host.alive.load(Ordering::Acquire);
}

fn measure_native_canvas_image(
    provider: &ProviderRef,
    source: &Arc<HostImageSource>,
    out: &mut HostImageDimensions,
) -> bool {
    let Some(canvas) = get_native_canvas_image_host_canvas(provider, source) else {
        return false;
    };
    let (width, height) = get_native_canvas_extent(&canvas);
    out.width = width;
    out.height = height;
    return true;
}

// A bitmap's pixels as straight RGBA rows. Throws for an empty bitmap or one whose data does not
// fit its extent.
fn read_native_canvas_bitmap_rgba(bitmap: &Bitmap) -> (u32, u32, Vec<u8>) {
    let (width, height) = (bitmap.width, bitmap.height);
    let length = (width as usize)
        .checked_mul(height as usize)
        .and_then(|count| count.checked_mul(4));
    if width == 0 || height == 0 || length != Some(bitmap.data.len()) {
        throw_type_error("bitmap has invalid RGBA dimensions");
    }
    let mut pixels = bitmap.data.to_vec();
    if bitmap.format == PixelFormat::Bgra8Unorm {
        for pixel in pixels.chunks_exact_mut(4) {
            pixel.swap(0, 2);
        }
    }
    if bitmap.alpha_type == AlphaType::Premultiplied {
        for pixel in pixels.chunks_exact_mut(4) {
            let alpha = u32::from(pixel[3]);
            for channel in &mut pixel[..3] {
                *channel = match alpha {
                    0 => 0,
                    _ => ((u32::from(*channel) * 255 + alpha / 2) / alpha).min(255) as u8,
                };
            }
        }
    }
    return (width, height, pixels);
}

// Reads one of this host's images back at `width`x`height`, sampling nearest. Probing reports
// whether it could; a foreign source or an extent over 64 Mi pixels reads nothing.
fn read_native_canvas_image_bitmap(
    provider: &ProviderRef,
    source: &Arc<HostImageSource>,
    width: u32,
    height: u32,
    mode: BitmapReadbackMode,
) -> BitmapReadbackOutcome {
    let refused = BitmapReadbackOutcome {
        bitmap: None,
        reason: BitmapReadbackBackendReason::NoCanvas,
    };
    let Some(canvas) = get_native_canvas_image_host_canvas(provider, source) else {
        return refused;
    };
    if mode == BitmapReadbackMode::Probe {
        return BitmapReadbackOutcome {
            bitmap: None,
            reason: BitmapReadbackBackendReason::Ok,
        };
    }
    let (source_width, source_height) = get_native_canvas_extent(&canvas);
    let count = u64::from(width) * u64::from(height);
    if count == 0 || count > 64 * 1024 * 1024 || source_width == 0 || source_height == 0 {
        return refused;
    }
    let mut pixels = Vec::new();
    if !canvas.get_image_data(&mut pixels, 0, 0, source_width, source_height) {
        return refused;
    }
    let mut bitmap = create_bitmap(width, height, None);
    for y in 0..u64::from(height) {
        let source_y = y * u64::from(source_height) / u64::from(height);
        for x in 0..u64::from(width) {
            let source_x = x * u64::from(source_width) / u64::from(width);
            let from = ((source_y * u64::from(source_width) + source_x) * 4) as usize;
            let to = ((y * u64::from(width) + x) * 4) as usize;
            bitmap.data[to..to + 4].copy_from_slice(&pixels[from..from + 4]);
        }
    }
    return BitmapReadbackOutcome {
        bitmap: Some(bitmap),
        reason: BitmapReadbackBackendReason::Ok,
    };
}

fn require_native_canvas_image_host_alive(alive: &AtomicBool) {
    if !alive.load(Ordering::Acquire) {
        throw_type_error("native canvas image host has been destroyed");
    }
}
