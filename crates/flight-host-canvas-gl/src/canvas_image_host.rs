use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use flight_bitmap::Bitmap;
use flight_entity::throw_type_error;
use flight_host_canvas::{
    get_native_canvas_image_source_extent, get_native_canvas_surface_image_source,
};
use flight_image::contract::register_host_image_dimension_resolver;
use flight_image::{
    HostImageCapability, HostImageResourceFuture, create_image_resolver_state,
    create_image_resource,
};
use flight_render_gl::{GlExternalImageSource, create_gl_external_host_image_source};
use flight_surface::{HostCanvasCapability, SurfaceRef};

use crate::canvas_image_source::GlCanvasExternalSource;
use crate::types::GlCanvasImageHost;

/// Creates a GL image owner that extends `images` with `create_image_from_surface`: a surface the
/// host behind `canvas` created becomes a live GL external image of that surface, measured at its
/// current extent. Bitmap and URL images come from `images` unchanged, and every image the owner
/// issues carries `images`'s provider. A surface another host created, or one that is not a canvas
/// surface, throws a type error, as does any callback once the owner is destroyed.
pub fn create_gl_canvas_image_host(
    canvas: &HostCanvasCapability,
    images: &HostImageCapability,
) -> GlCanvasImageHost {
    let alive = Arc::new(AtomicBool::new(true));

    let surface_alive = alive.clone();
    let surface_canvas = canvas.clone();
    let surface_provider = images.provider.clone();
    let create_image_from_surface = Arc::new(move |surface: &SurfaceRef| {
        require_gl_canvas_image_host_alive(&surface_alive);
        let Some(source) = get_native_canvas_surface_image_source(&surface_canvas, surface) else {
            throw_type_error("GL canvas image host accepts only its canvas host's surfaces");
        };
        // A GL external source lends frames only, so the image is measured from its surface.
        let measured = source.clone();
        let mut resolver = create_image_resolver_state();
        register_host_image_dimension_resolver(
            &mut resolver,
            Arc::new(move |_image, out| {
                let Some((width, height)) = get_native_canvas_image_source_extent(&measured) else {
                    return false;
                };
                out.width = width;
                out.height = height;
                return true;
            }),
        );
        let external: Arc<dyn GlExternalImageSource> = Arc::new(GlCanvasExternalSource { source });
        let image = create_gl_external_host_image_source(surface_provider.clone(), external);
        return create_image_resource(Arc::new(image), &resolver);
    });

    let create_image_from_bitmap = images.create_image_from_bitmap.clone().map(|create| {
        let bitmap_alive = alive.clone();
        return Arc::new(move |bitmap: &Bitmap| {
            require_gl_canvas_image_host_alive(&bitmap_alive);
            return create(bitmap);
        }) as Arc<dyn Fn(&Bitmap) -> _ + Send + Sync>;
    });

    let load_alive = alive.clone();
    let load = images.load_image_from_url.clone();
    let load_image_from_url = Arc::new(
        move |url: String, cross_origin, signal| -> HostImageResourceFuture {
            require_gl_canvas_image_host_alive(&load_alive);
            return load(url, cross_origin, signal);
        },
    );

    return GlCanvasImageHost {
        alive,
        capability: HostImageCapability {
            create_image_from_bitmap,
            create_image_from_surface: Some(create_image_from_surface),
            load_image_from_url,
            provider: images.provider.clone(),
        },
    };
}

/// Fails every capability callback closed from now on. Images the owner already issued keep
/// reading their surfaces live.
pub fn destroy_gl_canvas_image_host(host: &GlCanvasImageHost) {
    host.alive.store(false, Ordering::Release);
}

/// The image capability, borrowed from the live owner.
pub fn get_gl_canvas_image_host_capability(host: &GlCanvasImageHost) -> &HostImageCapability {
    return &host.capability;
}

/// Whether the owner has been destroyed.
pub fn is_gl_canvas_image_host_destroyed(host: &GlCanvasImageHost) -> bool {
    return !host.alive.load(Ordering::Acquire);
}

fn require_gl_canvas_image_host_alive(alive: &AtomicBool) {
    if !alive.load(Ordering::Acquire) {
        throw_type_error("GL canvas image host has been destroyed");
    }
}
