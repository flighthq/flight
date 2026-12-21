//! flight-compiler: target-native

//! The canvas resources textures and shape fills resolve through: a resolver per texture source
//! kind, and offscreen surfaces from the canvas host, owned by the resolver set until it is
//! destroyed.

// flight-lint: allow-file(f64) D1: surface extents are the TS Number device-pixel lane HostCanvasCapability carries
// flight-lint: allow-file(contract-vocabulary) D17 texture resolution hands out host image handles and stores resolver callbacks keyed by source kind

use std::collections::HashMap;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use flight_entity::Ref;
use flight_host::HostImageSource;
use flight_log::LogStateRef;
use flight_render::{
    RenderRegistryTable, are_render_registries_guards_enabled, enable_render_registries_guards,
};
use flight_surface::{CanvasSurface, HostCanvasCapability};
use flight_texture::{
    TextureDimension, TextureSourceKind, TextureVariant, get_texture_source_kind,
};

use crate::types::{
    CanvasRenderState, CanvasTextureResolver, CanvasTextureResolverMiss, CanvasTextureResolvers,
};

/// A resolver set over `canvas_host` with nothing registered: what it can resolve is exactly what
/// the caller registers. Share it (`Arc`) between a canvas renderer and the shape rasterizers other
/// backends register, to share its caches and surfaces.
pub fn create_canvas_texture_resolvers(
    canvas_host: HostCanvasCapability,
) -> Arc<CanvasTextureResolvers> {
    return Arc::new(CanvasTextureResolvers {
        canvas_host,
        bitmap_images: Mutex::new(HashMap::new()),
        owned_surfaces: Mutex::new(Vec::new()),
        registry: Mutex::new(HashMap::new()),
        registry_miss: Mutex::new(None),
        texture_windows: Mutex::new(HashMap::new()),
    });
}

/// Lends an offscreen surface of `width`x`height` device pixels from the canvas host, owned by
/// `resolvers` until `destroy_canvas_texture_resolvers`; `None` when the host lends none.
pub fn acquire_canvas_texture_resolver_surface(
    resolvers: &CanvasTextureResolvers,
    width: f64,
    height: f64,
) -> Option<Ref<CanvasSurface>> {
    let surface = (resolvers.canvas_host.create_surface)(width, height)?;
    lock_canvas_texture_resolver(&resolvers.owned_surfaces).push(surface.clone());
    return Some(surface);
}

/// Reports whether the shared registry guards observe this state's texture misses.
pub fn are_canvas_texture_resolver_guards_enabled(state: &CanvasRenderState) -> bool {
    return are_render_registries_guards_enabled(state);
}

/// Frees every surface the set lent through its canvas host and empties its registry, miss seam
/// and caches. The set stays usable: registering again makes it resolve again.
pub fn destroy_canvas_texture_resolvers(resolvers: &CanvasTextureResolvers) {
    let surfaces = std::mem::take(&mut *lock_canvas_texture_resolver(
        &resolvers.owned_surfaces,
    ));
    for surface in &surfaces {
        (resolvers.canvas_host.destroy_surface)(surface);
    }
    lock_canvas_texture_resolver(&resolvers.registry).clear();
    *lock_canvas_texture_resolver(&resolvers.registry_miss) = None;
    lock_canvas_texture_resolver(&resolvers.bitmap_images).clear();
    lock_canvas_texture_resolver(&resolvers.texture_windows).clear();
}

/// Routes texture misses through the state's registry guards, updating the log on repeated calls.
pub fn enable_canvas_texture_resolver_guards(
    state: &mut CanvasRenderState,
    log_state: Option<LogStateRef>,
) {
    enable_render_registries_guards(state, log_state);
}

pub(crate) fn lock_canvas_texture_resolver<T>(table: &Mutex<T>) -> MutexGuard<'_, T> {
    return table.lock().unwrap_or_else(PoisonError::into_inner);
}

/// Registers `resolver` for textures whose source is of `source_kind`, replacing any there;
/// `None` removes it.
pub fn register_canvas_texture_resolver(
    resolvers: &CanvasTextureResolvers,
    source_kind: TextureSourceKind,
    resolver: Option<CanvasTextureResolver>,
) {
    let mut registry = lock_canvas_texture_resolver(&resolvers.registry);
    match resolver {
        Some(resolver) => registry.insert(source_kind, resolver),
        None => registry.remove(&source_kind),
    };
}

/// The image a 2D texture's source resolves to through the resolver registered for its kind. A
/// texture that is not 2D, or has no source, resolves to nothing; a source kind with no resolver
/// is reported through the miss seam and resolves to nothing.
pub fn resolve_canvas_texture(
    resolvers: &CanvasTextureResolvers,
    texture: &dyn TextureVariant,
) -> Option<Arc<HostImageSource>> {
    if texture.dimension() != TextureDimension::Texture2D {
        return None;
    }
    let kind = get_texture_source_kind(texture)?;
    let resolver = lock_canvas_texture_resolver(&resolvers.registry)
        .get(&kind)
        .cloned();
    let Some(resolver) = resolver else {
        let miss = lock_canvas_texture_resolver(&resolvers.registry_miss).clone();
        if let Some(miss) = miss {
            miss(RenderRegistryTable::TextureResolver, kind);
        }
        return None;
    };
    return resolver(resolvers, texture);
}

/// Points the set's miss seam at `miss`, or clears it with `None`. A set a canvas render state
/// owns reports through that state; a set built for another backend's shape rasterizer reports
/// wherever this points it, so its unresolved sources are not silent.
pub fn set_canvas_texture_resolver_miss(
    resolvers: &CanvasTextureResolvers,
    miss: Option<CanvasTextureResolverMiss>,
) {
    *lock_canvas_texture_resolver(&resolvers.registry_miss) = miss;
}
