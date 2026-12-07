use flight_surface::{HostCanvasCapabilities, HostCanvasCapability};

/// A native canvas host: the owner of the Canvas 2D capability it lends. It holds no OS resource,
/// so dropping it is its whole teardown; surfaces it created keep their own pixels until destroyed.
pub struct NativeCanvasHost {
    pub(crate) capabilities: HostCanvasCapabilities,
    pub(crate) context: HostCanvasCapability,
}
