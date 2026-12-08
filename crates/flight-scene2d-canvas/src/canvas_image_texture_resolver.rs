//! flight-compiler: target-native

//! The texture resolver for image resources: the image's own host source.

// flight-lint: allow-file(contract-vocabulary) D17 texture resolution hands out the host image handle the resource holds

use std::any::Any;
use std::sync::Arc;

use flight_host::HostImageSource;
use flight_image::{IMAGE_TEXTURE_SOURCE_KIND, ImageResource};
use flight_texture::{TextureVariant, get_texture_source};

use crate::canvas_texture_resolver::register_canvas_texture_resolver;
use crate::types::CanvasTextureResolvers;

/// Registers the image resolver: a texture over an `ImageResource` draws the resource's host
/// source directly.
pub fn register_canvas_image_texture_resolver(resolvers: &CanvasTextureResolvers) {
    register_canvas_texture_resolver(
        resolvers,
        IMAGE_TEXTURE_SOURCE_KIND.to_string(),
        Some(Arc::new(
            |_resolvers: &CanvasTextureResolvers, texture: &dyn TextureVariant| {
                return resolve_canvas_image_texture(texture);
            },
        )),
    );
}

fn resolve_canvas_image_texture(texture: &dyn TextureVariant) -> Option<Arc<HostImageSource>> {
    let source = get_texture_source(texture)?;
    let source = source.read().unwrap();
    let image = (&*source as &dyn Any).downcast_ref::<ImageResource>()?;
    return Some(image.source.clone());
}
