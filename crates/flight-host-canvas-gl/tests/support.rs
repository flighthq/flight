use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use flight_entity::Ref;
use flight_host::{Canvas2DContext, ProviderRef};
use flight_host_canvas::{NativeCanvasHost, create_native_canvas_host};
use flight_image::{HostImageCapability, ImageResource};
use flight_render_gl::GlExternalImageSource;
use flight_surface::{CanvasSurface, HostCanvasCapability};

struct TestImagesProvider;

/// A native canvas host and its lent capability.
pub fn create_test_canvas() -> (NativeCanvasHost, HostCanvasCapability) {
    let host = create_native_canvas_host(None);
    let capability = flight_host_canvas::get_native_canvas_host_capability(&host).clone();
    return (host, capability);
}

/// An image capability standing in for a GL image host: it counts the bitmap and URL calls the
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

/// The canvas a surface draws through.
pub fn get_test_context(surface: &Ref<CanvasSurface>) -> Arc<dyn Canvas2DContext> {
    return surface.read().unwrap().context.handle.clone();
}

/// The GL external source an issued image carries.
pub fn get_test_external_source(image: &Ref<ImageResource>) -> Arc<dyn GlExternalImageSource> {
    return image
        .read()
        .unwrap()
        .source
        .handle
        .downcast_ref::<Arc<dyn GlExternalImageSource>>()
        .expect("a GL external image")
        .clone();
}

/// The frame a source lends, as (width, height, pixels), or `None` when it lends none.
pub fn read_test_frame(source: &dyn GlExternalImageSource) -> Option<(u32, u32, Vec<u8>)> {
    let mut frame = None;
    let lent = source.with_current_rgba8_frame(&mut |width, height, pixels| {
        frame = Some((width, height, pixels.to_vec()));
    });
    assert_eq!(lent, frame.is_some());
    return frame;
}

/// Whether `body` throws the SDK's type error.
pub fn throws(body: impl FnOnce()) -> bool {
    return std::panic::catch_unwind(std::panic::AssertUnwindSafe(body)).is_err();
}
