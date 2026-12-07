//! flight-compiler: target-native

//! The canvas resources shape fills resolve through: offscreen surfaces from the canvas host, owned
//! by the resolver set until it is destroyed.

// flight-lint: allow-file(f64) D1: surface extents are the TS Number device-pixel lane HostCanvasCapability carries

use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use flight_entity::Ref;
use flight_surface::{CanvasSurface, HostCanvasCapability};

use crate::types::CanvasTextureResolvers;

/// A resolver set over `canvas_host`, owning no surfaces yet. Share it (`Arc`) between a canvas
/// renderer and the shape rasterizers other backends register to share their surfaces.
pub fn create_canvas_texture_resolvers(
    canvas_host: HostCanvasCapability,
) -> Arc<CanvasTextureResolvers> {
    return Arc::new(CanvasTextureResolvers {
        canvas_host,
        owned_surfaces: Mutex::new(Vec::new()),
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
    lock_canvas_texture_resolver_surfaces(resolvers).push(surface.clone());
    return Some(surface);
}

/// Frees every surface the set lent through its canvas host. The set stays usable and lends new
/// surfaces afterwards.
pub fn destroy_canvas_texture_resolvers(resolvers: &CanvasTextureResolvers) {
    let surfaces = std::mem::take(&mut *lock_canvas_texture_resolver_surfaces(resolvers));
    for surface in &surfaces {
        (resolvers.canvas_host.destroy_surface)(surface);
    }
}

fn lock_canvas_texture_resolver_surfaces(
    resolvers: &CanvasTextureResolvers,
) -> MutexGuard<'_, Vec<Ref<CanvasSurface>>> {
    return resolvers
        .owned_surfaces
        .lock()
        .unwrap_or_else(PoisonError::into_inner);
}
