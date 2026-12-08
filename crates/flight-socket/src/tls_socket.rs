//! flight-compiler: target-native

use std::sync::Arc;

use flight_buffer::ArrayBufferView;
use flight_entity::{FlightError, FlightErrorKind};
use flight_host::ProviderRef;

use crate::{TcpSocketConnection, TcpSocketConnectionFuture};

/// The peer address, verified TLS server name, and one optional additional DER trust anchor.
#[derive(Clone, Default)]
pub struct TlsSocketOptions {
    pub host: String,
    pub port: i32,
    pub server_name: String,
    pub root_certificate: Option<ArrayBufferView>,
}

#[derive(Clone)]
pub struct HostSocketTlsCapability {
    pub provider: ProviderRef,
    pub connect: Arc<dyn Fn(TlsSocketOptions) -> TcpSocketConnectionFuture + Send + Sync>,
}

/// Connects and authenticates the named server before returning its byte streams.
pub async fn connect_tls_socket(
    host_socket_tls: Option<&HostSocketTlsCapability>,
    options: &TlsSocketOptions,
) -> Result<TcpSocketConnection, FlightError> {
    let Some(host) = host_socket_tls else {
        return Err(FlightError {
            kind: FlightErrorKind::NotSupportedError,
            message: "host.socket.tls is absent".into(),
        });
    };
    if options.host.is_empty()
        || options.server_name.is_empty()
        || !(1..=65535).contains(&options.port)
    {
        return Err(FlightError {
            kind: FlightErrorKind::SyntaxError,
            message: "expected a host, TLS server name and port from 1 through 65535".into(),
        });
    }
    return (host.connect)(options.clone()).await;
}

/// Uses the host's normal trust roots and, if supplied, one additional DER certificate.
pub fn create_tls_socket_options(
    host: &str,
    port: i32,
    server_name: &str,
    root_certificate: Option<&ArrayBufferView>,
) -> TlsSocketOptions {
    return TlsSocketOptions {
        host: host.into(),
        port,
        root_certificate: root_certificate.cloned(),
        server_name: server_name.into(),
    };
}
