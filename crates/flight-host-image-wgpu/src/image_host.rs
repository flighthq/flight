use std::sync::atomic::{AtomicBool, Ordering};
use std::collections::BTreeMap;
use std::sync::{Arc, Mutex, RwLock};

use base64::Engine;
use flight_bitmap::contract::{BitmapReadbackBackendReason, BitmapReadbackOutcome};
use flight_bitmap::{Bitmap, BitmapReadbackMode, HostBitmapReadbackCapability, create_bitmap};
use flight_buffer::get_array_buffer_storage;
use flight_entity::{get_record_value, throw_type_error};
use flight_host::HostImageSource;
use flight_host_image_codecs::{
    create_image_codecs_host, destroy_image_codecs_host, get_image_codecs_host_decode_capabilities,
};
use flight_host_net::{create_net_host, destroy_net_host, get_net_host_capability};
use flight_image::contract::register_host_image_dimension_resolver;
use flight_image::{
    HostImageCapability, HostImageDimensions, ImageCrossOrigin, ImageResolverState,
    create_image_resolver_state, create_image_resource,
};
use flight_image_codec::{DecodedImage, HostImageDecodeCapabilities};
use flight_net::{
    NetCredentials, NetRedirect, NetRequest, NetRequestOptions, NetResponseBody, NetResponseType,
};
use flight_render_wgpu::{WgpuExternalImageSource, create_wgpu_external_host_image_source};
use flight_texture::{AlphaType, PixelFormat};

use crate::image_source::ImmutableRgbaImageSource;
use crate::types::{WgpuImageHost, WgpuImageSourcePixels, WgpuImageSources};

struct WgpuImageHostProvider;

/// Creates one WGPU image owner using the native net and image-codec hosts with their default
/// redirect, connection, encoded-byte, dimension and decoded-pixel limits.
pub fn create_wgpu_image_host() -> WgpuImageHost {
    let net = create_net_host(None);
    let codecs = create_image_codecs_host(None);
    let net_capability = get_net_host_capability(&net).clone();
    let decode = get_image_codecs_host_decode_capabilities(&codecs).clone();
    let alive = Arc::new(AtomicBool::new(true));
    let provider: flight_host::ProviderRef = Arc::new(WgpuImageHostProvider);
    let sources: WgpuImageSources = Arc::new(Mutex::new(BTreeMap::new()));
    let mut resolver = create_image_resolver_state();
    register_host_image_dimension_resolver(&mut resolver, Arc::new(resolve_wgpu_source_dimensions));

    let bitmap_alive = alive.clone();
    let bitmap_provider = provider.clone();
    let bitmap_resolver = resolver.clone();
    let bitmap_sources = sources.clone();
    let create_image_from_bitmap = Arc::new(move |bitmap: &Bitmap| {
        require_alive(&bitmap_alive);
        let decoded = decoded_from_bitmap(bitmap);
        return create_resource(
            &bitmap_provider,
            &bitmap_resolver,
            &bitmap_sources,
            decoded,
        );
    });

    let load_alive = alive.clone();
    let load_provider = provider.clone();
    let load_resolver = resolver.clone();
    let load_sources = sources.clone();
    let load_image_from_url = Arc::new(
        move |url: String, cross_origin, signal| -> flight_image::HostImageResourceFuture {
            require_alive(&load_alive);
            if cross_origin == Some(ImageCrossOrigin::UseCredentials) {
                throw_type_error("native image host refuses credentialed image requests");
            }
            let alive = load_alive.clone();
            let decode = decode.clone();
            let net = net_capability.clone();
            let provider = load_provider.clone();
            let resolver = load_resolver.clone();
            let sources = load_sources.clone();
            return Box::pin(async move {
                let (bytes, mime_type) = load_encoded_image(&alive, &net, &url, signal).await;
                require_alive(&alive);
                let decoded = decode_image(&decode, bytes, &mime_type).await;
                require_alive(&alive);
                return create_resource(&provider, &resolver, &sources, decoded);
            });
        },
    );

    let readback_alive = alive.clone();
    let readback_provider = provider.clone();
    let readback_sources = sources.clone();
    let readback = HostBitmapReadbackCapability {
        provider: provider.clone(),
        read_bitmap: Arc::new(move |source, width, height, mode| {
            require_alive(&readback_alive);
            return read_wgpu_image_source(
                &readback_provider,
                &readback_sources,
                source,
                width,
                height,
                mode,
            );
        }),
    };

    let capability = HostImageCapability {
        create_image_from_bitmap: Some(create_image_from_bitmap),
        create_image_from_surface: None,
        load_image_from_url,
        provider: provider.clone(),
    };
    return WgpuImageHost {
        alive,
        capability,
        codecs,
        net,
        provider,
        readback,
        resolver,
        sources,
    };
}

