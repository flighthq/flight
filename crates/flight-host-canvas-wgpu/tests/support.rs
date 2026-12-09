use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use flight_entity::Ref;
use flight_host::{Canvas2DContext, ProviderRef};
use flight_host_canvas::{NativeCanvasHost, create_native_canvas_host};
use flight_image::{HostImageCapability, ImageResource};
use flight_render_wgpu::WgpuExternalImageSource;
use flight_surface::{CanvasSurface, HostCanvasCapability};

struct TestImagesProvider;

/// A native canvas host and its lent capability.
pub fn create_test_canvas() -> (NativeCanvasHost, HostCanvasCapability) {
    let host = create_native_canvas_host(None);
    let capability = flight_host_canvas::get_native_canvas_host_capability(&host).clone();
    return (host, capability);
}

/// An image capability standing in for the WGPU image host: it counts the bitmap and URL calls the
/// canvas image host forwards and never completes a URL load.
pub fn create_test_images() -> (HostImageCapability, Arc<AtomicUsize>) {
    let calls = Arc::new(AtomicUsize::new(0));
    let bitmap_calls = calls.clone();
    let url_calls = calls.clone();
    let provider: ProviderRef = Arc::new(TestImagesProvider);
    let capability = HostImageCapability {
        create_image_from_bitmap: Some(Arc::new(move |_bitmap| {
            bitmap_calls.fetch_add(1, Ordering::SeqCst);
            flight_entity::throw_type_error("the test images create no bitmap images");
        })),
        create_image_from_surface: None,
        load_image_from_url: Arc::new(move |_url, _cross_origin, _signal| {
            url_calls.fetch_add(1, Ordering::SeqCst);
            return Box::pin(std::future::pending());
        }),
        provider,
    };
    return (capability, calls);
}

/// A device and queue on the noop backend; copies record nothing readable.
pub fn create_test_queue() -> (wgpu::Device, wgpu::Queue) {
    let mut descriptor = wgpu::InstanceDescriptor::new_without_display_handle();
    descriptor.backends = wgpu::Backends::NOOP;
    descriptor.backend_options.noop.enable = true;
    let instance = wgpu::Instance::new(descriptor);
    let adapter =
        pollster::block_on(instance.request_adapter(&wgpu::RequestAdapterOptions::default()))
            .expect("the noop adapter");
    return pollster::block_on(adapter.request_device(&wgpu::DeviceDescriptor::default()))
        .expect("the noop device");
}

/// An RGBA8 texture the external copies write into.
pub fn create_test_texture(device: &wgpu::Device, width: u32, height: u32) -> wgpu::Texture {
    return device.create_texture(&wgpu::TextureDescriptor {
        label: None,
        size: wgpu::Extent3d {
            width,
            height,
            depth_or_array_layers: 1,
        },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: wgpu::TextureFormat::Rgba8Unorm,
        usage: wgpu::TextureUsages::COPY_DST | wgpu::TextureUsages::TEXTURE_BINDING,
        view_formats: &[],
    });
}

/// The canvas a surface draws through.
pub fn get_test_context(surface: &Ref<CanvasSurface>) -> Arc<dyn Canvas2DContext> {
    return surface.read().unwrap().context.handle.clone();
}

/// The WGPU external source an issued image carries.
pub fn get_test_external_source(image: &Ref<ImageResource>) -> Arc<dyn WgpuExternalImageSource> {
    return image
        .read()
        .unwrap()
        .source
        .handle
        .downcast_ref::<Arc<dyn WgpuExternalImageSource>>()
        .expect("a WGPU external image")
        .clone();
}

/// Whether `body` throws the SDK's type error.
pub fn throws(body: impl FnOnce()) -> bool {
    return std::panic::catch_unwind(std::panic::AssertUnwindSafe(body)).is_err();
}
