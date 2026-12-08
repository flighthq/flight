//! flight-compiler: target-native

//! A texture's uv window as a standalone drawable, for canvas patterns.

// flight-lint: allow-file(f64) D1: uv windows and view extents are the TS Number lane
// flight-lint: allow-file(contract-vocabulary) D17 texture windows hand out host image handles drawn through the host Canvas 2D API

use std::sync::{Arc, RwLock};

use flight_entity::Ref;
use flight_geometry::create_vector2;
use flight_host::HostImageSource;
use flight_surface::get_surface_handle;
use flight_texture::{
    Texture, TextureDimension, TextureUvTransform, TextureVariant, get_texture_height,
    get_texture_source, get_texture_view_size, get_texture_width,
};

use crate::canvas_texture_resolver::{
    acquire_canvas_texture_resolver_surface, lock_canvas_texture_resolver, resolve_canvas_texture,
};
use crate::canvas_texture_view::{draw_canvas_texture_view, is_canvas_texture_filter_nearest};
use crate::types::{CanvasTextureResolvers, CanvasTextureWindowEntry, CanvasTextureWindowKey};

/// A 2D texture's uv window as one drawable (TS `resolveCanvasTextureWindowSource`). A texture
/// whose window is its whole, unflipped, unrotated source is that source. Any other window is drawn
/// once into an offscreen surface the resolver set owns, and drawn again only when the source, its
/// version, the texture's version, its uv window or its flips change. `None` when the texture has
/// no resolvable source, no extent, or no surface can be lent.
pub fn resolve_canvas_texture_window_source(
    resolvers: &CanvasTextureResolvers,
    texture: &Ref<Texture>,
) -> Option<Arc<HostImageSource>> {
    let guard = texture.read().unwrap();
    if guard.dimension() != TextureDimension::Texture2D {
        return None;
    }
    let source = resolve_canvas_texture(resolvers, &*guard)?;
    let fields = guard.texture_fields();
    let uv = [
        fields.uv_offset.x,
        fields.uv_offset.y,
        fields.uv_rotation,
        fields.uv_scale.x,
        fields.uv_scale.y,
    ];
    if uv == [0.0, 0.0, 0.0, 1.0, 1.0] && !fields.flip_x && !fields.flip_y {
        return Some(source);
    }
    let mut view = create_vector2(0.0, 0.0);
    get_texture_view_size(&mut view, &*guard);
    let backing = (get_texture_width(&*guard), get_texture_height(&*guard));
    if backing.0 <= 0 || backing.1 <= 0 || view.x <= 0.0 || view.y <= 0.0 {
        return None;
    }
    let image_version = get_texture_source(&*guard).map_or(-1, |image| {
        i64::from(image.read().unwrap().texture_source_fields().version)
    });
    let key = CanvasTextureWindowKey {
        flip_x: fields.flip_x,
        flip_y: fields.flip_y,
        image_version,
        source: Arc::as_ptr(&source) as usize,
        texture_version: fields.version,
        uv,
    };
    let texture_key = Arc::as_ptr(texture) as *const () as usize;
    if let Some(entry) = lock_canvas_texture_resolver(&resolvers.texture_windows).get(&texture_key)
        && entry.key == key
        && entry
            .texture
            .upgrade()
            .is_some_and(|alive| Arc::ptr_eq(&alive, texture))
    {
        return Some(entry.image.clone());
    }
    let width = view.x.ceil().max(1.0);
    let height = view.y.ceil().max(1.0);
    let surface = acquire_canvas_texture_resolver_surface(resolvers, width, height)?;
    let surface = surface.read().unwrap();
    let context = &surface.context.handle;
    context.set_transform(1.0, 0.0, 0.0, 1.0, 0.0, 0.0);
    context.clear_rect(0.0, 0.0, width, height);
    context
        .set_image_smoothing_enabled(!is_canvas_texture_filter_nearest(fields.sampler.mag_filter));
    draw_canvas_texture_view(&**context, &source, &*guard, width, height);
    let handle = get_surface_handle(&*surface)?;
    let image = Arc::new(HostImageSource {
        provider: handle.provider,
        handle: handle.handle,
    });
    lock_canvas_texture_resolver(&resolvers.texture_windows).insert(
        texture_key,
        CanvasTextureWindowEntry {
            image: image.clone(),
            key,
            texture: Arc::downgrade(texture) as std::sync::Weak<RwLock<Texture>>,
        },
    );
    return Some(image);
}
