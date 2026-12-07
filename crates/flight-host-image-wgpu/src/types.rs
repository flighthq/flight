use std::collections::BTreeMap;
use std::sync::atomic::AtomicBool;
use std::sync::{Arc, Mutex, Weak};

use flight_bitmap::HostBitmapReadbackCapability;
use flight_host::{HostImageSource, ProviderRef};
use flight_host_image_codecs::ImageCodecsHost;
use flight_host_net::NetHost;
use flight_image::{HostImageCapability, ImageResolverState};

#[derive(Clone)]
pub(crate) struct WgpuImageSourcePixels {
    pub(crate) height: u32,
    pub(crate) pixels: Arc<[u8]>,
    pub(crate) source: Weak<HostImageSource>,
    pub(crate) width: u32,
}

pub(crate) type WgpuImageSources = Arc<Mutex<BTreeMap<usize, WgpuImageSourcePixels>>>;

/// A WGPU-only native image owner. Its capability and resolver state are borrowed from the live
/// owner; resources it has already completed keep their immutable source allocations independently.
pub struct WgpuImageHost {
    pub(crate) alive: Arc<AtomicBool>,
    pub(crate) capability: HostImageCapability,
    pub(crate) codecs: ImageCodecsHost,
    pub(crate) net: NetHost,
    pub(crate) provider: ProviderRef,
    pub(crate) readback: HostBitmapReadbackCapability,
    pub(crate) resolver: ImageResolverState,
    pub(crate) sources: WgpuImageSources,
}
