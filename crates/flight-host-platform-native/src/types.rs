use flight_platform::{HostPlatformCapabilities, HostPlatformCapability};

/// A native platform identity host: the owner of the platform capability it lends. It holds no OS
/// resource, so dropping it is its whole teardown.
pub struct NativePlatformHost {
    pub(crate) capabilities: HostPlatformCapabilities,
    pub(crate) info: HostPlatformCapability,
}