/// Invalidates every retained capability callback and then shuts down the nested HTTP and codec
/// owners. Completed `ImageResource` values keep their immutable sources and remain usable.
pub fn destroy_wgpu_image_host(host: &mut WgpuImageHost) {
    if host.alive.swap(false, Ordering::AcqRel) {
        destroy_net_host(&mut host.net);
        destroy_image_codecs_host(&mut host.codecs);
    }
}

/// The image capability, borrowed from the live owner. Retained callback arcs also check the
/// owner's shared alive state and fail closed after destruction.
pub fn get_wgpu_image_host_capability(host: &WgpuImageHost) -> &HostImageCapability {
    return &host.capability;
}

/// The matching bitmap readback capability, borrowed from the live owner. It accepts only exact
/// source identities completed by this host and returns straight RGBA8 pixels.
pub fn get_wgpu_image_host_bitmap_readback_capability(
    host: &WgpuImageHost,
) -> &HostBitmapReadbackCapability {
    return &host.readback;
}

/// Clones the source carried by a resource completed by this live owner. A resource from another
/// provider, or one whose source identity is not registered with this owner, is refused.
pub fn get_wgpu_image_host_source(
    host: &WgpuImageHost,
    resource: &flight_entity::Ref<flight_image::ImageResource>,
) -> Option<Arc<HostImageSource>> {
    require_alive(&host.alive);
    let source = resource.read().unwrap().source.clone();
    source_pixels(&host.provider, &host.sources, &source)?;
    return Some(source);
}

/// The matching resolver state, borrowed from the live owner. It recognizes only this WGPU
/// external-source payload family.
pub fn get_wgpu_image_host_resolver_state(host: &WgpuImageHost) -> &ImageResolverState {
    return &host.resolver;
}

/// The provider identity shared by the capability and every source this host creates.
pub fn get_wgpu_image_host_provider(host: &WgpuImageHost) -> &flight_host::ProviderRef {
    return &host.provider;
}

/// Whether this owner and its capability callbacks have been invalidated.
pub fn is_wgpu_image_host_destroyed(host: &WgpuImageHost) -> bool {
    return !host.alive.load(Ordering::Acquire);
}

fn require_alive(alive: &AtomicBool) {
    if !alive.load(Ordering::Acquire) {
        throw_type_error("WGPU image host has been destroyed");
    }
}

fn create_resource(
    provider: &flight_host::ProviderRef,
    resolver: &ImageResolverState,
    sources: &WgpuImageSources,
    decoded: DecodedImage,
) -> flight_entity::Ref<flight_image::ImageResource> {
    let (width, height) = checked_dimensions(&decoded);
    let pixels: Arc<[u8]> = decoded.data.into();
    let source: Arc<dyn WgpuExternalImageSource> = Arc::new(ImmutableRgbaImageSource {
        height,
        pixels: pixels.clone(),
        width,
    });
    let source = Arc::new(create_wgpu_external_host_image_source(
        provider.clone(),
        source,
    ));
    let key = Arc::as_ptr(&source) as usize;
    let mut sources = sources.lock().unwrap();
    sources.retain(|_, entry| entry.source.strong_count() != 0);
    sources.insert(
        key,
        WgpuImageSourcePixels {
            height,
            pixels,
            source: Arc::downgrade(&source),
            width,
        },
    );
    drop(sources);
    return create_image_resource(source, resolver);
}

