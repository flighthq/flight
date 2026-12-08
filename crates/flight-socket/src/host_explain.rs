//! flight-compiler: rust-only

//! Host capability explanations for the capability group this crate owns (`socket`), redistributed
//! from the former aggregate host (D26; TS `hostExplain.ts`). Each explainer appends to a
//! caller-owned explanation, so a host provider composes its own host's explanation; there is no
//! aggregate.

use flight_host::{HostCapabilityCoverage, HostCapabilityGroupExplanation, HostExplanation};

use crate::HostSocketCapabilities;

/// Appends the `socket` group and its filled slot names, in source property order, and the presence
/// of its covered slot (`connection`), to a host explanation (TS `explainHost` over `host.socket`).
/// A host provider composes its host's explanation by calling each group's explainer in group
/// order.
// flight-lint: allow(conform-extra) D26: the socket group's share of the former aggregate explainHost, owned by its feature
pub fn explain_host_socket_capabilities(
    out: &mut HostExplanation,
    socket: &HostSocketCapabilities,
) {
    let slots = [
        (
            "connection",
            "HostSocketCapability",
            socket.connection.is_some(),
        ),
        (
            "datagram",
            "HostSocketDatagramCapability",
            socket.datagram.is_some(),
        ),
        (
            "listener",
            "HostSocketListenerCapability",
            socket.listener.is_some(),
        ),
        (
            "resolution",
            "HostSocketResolutionCapability",
            socket.resolution.is_some(),
        ),
        ("tcp", "HostSocketTcpCapability", socket.tcp.is_some()),
        ("tls", "HostSocketTlsCapability", socket.tls.is_some()),
    ];
    out.groups.push(HostCapabilityGroupExplanation {
        group: "socket".to_string(),
        slots: slots
            .iter()
            .filter(|(_, _, present)| *present)
            .map(|(slot, _, _)| slot.to_string())
            .collect(),
    });
    out.capabilities.extend(
        slots.map(|(slot, capability, is_present)| HostCapabilityCoverage {
            capability: capability.to_string(),
            group: "socket".to_string(),
            is_present,
            slot: slot.to_string(),
        }),
    );
}
