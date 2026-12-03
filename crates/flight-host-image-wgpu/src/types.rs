use std::sync::Arc;
use std::sync::atomic::AtomicBool;

use flight_host::ProviderRef;
use flight_host_image_codecs::ImageCodecsHost;
use flight_host_net::NetHost;
use flight_image::{HostImageCapability, ImageResolverState};

/// A WGPU-only native image owner. Its capability and resolver state are borrowed from the live
/// owner; resources it has already completed keep their immutable source allocations independently.
pub struct WgpuImageHost {
    pub(crate) alive: Arc<AtomicBool>,
    pub(crate) capability: HostImageCapability,
    pub(crate) codecs: ImageCodecsHost,
    pub(crate) net: NetHost,
    pub(crate) provider: ProviderRef,
    pub(crate) resolver: ImageResolverState,
}