fn source_pixels(
    provider: &flight_host::ProviderRef,
    sources: &WgpuImageSources,
    source: &Arc<HostImageSource>,
) -> Option<WgpuImageSourcePixels> {
    if !Arc::ptr_eq(provider, &source.provider) {
        return None;
    }
    let entry = sources
        .lock()
        .unwrap()
        .get(&(Arc::as_ptr(source) as usize))?
        .clone();
    let registered = entry.source.upgrade()?;
    if !Arc::ptr_eq(&registered, source) {
        return None;
    }
    return Some(entry);
}

fn read_wgpu_image_source(
    provider: &flight_host::ProviderRef,
    sources: &WgpuImageSources,
    source: &Arc<HostImageSource>,
    width: u32,
    height: u32,
    mode: BitmapReadbackMode,
) -> BitmapReadbackOutcome {
    let Some(entry) = source_pixels(provider, sources, source) else {
        return BitmapReadbackOutcome {
            bitmap: None,
            reason: BitmapReadbackBackendReason::NoCanvas,
        };
    };
    if mode == BitmapReadbackMode::Probe {
        return BitmapReadbackOutcome {
            bitmap: None,
            reason: BitmapReadbackBackendReason::Ok,
        };
    }
    let Some(pixel_count) = usize::try_from(width)
        .ok()
        .and_then(|width| usize::try_from(height).ok().and_then(|height| width.checked_mul(height)))
    else {
        return BitmapReadbackOutcome {
            bitmap: None,
            reason: BitmapReadbackBackendReason::NoCanvas,
        };
    };
    if pixel_count > 64 * 1024 * 1024 {
        return BitmapReadbackOutcome {
            bitmap: None,
            reason: BitmapReadbackBackendReason::NoCanvas,
        };
    }
    let mut bitmap = create_bitmap(width, height, None);
    for y in 0..height {
        let source_y = u64::from(y) * u64::from(entry.height) / u64::from(height);
        for x in 0..width {
            let source_x = u64::from(x) * u64::from(entry.width) / u64::from(width);
            let source_offset = ((source_y * u64::from(entry.width) + source_x) * 4) as usize;
            let target_offset = ((u64::from(y) * u64::from(width) + u64::from(x)) * 4) as usize;
            bitmap.data[target_offset..target_offset + 4]
                .copy_from_slice(&entry.pixels[source_offset..source_offset + 4]);
        }
    }
    return BitmapReadbackOutcome {
        bitmap: Some(bitmap),
        reason: BitmapReadbackBackendReason::Ok,
    };
}

fn checked_dimensions(decoded: &DecodedImage) -> (u32, u32) {
    let Ok(width) = u32::try_from(decoded.width) else {
        throw_type_error("decoded image width exceeds the WGPU extent");
    };
    let Ok(height) = u32::try_from(decoded.height) else {
        throw_type_error("decoded image height exceeds the WGPU extent");
    };
    let Some(length) = decoded
        .width
        .checked_mul(decoded.height)
        .and_then(|pixels| pixels.checked_mul(4))
    else {
        throw_type_error("decoded image dimensions overflow");
    };
    if width == 0 || height == 0 || decoded.data.len() != length {
        throw_type_error("image decoder returned an invalid RGBA image");
    }
    return (width, height);
}

fn decoded_from_bitmap(bitmap: &Bitmap) -> DecodedImage {
    let width = bitmap.width as usize;
    let height = bitmap.height as usize;
    let Some(length) = width
        .checked_mul(height)
        .and_then(|pixels| pixels.checked_mul(4))
    else {
        throw_type_error("bitmap dimensions overflow");
    };
    if width == 0 || height == 0 || bitmap.data.len() != length {
        throw_type_error("bitmap has invalid RGBA dimensions");
    }
    let mut data = bitmap.data.to_vec();
    if bitmap.format == PixelFormat::Bgra8Unorm {
        for pixel in data.chunks_exact_mut(4) {
            pixel.swap(0, 2);
        }
    }
    if bitmap.alpha_type == AlphaType::Premultiplied {
        unpremultiply_rgba(&mut data);
    }
    return DecodedImage {
        data: data.into_boxed_slice(),
        height,
        width,
    };
}

fn unpremultiply_rgba(pixels: &mut [u8]) {
    for pixel in pixels.chunks_exact_mut(4) {
        let alpha = u32::from(pixel[3]);
        if alpha == 0 {
            pixel[..3].fill(0);
            continue;
        }
        for channel in &mut pixel[..3] {
            *channel = ((u32::from(*channel) * 255 + alpha / 2) / alpha).min(255) as u8;
        }
    }
}

