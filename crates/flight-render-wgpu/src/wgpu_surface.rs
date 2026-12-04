//! flight-compiler: rust-only

use std::any::Any;
use std::sync::Arc;

use flight_app::AppWindow;
use flight_entity::{Entity, EntityRuntimeSlot, Ref};
use flight_host::{NativeSurfaceHandle, ProviderRef};
use flight_surface::{
    HostWgpuCapability, Surface, SurfaceBase, SurfaceFields, SurfaceRef, WgpuHostAcquisition,
    WgpuHostAcquisitionOptions, allocate_surface,
};

/// The drawable and the WGPU acquisition the host provided for it.
#[derive(Default)]
pub struct WgpuSurface {
    base: SurfaceBase,
    provider: Option<ProviderRef>,
    pub acquisition: Option<WgpuHostAcquisition>,
}

impl Entity for WgpuSurface {
    fn entity_runtime(&self) -> &EntityRuntimeSlot {
        return self.base.entity_runtime();
    }

    fn entity_runtime_mut(&mut self) -> &mut EntityRuntimeSlot {
        return self.base.entity_runtime_mut();
    }
}

impl Surface for WgpuSurface {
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

/// Allocates a host drawable and acquires WGPU presentation for it.
// flight-lint: allow(conform-extra) D8 the TypeScript surface package's WGPU factory is owned by this native backend
// flight-lint: allow(f64) surface extents use the native host's exact device-pixel transport
pub async fn create_wgpu_surface(
    capability: &HostWgpuCapability,
    window: &Ref<AppWindow>,
    width: f64,
    height: f64,
    options: Option<&WgpuHostAcquisitionOptions>,
) -> Option<Ref<WgpuSurface>> {
    let handle = (capability.create)(window, width, height)?;
    return create_wgpu_surface_from_native_handle(capability, &handle, options).await;
}

/// Acquires WGPU presentation for a drawable the caller already owns.
// flight-lint: allow(conform-extra) D8 the TypeScript surface package's WGPU factory is owned by this native backend
pub async fn create_wgpu_surface_from_native_handle(
    capability: &HostWgpuCapability,
    handle: &NativeSurfaceHandle,
    options: Option<&WgpuHostAcquisitionOptions>,
) -> Option<Ref<WgpuSurface>> {
    let surface: Ref<WgpuSurface> = allocate_surface(Some(handle.clone()));
    let erased: SurfaceRef = surface.clone();
    let defaults = WgpuHostAcquisitionOptions::default();
    let acquisition = (capability.acquire)(&erased, options.unwrap_or(&defaults))
        .await
        .ok()?;
    {
        let mut surface = surface.write().unwrap();
        surface.provider = Some(capability.provider.clone());
        surface.acquisition = Some(acquisition);
    }
    return Some(surface);
}

/// Releases the acquired WGPU presentation through its originating provider.
// flight-lint: allow(conform-extra) D8 the TypeScript surface package's WGPU teardown is owned by this native backend
pub fn destroy_wgpu_surface(capability: &HostWgpuCapability, surface: &Ref<WgpuSurface>) {
    let acquisition = {
        let mut surface = surface.write().unwrap();
        if !surface
            .provider
            .as_ref()
            .is_some_and(|provider| Arc::ptr_eq(provider, &capability.provider))
        {
            return;
        }
        surface.acquisition.take()
    };
    if let Some(acquisition) = acquisition {
        (capability.release)(&acquisition);
    }
}
