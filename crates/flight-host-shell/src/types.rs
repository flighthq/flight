use flight_shell::{HostShellCapabilities, HostShellProcessCapability};

/// A native shell process host: the owner of the process capability it lends.
pub struct NativeShellHost {
    pub(crate) capabilities: HostShellCapabilities,
    pub(crate) process: HostShellProcessCapability,
}
