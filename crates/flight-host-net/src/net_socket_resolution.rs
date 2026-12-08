//! Native hostname resolution over the operating system's configured resolver.

use std::collections::HashSet;
use std::net::ToSocketAddrs;
use std::sync::Arc;

use flight_entity::{FlightError, FlightErrorKind};
use flight_socket::HostSocketResolutionCapability;
use futures_channel::oneshot;

use crate::NetHost;

/// Creates a resolution capability that shares this net host's lifetime. A system lookup may
/// finish after shutdown, but a closed host never publishes its result.
// flight-lint: allow(conform-extra) host-web has no operating-system hostname resolver
pub fn create_net_host_socket_resolution_capability(
    host: &NetHost,
) -> HostSocketResolutionCapability {
    let transport = host.transport.clone();
    return HostSocketResolutionCapability {
        provider: host.provider.clone(),
        resolve_hostname: Arc::new(move |hostname| {
            let transport = transport.clone();
            return Box::pin(async move {
                if transport.read().unwrap().is_none() {
                    return Err(resolution_failure("net host is closed"));
                }
                let (send, receive) = oneshot::channel();
                std::thread::Builder::new()
                    .name("flight-socket-resolution".to_string())
                    .spawn(move || {
                        let _ = send.send(resolve_numeric_addresses(&hostname));
                    })
                    .map_err(|error| resolution_failure(&error.to_string()))?;
                let resolved = receive
                    .await
                    .map_err(|_| resolution_failure("hostname lookup was interrupted"))?;
                if transport.read().unwrap().is_none() {
                    return Err(resolution_failure("net host is closed"));
                }
                return resolved;
            });
        }),
    };
}

fn resolution_failure(message: &str) -> FlightError {
    return FlightError {
        kind: FlightErrorKind::NotReadableError,
        message: message.to_string(),
    };
}

fn resolve_numeric_addresses(hostname: &str) -> Result<Vec<String>, FlightError> {
    let resolved = (hostname, 0)
        .to_socket_addrs()
        .map_err(|error| resolution_failure(&format!("could not resolve {hostname}: {error}")))?;
    let mut seen = HashSet::new();
    let addresses: Vec<_> = resolved
        .map(|address| address.ip())
        .filter(|address| seen.insert(*address))
        .map(|address| address.to_string())
        .collect();
    if addresses.is_empty() {
        return Err(resolution_failure(&format!(
            "no IP addresses for {hostname}"
        )));
    }
    return Ok(addresses);
}
