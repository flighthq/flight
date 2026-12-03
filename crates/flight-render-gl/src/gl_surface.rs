//! flight-compiler: rust-only

use std::any::Any;
use std::sync::Arc;

use flight_app::AppWindow;
use flight_entity::{Entity, EntityRuntimeSlot, Ref};
use flight_host::{GlContext, NativeSurfaceHandle, ProviderRef};
use flight_surface::{
    GlContextOptions, HostGlCapability, Surface, SurfaceBase, SurfaceFields, SurfaceRef,
    allocate_surface,
};

/// A drawable with a context supplied by the GL host.
#[derive(Default)]
pub struct GlSurface {
    base: SurfaceBase,
    provider: Option<ProviderRef>,
    pub context: Option<GlContext>,
}

impl Entity for GlSurface {
    fn entity_runtime(&self) -> &EntityRuntimeSlot {
        return self.base.entity_runtime();
    }

    fn entity_runtime_mut(&mut self) -> &mut EntityRuntimeSlot {
        return self.base.entity_runtime_mut();
    }
}

impl Surface for GlSurface {
    fn as_any(&self) -> &dyn Any {
        return self;
    }

    fn surface_fields(&self) -> &SurfaceFields {
        return self.base.surface_fields();
    }

    fn surface_fields_mut(&mut self) -> &mut SurfaceFields {
        return self.base.surface_fields_mut();
    }
}

/// Allocates a host drawable and acquires a GL context for it.
// flight-lint: allow(conform-extra) D8 the TypeScript surface package's GL factory is owned by this native backend
// flight-lint: allow(f64) surface extents use the native host's exact device-pixel transport
pub fn create_gl_surface(
    capability: &HostGlCapability,
    window: &Ref<AppWindow>,
    width: f64,
    height: f64,
    options: Option<&GlContextOptions>,
) -> Option<Ref<GlSurface>> {
    let handle = (capability.create)(window, width, height, options)?;
    return create_gl_surface_from_native_handle(capability, &handle, options);
}

/// Acquires a GL context for a drawable the caller owns.
// flight-lint: allow(conform-extra) D8 the TypeScript surface package's GL factory is owned by this native backend
pub fn create_gl_surface_from_native_handle(
    capability: &HostGlCapability,
    handle: &NativeSurfaceHandle,
    options: Option<&GlContextOptions>,
) -> Option<Ref<GlSurface>> {
    let surface: Ref<GlSurface> = allocate_surface(Some(handle.clone()));
    let erased: SurfaceRef = surface.clone();
    let context = (capability.acquire)(&erased, options)?;
    {
        let mut surface = surface.write().unwrap();
        surface.provider = Some(capability.provider.clone());
        surface.context = Some(context);
    }
    return Some(surface);
}

/// Releases the context through its original provider while keeping the drawable handle.
// flight-lint: allow(conform-extra) D8 the TypeScript surface package's GL teardown is owned by this native backend
pub fn destroy_gl_surface(capability: &HostGlCapability, surface: &Ref<GlSurface>) {
    {
        let mut surface = surface.write().unwrap();
        if !surface
            .provider
            .as_ref()
            .is_some_and(|provider| Arc::ptr_eq(provider, &capability.provider))
        {
            return;
        }
        surface.provider = None;
    }
    // The provider reads the surface runtime to release its own context record.
    let erased: SurfaceRef = surface.clone();
    (capability.release)(&erased);
    let context = surface.write().unwrap().context.take();
    drop(context);
}
