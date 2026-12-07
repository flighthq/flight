//! flight-compiler: target-native

use flight_entity::{FlightError, FlightErrorKind};

use crate::HostSocketResolutionCapability;

/// Resolves a hostname to numeric IP addresses through the supplied capability.
///
/// The caller supplies international hostnames in ASCII (IDNA A-labels). An absent capability
/// returns NotSupportedError, an empty name or whitespace returns SyntaxError, and the provider
/// reports lookup failures.
pub async fn resolve_socket_hostname(
    host_socket_resolution: Option<&HostSocketResolutionCapability>,
    hostname: &str,
) -> Result<Vec<String>, FlightError> {
    let Some(host) = host_socket_resolution else {
        return Err(FlightError {
            kind: FlightErrorKind::NotSupportedError,
            message: "host.socket.resolution is absent".into(),
        });
    };
    if hostname.is_empty() || !hostname.bytes().all(|byte| byte.is_ascii_graphic()) {
        return Err(FlightError {
            kind: FlightErrorKind::SyntaxError,
            message: "expected an ASCII hostname or numeric IP address".into(),
        });
    }
    return (host.resolve_hostname)(hostname.to_owned()).await;
}