fn resolve_wgpu_source_dimensions(
    source: &Arc<HostImageSource>,
    out: &mut HostImageDimensions,
) -> bool {
    let Some(source) = source
        .handle
        .downcast_ref::<Arc<dyn WgpuExternalImageSource>>()
    else {
        return false;
    };
    out.width = source.width();
    out.height = source.height();
    return true;
}

async fn load_encoded_image(
    alive: &AtomicBool,
    net: &flight_net::HostNetCapability,
    url: &str,
    signal: Option<flight_stream::AbortSignal>,
) -> (Vec<u8>, String) {
    if let Some(data) = url.strip_prefix("data:") {
        return decode_data_url(data);
    }
    if !url.starts_with("http://") && !url.starts_with("https://") {
        throw_type_error("native image host accepts only HTTP(S) and image data URLs");
    }
    let request = Arc::new(RwLock::new(NetRequest {
        method: "GET".to_string(),
        url: url.to_string(),
        headers: None,
        body: None,
        response_type: Some(NetResponseType::ArrayBuffer),
        timeout_ms: None,
        credentials: Some(NetCredentials::Omit),
        redirect: Some(NetRedirect::Follow),
    }));
    let options = Arc::new(RwLock::new(NetRequestOptions {
        progress: None,
        signal,
    }));
    let response = (net.send_net_request)(request, Some(options))
        .await
        .unwrap_or_else(|_| throw_type_error("native image request was rejected"));
    require_alive(alive);
    let response = response.read().unwrap();
    if !response.ok {
        throw_type_error("native image request failed");
    }
    let Some(NetResponseBody::Buffer(buffer)) = response.body.as_ref() else {
        throw_type_error("native image request did not return bytes");
    };
    let bytes = get_array_buffer_storage(buffer).read().unwrap().to_vec();
    let mime_type = get_record_value(&response.headers.read().unwrap(), "content-type")
        .map(|value| {
            value
                .split(';')
                .next()
                .unwrap_or("")
                .trim()
                .to_ascii_lowercase()
        })
        .filter(|value| !value.is_empty())
        .unwrap_or_else(|| sniff_mime_type(&bytes).to_string());
    return (bytes, mime_type);
}

fn decode_data_url(data: &str) -> (Vec<u8>, String) {
    let Some((metadata, encoded)) = data.split_once(',') else {
        throw_type_error("image data URL is malformed");
    };
    let mut parts = metadata.split(';');
    let mime_type = parts.next().unwrap_or("").to_ascii_lowercase();
    if !matches!(mime_type.as_str(), "image/png" | "image/jpeg")
        || !parts.any(|part| part.eq_ignore_ascii_case("base64"))
    {
        throw_type_error("native image host accepts base64 PNG and JPEG data URLs");
    }
    let bytes = base64::engine::general_purpose::STANDARD
        .decode(encoded)
        .unwrap_or_else(|_| throw_type_error("image data URL has invalid base64"));
    return (bytes, mime_type);
}

fn sniff_mime_type(bytes: &[u8]) -> &'static str {
    if bytes.starts_with(b"\x89PNG\r\n\x1a\n") {
        return "image/png";
    }
    if bytes.starts_with(&[0xff, 0xd8, 0xff]) {
        return "image/jpeg";
    }
    throw_type_error("native image response is not PNG or JPEG");
}

async fn decode_image(
    capabilities: &HostImageDecodeCapabilities,
    bytes: Vec<u8>,
    mime_type: &str,
) -> DecodedImage {
    let slot = match mime_type {
        "image/jpeg" => capabilities.jpeg.as_ref(),
        "image/png" => capabilities.png.as_ref(),
        _ => None,
    }
    .unwrap_or_else(|| throw_type_error("native image response has an unsupported MIME type"));
    let decoded = (slot.decode)(bytes, None).await;
    checked_dimensions(&decoded);
    return decoded;
}

impl Drop for WgpuImageHost {
    fn drop(&mut self) {
        destroy_wgpu_image_host(self);
    }
}
