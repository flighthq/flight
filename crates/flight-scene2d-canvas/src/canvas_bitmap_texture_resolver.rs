//! flight-compiler: target-native

//! The texture resolver for bitmaps: each bitmap materialized once as a host image per version.

// flight-lint: allow-file(contract-vocabulary) D17 texture resolution hands out host image handles and caches them by bitmap identity

use std::any::Any;
use std::sync::Arc;

use flight_bitmap::{BITMAP_TEXTURE_SOURCE_KIND, Bitmap};
use flight_host::HostImageSource;
use flight_image::{HostImageCapability, create_image_resource_from_bitmap};
use flight_texture::{TextureSource, TextureVariant, get_texture_source};

use crate::canvas_texture_resolver::{
    lock_canvas_texture_resolver, register_canvas_texture_resolver,
};
use crate::types::{CanvasBitmapImageEntry, CanvasTextureResolvers};

/// Registers the bitmap resolver: a texture over a `Bitmap` draws an image `host_image` makes from
/// the bitmap's pixels. The image is cached per bitmap and made again when the bitmap's version
/// moves; a host that cannot make images from bitmaps resolves nothing.
pub fn register_canvas_bitmap_texture_resolver(
    host_image: HostImageCapability,
    resolvers: &CanvasTextureResolvers,
) {
    register_canvas_texture_resolver(
        resolvers,
        BITMAP_TEXTURE_SOURCE_KIND.to_string(),
        Some(Arc::new(
            move |resolvers: &CanvasTextureResolvers, texture: &dyn TextureVariant| {
                return resolve_canvas_bitmap_texture(&host_image, resolvers, texture);
            },
        )),
    );
}

fn resolve_canvas_bitmap_texture(
    host_image: &HostImageCapability,
    resolvers: &CanvasTextureResolvers,
    texture: &dyn TextureVariant,
) -> Option<Arc<HostImageSource>> {
    let source_ref = get_texture_source(texture)?;
    let key = Arc::as_ptr(&source_ref) as *const () as usize;
    let source = source_ref.read().unwrap();
    let bitmap = (&*source as &dyn Any).downcast_ref::<Bitmap>()?;
    let version = bitmap.texture_source_fields().version;
    let mut cache = lock_canvas_texture_resolver(&resolvers.bitmap_images);
    if let Some(entry) = cache.get(&key)
        && entry.version == version
        && entry
            .bitmap
            .upgrade()
            .is_some_and(|alive| Arc::ptr_eq(&alive, &source_ref))
    {
        return Some(entry.image.clone());
    }
    let image = create_image_resource_from_bitmap(host_image, bitmap)?;
    let image = image.read().unwrap().source.clone();
    cache.insert(
        key,
        CanvasBitmapImageEntry {
            bitmap: Arc::downgrade(&source_ref),
            image: image.clone(),
            version,
        },
    );
    return Some(image);
}
